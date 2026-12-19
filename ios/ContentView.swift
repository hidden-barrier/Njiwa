import SwiftUI

private let ink = Color(red: 34/255, green: 24/255, blue: 17/255)
private let canvas = Color(red: 1, green: 252/255, blue: 247/255)
private let orange = Color(red: 1, green: 117/255, blue: 31/255)
private let brown = Color(red: 101/255, green: 52/255, blue: 15/255)

struct ContentView: View {
    @StateObject private var api = ApiClient.shared
    @State private var token: String? = TokenStore.read()
    @State private var tab = 0
    @State private var query = ""
    @State private var products: [Product] = []
    @State private var cart = ShoppingCart(items: [], total: 0)
    @State private var orders: [MarketplaceOrder] = []
    @State private var sellerProducts: [Product] = []
    @State private var sellerOrders: [MarketplaceOrder] = []
    @State private var message: String?
    @State private var busy = false

    var body: some View {
        TabView(selection: $tab) {
            NavigationStack { shopView }
                .tabItem { Label("Shop", systemImage: "bag") }.tag(0)
            NavigationStack { cartView }
                .tabItem { Label("Cart", systemImage: "cart") }.tag(1)
            NavigationStack { ordersView }
                .tabItem { Label("Orders", systemImage: "shippingbox") }.tag(2)
            NavigationStack { sellView }
                .tabItem { Label("Sell", systemImage: "storefront") }.tag(3)
            NavigationStack { accountView }
                .tabItem { Label("Account", systemImage: "person.crop.circle") }.tag(4)
        }
        .tint(orange)
        .task { await loadProducts() }
        .onChange(of: tab) { _, newTab in
            Task { await refresh(for: newTab) }
        }
        .alert("Luxeora", isPresented: .init(
            get: { message != nil },
            set: { if !$0 { message = nil } }
        )) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(message ?? "")
        }
    }

    private var shopView: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                Text("Find something lovely")
                    .font(.system(.largeTitle, design: .rounded, weight: .bold))
                    .foregroundStyle(ink)

                HStack {
                    Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                    TextField("Search Luxeora", text: $query)
                        .textInputAutocapitalization(.never)
                }
                .padding(14)
                .background(.white)
                .clipShape(RoundedRectangle(cornerRadius: 16))
                .shadow(color: .black.opacity(0.05), radius: 8, y: 3)

                LazyVGrid(columns: [GridItem(.adaptive(minimum: 150), spacing: 14)], spacing: 14) {
                    ForEach(products) { product in
                        ProductCard(product: product, api: api) {
                            await addToCart(product)
                        }
                    }
                }
            }
            .padding()
        }
        .background(canvas)
        .navigationTitle("Luxeora")
        .toolbar {
            if token == nil {
                Button("Sign in") { tab = 4 }
            }
        }
        .onChange(of: query) { _, _ in
            Task {
                try? await Task.sleep(for: .milliseconds(300))
                await loadProducts()
            }
        }
        .overlay { if busy { ProgressView().controlSize(.large) } }
    }

    private var cartView: some View {
        List {
            if cart.items.isEmpty {
                VStack(spacing: 12) {
                    Image(systemName: "cart").font(.system(size: 44))
                    Text("Your cart is empty").font(.headline)
                    Text("Browse the shop and add something you love.")
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 50)
                .listRowBackground(canvas)
            } else {
                ForEach(cart.items) { item in
                    HStack(spacing: 12) {
                        CartImage(url: api.imageURL(item.image))
                        VStack(alignment: .leading, spacing: 5) {
                            Text(item.name).font(.headline)
                            Text("MWK \(format(item.price))").foregroundStyle(brown)
                        }
                        Spacer()
                        Stepper(value: quantityBinding(item), in: 1...99) {
                            Text("\(item.quantity)").font(.headline)
                        }
                        .labelsHidden()
                        Button(role: .destructive) {
                            Task { await removeFromCart(item) }
                        } label: {
                            Image(systemName: "trash")
                        }
                    }
                }

                Section {
                    HStack {
                        Text("Total").font(.headline)
                        Spacer()
                        Text("MWK \(format(cart.total))").font(.title3.bold())
                    }
                    Button {
                        Task { await checkout() }
                    } label: {
                        Text("Place order")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(token == nil || busy)
                    .listRowBackground(Color.clear)
                }
            }
        }
        .scrollContentBackground(.hidden)
        .background(canvas)
        .navigationTitle("Cart")
    }

    private var ordersView: some View {
        List(orders) { order in
            VStack(alignment: .leading, spacing: 9) {
                HStack {
                    Text("Order #\(order.id)").font(.headline)
                    Spacer()
                    StatusBadge(status: order.status)
                }
                Text("MWK \(format(order.total))").foregroundStyle(brown)
                ForEach(order.items.indices, id: \.self) { index in
                    Text("\(order.items[index].quantity)x \(order.items[index].name)")
                        .font(.subheadline)
                }
                if order.status.lowercased() == "pending" {
                    Button("Cancel order", role: .destructive) {
                        Task { await cancelOrder(order) }
                    }
                }
            }
            .padding(.vertical, 5)
        }
        .scrollContentBackground(.hidden)
        .background(canvas)
        .navigationTitle("Your orders")
    }

    private var sellView: some View {
        List {
            Section("Seller tools") {
                NavigationLink("Add a listing") { AddListingView(api: api, token: token) }
                Text("\(sellerProducts.count) active listings").foregroundStyle(.secondary)
            }
            Section("Incoming orders") {
                ForEach(sellerOrders) { order in
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Order #\(order.id)").font(.headline)
                        Text(order.contactName).foregroundStyle(.secondary)
                        HStack {
                            StatusBadge(status: order.status)
                            Spacer()
                            Menu("Update") {
                                ForEach(["pending", "confirmed", "completed", "cancelled"], id: \.self) { status in
                                    Button(status.capitalized) {
                                        Task { await updateSellerStatus(order, status) }
                                    }
                                }
                            }
                        }
                    }
                    .padding(.vertical, 5)
                }
            }
        }
        .scrollContentBackground(.hidden)
        .background(canvas)
        .navigationTitle("Sell")
    }

    private var accountView: some View {
        Group {
            if let token {
                VStack(spacing: 18) {
                    Image(systemName: "person.crop.circle.fill")
                        .font(.system(size: 72))
                        .foregroundStyle(orange)
                    Text("Signed in")
                        .font(.title2.bold())
                    Text("Your Luxeora account is active.")
                        .foregroundStyle(.secondary)
                    Spacer()
                    Button("Sign out", role: .destructive) {
                        self.token = nil
                        TokenStore.clear()
                        cart = ShoppingCart(items: [], total: 0)
                    }
                    .frame(maxWidth: .infinity)
                    .buttonStyle(.bordered)
                }
                .padding()
                .background(canvas)
            } else {
                AuthView(api: api) { newToken in
                    token = newToken
                    tab = 0
                    Task { await refresh(for: tab) }
                }
            }
        }
        .navigationTitle("Account")
    }

    private func quantityBinding(_ item: CartLine) -> Binding<Int> {
        Binding(
            get: { item.quantity },
            set: { newValue in
                Task { await updateQuantity(item, quantity: newValue) }
            }
        )
    }

    private func loadProducts() async {
        busy = true
        defer { busy = false }
        do { products = try await api.products(query: query) }
        catch { message = error.localizedDescription }
    }

    private func refresh(for tab: Int) async {
        guard let token else { return }
        do {
            switch tab {
            case 1: cart = try await api.cart(token: token)
            case 2: orders = try await api.orders(token: token)
            case 3:
                sellerProducts = try await api.myProducts(token: token)
                sellerOrders = try await api.sellerOrders(token: token)
            default: break
            }
        } catch { message = error.localizedDescription }
    }

    private func addToCart(_ product: Product) async {
        guard let token else {
            tab = 4
            message = "Sign in to add items to your cart."
            return
        }
        do {
            try await api.addToCart(token: token, productId: product.id)
            cart = try await api.cart(token: token)
            message = "\(product.name) added to your cart."
        } catch { message = error.localizedDescription }
    }

    private func updateQuantity(_ item: CartLine, quantity: Int) async {
        guard let token else { return }
        do {
            try await api.updateCart(token: token, productId: item.productId, quantity: quantity)
            cart = try await api.cart(token: token)
        } catch { message = error.localizedDescription }
    }

    private func removeFromCart(_ item: CartLine) async {
        guard let token else { return }
        do {
            try await api.removeFromCart(token: token, productId: item.productId)
            cart = try await api.cart(token: token)
        } catch { message = error.localizedDescription }
    }

    private func checkout() async {
        guard let token else { return }
        busy = true
        defer { busy = false }
        do {
            let count = try await api.checkout(token: token)
            cart = ShoppingCart(items: [], total: 0)
            orders = try await api.orders(token: token)
            message = "\(count) order\(count == 1 ? "" : "s") sent to the seller."
        } catch { message = error.localizedDescription }
    }

    private func cancelOrder(_ order: MarketplaceOrder) async {
        guard let token else { return }
        do {
            try await api.cancelOrder(token: token, orderId: order.id)
            orders = try await api.orders(token: token)
        } catch { message = error.localizedDescription }
    }

    private func updateSellerStatus(_ order: MarketplaceOrder, _ status: String) async {
        guard let token else { return }
        do {
            try await api.setOrderStatus(token: token, orderId: order.id, status: status)
            sellerOrders = try await api.sellerOrders(token: token)
        } catch { message = error.localizedDescription }
    }

    private func format(_ value: Int64) -> String {
        let formatter = NumberFormatter()
        formatter.numberStyle = .decimal
        formatter.maximumFractionDigits = 0
        return formatter.string(from: NSNumber(value: value)) ?? "\(value)"
    }
}

    struct ProductCard: View {
        let product: Product
        let api: ApiClient
        let action: () async -> Void

        var body: some View {
            VStack(alignment: .leading, spacing: 10) {
                AsyncImage(url: api.imageURL(product.images.first)) { phase in
                    switch phase {
                    case .success(let image):
                        image.resizable().scaledToFill()
                    case .failure:
                        Color.orange.opacity(0.12).overlay { Image(systemName: "bag") }
                    default:
                        ProgressView()
                    }
                }
                .frame(height: 150)
                .frame(maxWidth: .infinity)
                .clipped()
                .background(Color.orange.opacity(0.08))
                .clipShape(RoundedRectangle(cornerRadius: 12))

                Text(product.name)
                    .font(.headline)
                    .lineLimit(1)
                Text("MWK \(formatPrice(product.price))")
                    .foregroundStyle(brown)
                    .font(.subheadline.bold())
                Button {
                    Task { await action() }
                } label: {
                    Label("Add", systemImage: "plus")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.bordered)
            }
            .padding(10)
            .background(.white)
            .clipShape(RoundedRectangle(cornerRadius: 18))
            .shadow(color: .black.opacity(0.05), radius: 8, y: 3)
        }

        private func formatPrice(_ value: Int64) -> String {
            let formatter = NumberFormatter()
            formatter.numberStyle = .decimal
            return formatter.string(from: NSNumber(value: value)) ?? "\(value)"
        }
    }

    struct CartImage: View {
        let url: URL?

        var body: some View {
            AsyncImage(url: url) { phase in
                switch phase {
                case .success(let image): image.resizable().scaledToFill()
                case .failure: Color.orange.opacity(0.12)
                default: ProgressView()
                }
            }
            .frame(width: 62, height: 62)
            .clipShape(RoundedRectangle(cornerRadius: 12))
        }
    }

    struct StatusBadge: View {
        let status: String

        var body: some View {
            Text(status.capitalized)
                .font(.caption.bold())
                .padding(.horizontal, 9)
                .padding(.vertical, 5)
                .background(statusColor.opacity(0.14))
                .foregroundStyle(statusColor)
                .clipShape(Capsule())
        }

        private var statusColor: Color {
            switch status.lowercased() {
            case "completed", "confirmed": return .green
            case "cancelled", "declined": return .red
            default: return .orange
            }
        }
    }

    struct AuthView: View {
        let api: ApiClient
        let onLogin: (String) -> Void
        @State private var mode = 0
        @State private var email = ""
        @State private var password = ""
        @State private var username = ""
        @State private var firstname = ""
        @State private var lastname = ""
        @State private var phone = ""
        @State private var busy = false
        @State private var message: String?

        var body: some View {
            ScrollView {
                VStack(spacing: 18) {
                    Image(systemName: "bag.fill")
                        .font(.system(size: 48))
                        .foregroundStyle(.white)
                        .frame(width: 82, height: 82)
                        .background(orange)
                        .clipShape(RoundedRectangle(cornerRadius: 24))

                    Picker("Account", selection: $mode) {
                        Text("Sign in").tag(0)
                        Text("Create account").tag(1)
                    }
                    .pickerStyle(.segmented)

                    if mode == 1 {
                        Field("Username", text: $username)
                        HStack {
                            Field("First name", text: $firstname)
                            Field("Last name", text: $lastname)
                        }
                        Field("Phone", text: $phone, keyboard: .phonePad)
                    }
                    Field("Email", text: $email, keyboard: .emailAddress)
                    SecureField("Password", text: $password)
                        .textFieldStyle(.roundedBorder)

                    Button {
                        Task { await submit() }
                    } label: {
                        if busy { ProgressView().tint(.white) }
                        else { Text(mode == 0 ? "Sign in" : "Create account") }
                    }
                    .frame(maxWidth: .infinity)
                    .frame(height: 48)
                    .background(orange)
                    .foregroundStyle(.white)
                    .clipShape(RoundedRectangle(cornerRadius: 14))
                    .disabled(busy)

                    if let message { Text(message).font(.footnote).multilineTextAlignment(.center) }
                }
                .padding()
            }
            .background(canvas)
        }

        private func submit() async {
            busy = true
            defer { busy = false }
            do {
                if mode == 0 {
                    let token = try await api.login(email: email, password: password)
                    if TokenStore.write(token) { onLogin(token) }
                    else { message = "Could not save the secure login." }
                } else {
                    try await api.signup(username: username, firstname: firstname,
                                         lastname: lastname, phone: phone,
                                         email: email, password: password)
                    message = "Check your email to verify your account."
                    mode = 0
                }
            } catch { message = error.localizedDescription }
        }
    }

    struct Field: View {
        let title: String
        @Binding var text: String
        var keyboard: UIKeyboardType = .default

        init(_ title: String, text: Binding<String>, keyboard: UIKeyboardType = .default) {
            self.title = title
            self._text = text
            self.keyboard = keyboard
        }

        var body: some View {
            TextField(title, text: $text)
                .keyboardType(keyboard)
                .textInputAutocapitalization(keyboard == .emailAddress ? .never : .words)
                .autocorrectionDisabled(keyboard == .emailAddress)
                .textFieldStyle(.roundedBorder)
        }
    }

    struct AddListingView: View {
        let api: ApiClient
        let token: String?
        @Environment(\.dismiss) private var dismiss
        @State private var name = ""
        @State private var description = ""
        @State private var price = ""
        @State private var message: String?

        var body: some View {
            Form {
                TextField("Listing name", text: $name)
                TextField("Description", text: $description, axis: .vertical)
                    .lineLimit(3...6)
                TextField("Price in MWK", text: $price)
                    .keyboardType(.numberPad)
                Button("Publish listing") {
                    Task { await publish() }
                }
                .disabled(name.isEmpty || Int64(price) == nil)
                if let message { Text(message) }
            }
            .navigationTitle("Add listing")
        }

        private func publish() async {
            guard let token, let priceValue = Int64(price) else { return }
            do {
                try await api.createProduct(token: token, name: name,
                                            description: description, price: priceValue)
                dismiss()
            } catch { message = error.localizedDescription }
        }
    }
