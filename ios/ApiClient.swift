import Foundation

enum ApiError: LocalizedError {
    case unauthorized
    case unreachable
    case server(status: Int)
    case invalidResponse

    var errorDescription: String? {
        switch self {
        case .unauthorized: return "Please log in again."
        case .unreachable: return "Could not reach Luxeora. Check your connection."
        case .server(let status): return "The request failed (\(status))."
        case .invalidResponse: return "The server returned an unexpected response."
        }
    }
}

@MainActor
final class ApiClient: ObservableObject {
    static let shared = ApiClient()

    let baseURL: URL

    init() {
        let configured = Bundle.main.object(forInfoDictionaryKey: "LUXEORA_API_URL") as? String
            ?? "http://localhost:2000"
        baseURL = URL(string: configured.replacingOccurrences(of: "/$", with: "", options: .regularExpression))!
    }

    func login(email: String, password: String) async throws -> String {
        let body = ["email": email, "password": password]
        let data = try await request("POST", "/login", body: body, token: nil)
        guard let token = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let value = token["token"] as? String else { throw ApiError.invalidResponse }
        return value
    }

    func signup(username: String, firstname: String, lastname: String, phone: String,
                email: String, password: String) async throws {
        let body: [String: Any] = [
            "username": username, "firstname": firstname, "lastname": lastname,
            "phone": phone, "email": email, "password": password
        ]
        _ = try await request("POST", "/signup", body: body, token: nil, acceptedStatus: 202)
    }

    func products(query: String = "") async throws -> [Product] {
        var components = URLComponents(url: baseURL.appendingPathComponent("products"), resolvingAgainstBaseURL: false)!
        if !query.isEmpty { components.queryItems = [URLQueryItem(name: "q", value: query)] }
        let data = try await dataRequest(url: components.url!, method: "GET")
        return try JSONDecoder().decode([Product].self, from: data)
    }

    func cart(token: String) async throws -> ShoppingCart {
        let data = try await request("GET", "/cart", token: token)
        return try JSONDecoder().decode(ShoppingCart.self, from: data)
    }

    func addToCart(token: String, productId: Int) async throws {
        _ = try await request("POST", "/cart", body: ["product_id": productId, "quantity": 1], token: token)
    }

    func updateCart(token: String, productId: Int, quantity: Int) async throws {
        _ = try await request("PUT", "/cart/\(productId)", body: ["quantity": quantity], token: token)
    }

    func removeFromCart(token: String, productId: Int) async throws {
        _ = try await request("DELETE", "/cart/\(productId)", token: token, acceptedStatus: 204)
    }

    func checkout(token: String) async throws -> Int {
        let data = try await request("POST", "/checkout", token: token, acceptedStatus: 201)
        guard let body = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let ids = body["order_ids"] as? [Int] else { throw ApiError.invalidResponse }
        return ids.count
    }

    func orders(token: String) async throws -> [MarketplaceOrder] {
        let data = try await request("GET", "/orders", token: token)
        return try JSONDecoder().decode([MarketplaceOrder].self, from: data)
    }

    func myProducts(token: String) async throws -> [Product] {
        let data = try await request("GET", "/seller/products", token: token)
        return try JSONDecoder().decode([Product].self, from: data)
    }

    func sellerOrders(token: String) async throws -> [MarketplaceOrder] {
        let data = try await request("GET", "/seller/orders", token: token)
        return try JSONDecoder().decode([MarketplaceOrder].self, from: data)
    }

    func createProduct(token: String, name: String, description: String, price: Int64) async throws {
        let body: [String: Any] = [
            "name": name,
            "description": description.isEmpty ? NSNull() : description,
            "price": price
        ]
        _ = try await request("POST", "/products", body: body, token: token, acceptedStatus: 201)
    }

    func setOrderStatus(token: String, orderId: Int, status: String) async throws {
        _ = try await request("PUT", "/seller/orders/\(orderId)",
                              body: ["status": status], token: token)
    }

    func cancelOrder(token: String, orderId: Int) async throws {
        _ = try await request("POST", "/orders/\(orderId)/cancel", token: token)
    }

    func imageURL(_ path: String?) -> URL? {
        guard let path else { return nil }
        if path.hasPrefix("http://") || path.hasPrefix("https://") {
            return URL(string: path)
        }
        return URL(string: baseURL.absoluteString + "/" + path.trimmingCharacters(in: CharacterSet(charactersIn: "/")))
    }

    private func request(_ method: String, _ path: String, body: [String: Any]? = nil,
                         token: String?, acceptedStatus: Int = 200) async throws -> Data {
        var request = URLRequest(url: baseURL.appendingPathComponent(path))
        request.httpMethod = method
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if let token { request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization") }
        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONSerialization.data(withJSONObject: body)
        }
        return try await send(request, acceptedStatus: acceptedStatus)
    }

    private func dataRequest(url: URL, method: String) async throws -> Data {
        var request = URLRequest(url: url)
        request.httpMethod = method
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        return try await send(request)
    }

    private func send(_ request: URLRequest, acceptedStatus: Int = 200) async throws -> Data {
        let (data, response): (Data, URLResponse)
        do {
            (data, response) = try await URLSession.shared.data(for: request)
        } catch {
            throw ApiError.unreachable
        }
        guard let http = response as? HTTPURLResponse else { throw ApiError.invalidResponse }
        if http.statusCode == 401 { throw ApiError.unauthorized }
        if http.statusCode == acceptedStatus { return data }
        if http.statusCode == 204 { return data }
        throw ApiError.server(status: http.statusCode)
    }
}
