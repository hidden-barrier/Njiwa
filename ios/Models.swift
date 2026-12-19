import Foundation

struct Product: Codable, Identifiable {
    let id: Int
    let name: String
    let description: String?
    let price: Int64
    let images: [String]
}

struct CartLine: Codable, Identifiable {
    var id: Int { productId }
    let productId: Int
    let name: String
    let price: Int64
    let quantity: Int
    let lineTotal: Int64
    let image: String?

    enum CodingKeys: String, CodingKey {
        case productId = "product_id"
        case name, price, quantity
        case lineTotal = "line_total"
        case image
    }
}

struct ShoppingCart: Codable {
    let items: [CartLine]
    let total: Int64
}

struct OrderItem: Codable {
    let name: String
    let quantity: Int
    let lineTotal: Int64

    enum CodingKeys: String, CodingKey {
        case name, quantity
        case lineTotal = "line_total"
    }
}

struct MarketplaceOrder: Codable, Identifiable {
    let id: Int
    let total: Int64
    let status: String
    let createdAt: String
    let contact: OrderContact
    let items: [OrderItem]

    var contactName: String { contact.name }
    var contactPhone: String { contact.phone }

    enum CodingKeys: String, CodingKey {
        case id, total, status, items
        case createdAt = "created_at"
        case contact
    }
}

struct OrderContact: Codable {
    let name: String
    let phone: String
}
