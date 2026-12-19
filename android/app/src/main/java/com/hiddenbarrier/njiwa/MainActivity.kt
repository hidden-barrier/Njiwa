package com.hiddenbarrier.njiwa

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AccountCircle
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.DeleteOutline
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Remove
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.ShoppingBag
import androidx.compose.material.icons.filled.ShoppingCart
import androidx.compose.material.icons.filled.Storefront
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private val OrangeDark = Color(0xFFC64F0C)
private val Brown = Color(0xFF65340F)
private val Canvas = Color(0xFFFFFCF7)
private val PaleOrange = Color(0xFFFFE4CE)
private val BrightOrange = Color(0xFFFF751F)
private val Ink = Color(0xFF221811)
private val Muted = Color(0xFF746457)

private enum class Destination(val title: String) {
    Shop("Shop"),
    Cart("Cart"),
    Orders("Orders"),
    Sell("Sell"),
    Account("Account"),
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            LuxeoraTheme {
                MarketplaceApp(
                    api = remember { ApiClient(BuildConfig.API_BASE_URL) },
                    tokenStore = remember { TokenStore(applicationContext) },
                )
            }
        }
    }
}

@Composable
private fun LuxeoraTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = lightColorScheme(
            primary = OrangeDark,
            onPrimary = Color.White,
            secondary = Brown,
            background = Canvas,
            surface = Color.White,
            onSurface = Ink,
            onBackground = Ink,
            error = Color(0xFFB3261E),
        ),
        content = content,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun MarketplaceApp(api: ApiClient, tokenStore: TokenStore) {
    var token by remember { mutableStateOf(tokenStore.read()) }
    var destination by rememberSaveable { mutableStateOf(Destination.Shop) }
    var query by rememberSaveable { mutableStateOf("") }
    var products by remember { mutableStateOf<List<Product>>(emptyList()) }
    var sellerProducts by remember { mutableStateOf<List<Product>>(emptyList()) }
    var cart by remember { mutableStateOf(ShoppingCart(emptyList(), 0)) }
    var orders by remember { mutableStateOf<List<MarketplaceOrder>>(emptyList()) }
    var sellerOrders by remember { mutableStateOf<List<MarketplaceOrder>>(emptyList()) }
    var loadingProducts by remember { mutableStateOf(true) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var checkoutPrompt by remember { mutableStateOf(false) }
    var checkoutConfirmation by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val snackbarHost = remember { SnackbarHostState() }

    LaunchedEffect(query) {
        delay(250)
        loadingProducts = true
        try {
            products = api.products(query.trim())
            error = null
        } catch (failure: ApiFailure) {
            error = failure.message
        } finally {
            loadingProducts = false
        }
    }

    LaunchedEffect(token, destination) {
        val activeToken = token ?: return@LaunchedEffect
        try {
            when (destination) {
                Destination.Cart -> cart = api.cart(activeToken)
                Destination.Orders -> orders = api.orders(activeToken)
                Destination.Sell -> {
                    sellerProducts = api.myProducts(activeToken)
                    sellerOrders = api.sellerOrders(activeToken)
                }
                else -> Unit
            }
            error = null
        } catch (failure: ApiFailure) {
            if (failure.status == 401) {
                tokenStore.clear()
                token = null
            }
            error = failure.message
        }
    }

    LaunchedEffect(checkoutConfirmation) {
        checkoutConfirmation?.let { snackbarHost.showSnackbar(it) }
        checkoutConfirmation = null
    }

    fun launchAction(action: suspend () -> Unit) {
        scope.launch {
            busy = true
            error = null
            try {
                action()
            } catch (failure: ApiFailure) {
                if (failure.status == 401) {
                    tokenStore.clear()
                    token = null
                }
                error = failure.message
            } finally {
                busy = false
            }
        }
    }

    if (checkoutPrompt) {
        AlertDialog(
            onDismissRequest = { checkoutPrompt = false },
            title = { Text("Place your order?") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("We’ll send your items to their sellers as separate orders.")
                    Text("Order total  ·  MWK ${money(cart.total)}", fontWeight = FontWeight.Bold, color = Brown)
                    Text(
                        "Sellers will contact you to arrange payment and delivery. Nothing is charged in the app.",
                        color = Muted,
                    )
                }
            },
            confirmButton = {
                Button(onClick = {
                    checkoutPrompt = false
                    val activeToken = token ?: return@Button
                    launchAction {
                        val count = api.checkout(activeToken)
                        cart = ShoppingCart(emptyList(), 0)
                        checkoutConfirmation = "$count order${if (count == 1) "" else "s"} sent"
                    }
                }) { Text("Place order") }
            },
            dismissButton = {
                OutlinedButton(onClick = { checkoutPrompt = false }) { Text("Keep shopping") }
            },
        )
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .background(BrightOrange),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(Icons.Filled.ShoppingBag, contentDescription = null, tint = Color.White)
                        }
                        Spacer(Modifier.width(10.dp))
                        Text("Luxeora", fontWeight = FontWeight.Bold, color = Ink)
                    }
                },
                actions = {
                    if (token != null) {
                        Text(
                            "Signed in",
                            color = Brown,
                            style = MaterialTheme.typography.labelMedium,
                            modifier = Modifier.padding(end = 16.dp),
                        )
                    }
                },
            )
        },
        snackbarHost = { SnackbarHost(snackbarHost) },
        bottomBar = {
            NavigationBar(containerColor = Color.White) {
                Destination.entries.forEach { item ->
                    NavigationBarItem(
                        selected = destination == item,
                        onClick = { destination = item },
                        icon = {
                            Icon(
                                imageVector = when (item) {
                                    Destination.Shop -> Icons.Filled.Home
                                    Destination.Cart -> Icons.Filled.ShoppingCart
                                    Destination.Orders -> Icons.Filled.ShoppingBag
                                    Destination.Sell -> Icons.Filled.Storefront
                                    Destination.Account -> Icons.Filled.AccountCircle
                                },
                                contentDescription = item.title,
                            )
                        },
                        label = { Text(item.title) },
                    )
                }
            }
        },
        containerColor = Canvas,
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(horizontal = 16.dp),
        ) {
            error?.let { MessageBanner(it) }
            Box(Modifier.weight(1f).fillMaxWidth()) {
                when (destination) {
                    Destination.Shop -> ShopScreen(
                        query = query,
                        onQueryChange = { query = it },
                        products = products,
                        loading = loadingProducts,
                        busy = busy,
                        api = api,
                        onAdd = { product ->
                            val activeToken = token
                            if (activeToken == null) {
                                destination = Destination.Account
                            } else {
                                launchAction {
                                    api.addToCart(activeToken, product.id)
                                    snackbarHost.showSnackbar("${product.name} added to cart")
                                }
                            }
                        },
                    )
                    Destination.Cart -> CartScreen(
                        token = token,
                        cart = cart,
                        busy = busy,
                        onSignIn = { destination = Destination.Account },
                        onRefresh = { activeToken ->
                            launchAction { cart = api.cart(activeToken) }
                        },
                        onQuantityChange = { line, quantity ->
                            val activeToken = token
                            if (activeToken != null) {
                                launchAction {
                                    if (quantity <= 0) api.removeFromCart(activeToken, line.productId)
                                    else api.updateQuantity(activeToken, line.productId, quantity)
                                    cart = api.cart(activeToken)
                                }
                            }
                        },
                        onCheckout = {
                            if (token == null) destination = Destination.Account
                            else checkoutPrompt = true
                        },
                    )
                    Destination.Orders -> OrdersScreen(
                        token = token,
                        orders = orders,
                        busy = busy,
                        onSignIn = { destination = Destination.Account },
                        onRefresh = { activeToken -> launchAction { orders = api.orders(activeToken) } },
                        onCancelOrder = { order ->
                            token?.let { activeToken ->
                                launchAction {
                                    api.cancelOrder(activeToken, order.id)
                                    orders = api.orders(activeToken)
                                    snackbarHost.showSnackbar("Order #${order.id} cancelled")
                                }
                            }
                        },
                    )
                    Destination.Sell -> SellScreen(
                        token = token,
                        products = sellerProducts,
                        orders = sellerOrders,
                        busy = busy,
                        onSignIn = { destination = Destination.Account },
                        onRefresh = {
                            token?.let { activeToken ->
                                launchAction {
                                    sellerProducts = api.myProducts(activeToken)
                                    sellerOrders = api.sellerOrders(activeToken)
                                }
                            }
                        },
                        onCreateProduct = { name, description, price, onCreated ->
                            token?.let { activeToken ->
                                launchAction {
                                    val productId = api.createProduct(activeToken, name, description, price)
                                    sellerProducts = listOf(
                                        Product(productId, name, description.takeIf(String::isNotBlank), price, emptyList()),
                                    ) + sellerProducts
                                    onCreated()
                                    snackbarHost.showSnackbar("Your listing is live")
                                }
                            }
                        },
                        onUpdateOrder = { order, status ->
                            val activeToken = token ?: return@SellScreen
                            launchAction {
                                api.setOrderStatus(activeToken, order.id, status)
                                sellerOrders = api.sellerOrders(activeToken)
                            }
                        },
                    )
                    Destination.Account -> AccountScreen(
                        token = token,
                        api = api,
                        busy = busy,
                        onLogin = { newToken ->
                            tokenStore.write(newToken)
                            token = newToken
                            destination = Destination.Shop
                        },
                        onLogout = {
                            tokenStore.clear()
                            token = null
                        },
                        onBusy = { busy = it },
                        onError = { error = it },
                    )
                }
            }
        }
    }
}

@Composable
private fun ShopScreen(
    query: String,
    onQueryChange: (String) -> Unit,
    products: List<Product>,
    loading: Boolean,
    busy: Boolean,
    api: ApiClient,
    onAdd: (Product) -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        Card(
            modifier = Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 16.dp),
            shape = RoundedCornerShape(24.dp),
            colors = CardDefaults.cardColors(containerColor = PaleOrange),
        ) {
            Column(Modifier.padding(20.dp)) {
                Text("A little joy, close to home", color = Brown, style = MaterialTheme.typography.labelLarge)
                Text(
                    "Find your next\nfavorite thing.",
                    style = MaterialTheme.typography.headlineMedium,
                    fontWeight = FontWeight.Bold,
                    color = Ink,
                    modifier = Modifier.padding(top = 6.dp),
                )
                Text(
                    "Thoughtful finds from sellers in your community.",
                    color = Muted,
                    modifier = Modifier.padding(top = 6.dp),
                )
            }
        }
        OutlinedTextField(
            value = query,
            onValueChange = onQueryChange,
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
            label = { Text("What are you looking for?") },
            shape = RoundedCornerShape(18.dp),
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(vertical = 14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Made to be found", fontWeight = FontWeight.Bold, fontSize = 20.sp)
            Text("Showing ${products.size}", color = Muted, style = MaterialTheme.typography.labelMedium)
        }
        when {
            loading -> Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = OrangeDark)
            }
            products.isEmpty() && query.isNotBlank() -> EmptyState(
                "No finds match that search yet.",
                "Clear search",
                { onQueryChange("") },
                Modifier.weight(1f),
            )
            products.isEmpty() -> Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                Text("New finds are on their way.", color = Muted)
            }
            else -> LazyVerticalGrid(
                columns = GridCells.Adaptive(minSize = 155.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.weight(1f),
            ) {
                items(products, key = Product::id) { product ->
                    ProductCard(
                        product = product,
                        imageUrl = api.imageUrl(product.images.firstOrNull()),
                        busy = busy,
                        onAdd = { onAdd(product) },
                    )
                }
            }
        }
    }
}

@Composable
private fun ProductCard(product: Product, imageUrl: String?, busy: Boolean, onAdd: () -> Unit) {
    Card(
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = Color.White),
        elevation = CardDefaults.cardElevation(defaultElevation = 1.dp),
    ) {
        Column {
            if (imageUrl != null) {
                AsyncImage(
                    model = imageUrl,
                    contentDescription = product.name,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(155.dp)
                        .clip(RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp)),
                )
            } else {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(155.dp)
                        .background(PaleOrange),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        product.name.take(1).uppercase(),
                        color = OrangeDark,
                        fontSize = 44.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
            Column(Modifier.padding(12.dp)) {
                Text(
                    product.name,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 2,
                    minLines = 2,
                )
                product.description?.takeIf(String::isNotBlank)?.let {
                    Spacer(Modifier.height(4.dp))
                    Text(it, color = Muted, maxLines = 2, style = MaterialTheme.typography.bodySmall)
                }
                Spacer(Modifier.height(3.dp))
                Text("MWK ${money(product.price)}", color = Brown, fontWeight = FontWeight.Bold)
                Spacer(Modifier.height(10.dp))
                Button(
                    onClick = onAdd,
                    enabled = !busy,
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Icon(Icons.Filled.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Add to cart")
                }
            }
        }
    }
}

@Composable
private fun CartScreen(
    token: String?,
    cart: ShoppingCart,
    busy: Boolean,
    onSignIn: () -> Unit,
    onRefresh: (String) -> Unit,
    onQuantityChange: (CartLine, Int) -> Unit,
    onCheckout: () -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        ScreenTitle("Your cart")
        if (token == null) {
            EmptyState("Log in to see your cart.", "Log in", onSignIn, Modifier.weight(1f))
        } else if (cart.items.isEmpty()) {
            EmptyState(
                "Your cart is waiting for something lovely.",
                "Refresh cart",
                { onRefresh(token) },
                Modifier.weight(1f),
            )
        } else {
            LazyColumn(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                items(cart.items, key = CartLine::productId) { line ->
                    CartItem(line, busy, onQuantityChange)
                }
            }
            HorizontalDivider(color = PaleOrange)
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(vertical = 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("Total", fontWeight = FontWeight.SemiBold)
                Text("MWK ${money(cart.total)}", fontWeight = FontWeight.Bold, color = Brown)
            }
            Button(
                onClick = onCheckout,
                enabled = !busy,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 12.dp),
                shape = RoundedCornerShape(16.dp),
            ) { Text("Continue to order") }
        }
    }
}

@Composable
private fun CartItem(
    line: CartLine,
    busy: Boolean,
    onQuantityChange: (CartLine, Int) -> Unit,
) {
    Card(
        colors = CardDefaults.cardColors(containerColor = Color.White),
        shape = RoundedCornerShape(18.dp),
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .size(64.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(PaleOrange),
                contentAlignment = Alignment.Center,
            ) {
                Text(line.name.take(1).uppercase(), color = OrangeDark, fontWeight = FontWeight.Bold)
            }
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                Text(line.name, fontWeight = FontWeight.SemiBold, maxLines = 2)
                Text("MWK ${money(line.lineTotal)}", color = Brown, fontWeight = FontWeight.Bold)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(
                        onClick = { onQuantityChange(line, line.quantity - 1) },
                        enabled = !busy,
                        modifier = Modifier.size(34.dp),
                    ) {
                        Icon(Icons.Filled.Remove, contentDescription = "Reduce quantity")
                    }
                    Text("${line.quantity}", modifier = Modifier.padding(horizontal = 8.dp))
                    IconButton(
                        onClick = { onQuantityChange(line, line.quantity + 1) },
                        enabled = !busy,
                        modifier = Modifier.size(34.dp),
                    ) {
                        Icon(Icons.Filled.Add, contentDescription = "Increase quantity")
                    }
                }
            }
            IconButton(
                onClick = { onQuantityChange(line, 0) },
                enabled = !busy,
            ) {
                Icon(Icons.Filled.DeleteOutline, contentDescription = "Remove ${line.name}", tint = Muted)
            }
        }
    }
}

@Composable
private fun OrdersScreen(
    token: String?,
    orders: List<MarketplaceOrder>,
    busy: Boolean,
    onSignIn: () -> Unit,
    onRefresh: (String) -> Unit,
    onCancelOrder: (MarketplaceOrder) -> Unit,
) {
    var orderToCancel by remember { mutableStateOf<MarketplaceOrder?>(null) }
    orderToCancel?.let { order ->
        AlertDialog(
            onDismissRequest = { orderToCancel = null },
            title = { Text("Cancel order #${order.id}?") },
            text = { Text("This order will be closed as cancelled. Contact the seller if you need help.") },
            confirmButton = {
                Button(onClick = {
                    orderToCancel = null
                    onCancelOrder(order)
                }, enabled = !busy) { Text("Cancel order") }
            },
            dismissButton = {
                OutlinedButton(onClick = { orderToCancel = null }) { Text("Keep order") }
            },
        )
    }
    Column(Modifier.fillMaxSize()) {
        ScreenTitle("My orders")
        if (token == null) {
            EmptyState("Log in to see your orders.", "Log in", onSignIn, Modifier.weight(1f))
        } else if (orders.isEmpty()) {
            EmptyState(
                "Your orders will appear here.",
                "Refresh orders",
                { onRefresh(token) },
                Modifier.weight(1f),
            )
        } else {
            LazyColumn(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                items(orders, key = MarketplaceOrder::id) { order ->
                    Card(
                        colors = CardDefaults.cardColors(containerColor = Color.White),
                        shape = RoundedCornerShape(20.dp),
                    ) {
                        Column(Modifier.padding(16.dp)) {
                            Row(
                                Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text("Order #${order.id}", fontWeight = FontWeight.Bold)
                                StatusPill(order.status)
                            }
                            Text(order.createdAt.take(10), color = Muted, style = MaterialTheme.typography.bodySmall)
                            Spacer(Modifier.height(10.dp))
                            order.items.forEach { item ->
                                Row(
                                    Modifier
                                        .fillMaxWidth()
                                        .padding(vertical = 3.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text("${item.quantity} × ${item.name}", modifier = Modifier.weight(1f))
                                    Text("MWK ${money(item.lineTotal)}", color = Brown)
                                }
                            }
                            HorizontalDivider(Modifier.padding(vertical = 10.dp), color = PaleOrange)
                            Text("Seller: ${order.contactName}", fontWeight = FontWeight.Medium)
                            Text("Contact: ${order.contactPhone}", color = Muted)
                            Text(
                                "MWK ${money(order.total)}",
                                fontWeight = FontWeight.Bold,
                                color = Brown,
                                modifier = Modifier
                                    .align(Alignment.End)
                                    .padding(top = 8.dp),
                            )
                            if (order.status == "pending") {
                                OutlinedButton(
                                    onClick = { orderToCancel = order },
                                    enabled = !busy,
                                    modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                                    shape = RoundedCornerShape(14.dp),
                                ) { Text("Cancel order") }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SellScreen(
    token: String?,
    products: List<Product>,
    orders: List<MarketplaceOrder>,
    busy: Boolean,
    onSignIn: () -> Unit,
    onRefresh: () -> Unit,
    onCreateProduct: (String, String, Long, () -> Unit) -> Unit,
    onUpdateOrder: (MarketplaceOrder, String) -> Unit,
) {
    var showingOrders by rememberSaveable { mutableStateOf(false) }
    var creatingListing by rememberSaveable { mutableStateOf(false) }
    var name by rememberSaveable { mutableStateOf("") }
    var description by rememberSaveable { mutableStateOf("") }
    var price by rememberSaveable { mutableStateOf("") }
    var pendingAction by remember { mutableStateOf<Pair<MarketplaceOrder, String>?>(null) }

    pendingAction?.let { (order, status) ->
        AlertDialog(
            onDismissRequest = { pendingAction = null },
            title = { Text(if (status == "completed") "Complete this sale?" else "Cancel this order?") },
            text = {
                Text(
                    if (status == "completed") {
                        "Mark order #${order.id} as completed after you’ve handed over the items."
                    } else {
                        "This will close order #${order.id} as cancelled."
                    },
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        pendingAction = null
                        onUpdateOrder(order, status)
                    },
                    enabled = !busy,
                ) { Text(if (status == "completed") "Complete sale" else "Cancel order") }
            },
            dismissButton = {
                OutlinedButton(onClick = { pendingAction = null }) { Text("Keep order") }
            },
        )
    }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(top = 16.dp, bottom = 10.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column {
                Text("Your seller studio", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
                Text("List with care. Sell with confidence.", color = Muted)
            }
            IconButton(onClick = onRefresh, enabled = token != null && !busy) {
                Icon(Icons.Filled.Refresh, contentDescription = "Refresh seller data", tint = Brown)
            }
        }

        if (token == null) {
            EmptyState("Sign in to list products and manage your sales.", "Log in", onSignIn, Modifier.weight(1f))
        } else if (creatingListing) {
            Card(
                modifier = Modifier.fillMaxWidth().padding(top = 6.dp),
                colors = CardDefaults.cardColors(containerColor = Color.White),
                shape = RoundedCornerShape(22.dp),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(18.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text("Create a listing", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                    Text("A clear title and honest details help the right buyer find it.", color = Muted)
                    AccountField("Listing title", name, { name = it })
                    AccountField(
                        "Description (optional)",
                        description,
                        { description = it },
                    )
                    AccountField(
                        "Price in MWK",
                        price,
                        { input -> if (input.all(Char::isDigit)) price = input },
                        keyboardType = KeyboardType.Number,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedButton(
                            onClick = { creatingListing = false },
                            enabled = !busy,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(16.dp),
                        ) { Text("Not now") }
                        Button(
                            onClick = {
                                val amount = price.toLongOrNull()
                                if (name.isBlank() || amount == null || amount <= 0) return@Button
                                onCreateProduct(name.trim(), description.trim(), amount) {
                                    creatingListing = false
                                    name = ""
                                    description = ""
                                    price = ""
                                }
                            },
                            enabled = !busy && name.isNotBlank() && (price.toLongOrNull() ?: 0) > 0,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(16.dp),
                        ) {
                            if (busy) {
                                CircularProgressIndicator(Modifier.size(18.dp), color = Color.White, strokeWidth = 2.dp)
                                Spacer(Modifier.width(8.dp))
                            }
                            Text("Publish listing")
                        }
                    }
                    Text(
                        "Your listing goes live immediately. Add photos and edit details from the web app.",
                        color = Muted,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        } else {
            Row(
                Modifier.fillMaxWidth().padding(bottom = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                SellerSectionButton(
                    title = "My listings",
                    selected = !showingOrders,
                    modifier = Modifier.weight(1f),
                ) { showingOrders = false }
                SellerSectionButton(
                    title = "Sales (${orders.count { it.status == "pending" }} pending)",
                    selected = showingOrders,
                    modifier = Modifier.weight(1f),
                ) { showingOrders = true }
            }
            if (showingOrders) {
                if (orders.isEmpty()) {
                    EmptyState(
                        "When a buyer orders from you, it’ll show up here.",
                        "Refresh sales",
                        onRefresh,
                        Modifier.weight(1f),
                    )
                } else {
                    LazyColumn(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        items(orders, key = MarketplaceOrder::id) { order ->
                            SellerOrderCard(order, busy) { status -> pendingAction = order to status }
                        }
                    }
                }
            } else {
                Row(
                    Modifier.fillMaxWidth().padding(bottom = 10.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("${products.size} active listing${if (products.size == 1) "" else "s"}", color = Muted)
                    Button(
                        onClick = { creatingListing = true },
                        enabled = !busy,
                        shape = RoundedCornerShape(14.dp),
                    ) {
                        Icon(Icons.Filled.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(4.dp))
                        Text("New listing")
                    }
                }
                if (products.isEmpty()) {
                    EmptyState(
                        "Your shop starts with one good listing.",
                        "Create a listing",
                        { creatingListing = true },
                        Modifier.weight(1f),
                    )
                } else {
                    LazyColumn(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        items(products, key = Product::id) { product ->
                            SellerListingCard(product)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SellerSectionButton(
    title: String,
    selected: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    if (selected) {
        Button(
            onClick = onClick,
            modifier = modifier,
            shape = RoundedCornerShape(14.dp),
        ) { Text(title, maxLines = 1) }
    } else {
        OutlinedButton(
            onClick = onClick,
            modifier = modifier,
            shape = RoundedCornerShape(14.dp),
        ) { Text(title, maxLines = 1) }
    }
}

@Composable
private fun SellerListingCard(product: Product) {
    Card(colors = CardDefaults.cardColors(containerColor = Color.White), shape = RoundedCornerShape(18.dp)) {
        Row(
            Modifier.fillMaxWidth().padding(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier.size(56.dp).clip(RoundedCornerShape(16.dp)).background(PaleOrange),
                contentAlignment = Alignment.Center,
            ) {
                Text(product.name.take(1).uppercase(), color = OrangeDark, fontWeight = FontWeight.Bold, fontSize = 22.sp)
            }
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                Text(product.name, fontWeight = FontWeight.SemiBold, maxLines = 2)
                Text(
                    product.description?.takeIf(String::isNotBlank) ?: "No description added",
                    color = Muted,
                    maxLines = 1,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            Text("MWK ${money(product.price)}", color = Brown, fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
private fun SellerOrderCard(
    order: MarketplaceOrder,
    busy: Boolean,
    onAction: (String) -> Unit,
) {
    Card(colors = CardDefaults.cardColors(containerColor = Color.White), shape = RoundedCornerShape(20.dp)) {
        Column(Modifier.fillMaxWidth().padding(16.dp)) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column {
                    Text("Order #${order.id}", fontWeight = FontWeight.Bold)
                    Text(order.createdAt.take(10), color = Muted, style = MaterialTheme.typography.bodySmall)
                }
                StatusPill(order.status)
            }
            HorizontalDivider(Modifier.padding(vertical = 12.dp), color = PaleOrange)
            order.items.forEach { item ->
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 3.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("${item.quantity} × ${item.name}", modifier = Modifier.weight(1f))
                    Text("MWK ${money(item.lineTotal)}", color = Brown)
                }
            }
            Spacer(Modifier.height(10.dp))
            Text("Buyer: ${order.contactName}", fontWeight = FontWeight.Medium)
            Text("Contact: ${order.contactPhone}", color = Muted)
            Text("Order total  ·  MWK ${money(order.total)}", color = Brown, fontWeight = FontWeight.Bold, modifier = Modifier.padding(top = 8.dp))
            if (order.status == "pending") {
                Row(
                    Modifier.fillMaxWidth().padding(top = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    OutlinedButton(
                        onClick = { onAction("cancelled") },
                        enabled = !busy,
                        modifier = Modifier.weight(1f),
                        shape = RoundedCornerShape(14.dp),
                    ) { Text("Cancel") }
                    Button(
                        onClick = { onAction("completed") },
                        enabled = !busy,
                        modifier = Modifier.weight(1f),
                        shape = RoundedCornerShape(14.dp),
                    ) { Text("Mark completed") }
                }
            }
        }
    }
}

@Composable
private fun StatusPill(status: String) {
    val color = when (status) {
        "completed" -> Color(0xFF2E6C4D)
        "cancelled" -> Color(0xFF9A4C48)
        else -> Brown
    }
    Box(
        Modifier.clip(CircleShape).background(PaleOrange).padding(horizontal = 10.dp, vertical = 5.dp),
    ) {
        Text(status.replaceFirstChar(Char::uppercase), color = color, style = MaterialTheme.typography.labelMedium)
    }
}

@Composable
private fun AccountScreen(
    token: String?,
    api: ApiClient,
    busy: Boolean,
    onLogin: (String) -> Unit,
    onLogout: () -> Unit,
    onBusy: (Boolean) -> Unit,
    onError: (String?) -> Unit,
) {
    var registering by rememberSaveable { mutableStateOf(false) }
    var email by rememberSaveable { mutableStateOf("") }
    var password by rememberSaveable { mutableStateOf("") }
    var username by rememberSaveable { mutableStateOf("") }
    var firstname by rememberSaveable { mutableStateOf("") }
    var lastname by rememberSaveable { mutableStateOf("") }
    var phone by rememberSaveable { mutableStateOf("") }
    var passwordVisible by rememberSaveable { mutableStateOf(false) }
    var verificationSent by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()

    Column(
        Modifier
            .fillMaxSize()
            .padding(top = 20.dp)
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        ScreenTitle("A warmer way to shop")
        if (token != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color.White),
                shape = RoundedCornerShape(22.dp),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(20.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text("You’re part of Luxeora", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                    Text("Shop independent finds, keep track of your orders, or start selling.", color = Muted)
                    FilledTonalButton(onClick = onLogout) { Text("Log out") }
                }
            }
        } else if (verificationSent) {
            Card(colors = CardDefaults.cardColors(containerColor = PaleOrange)) {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Check your inbox", fontWeight = FontWeight.Bold, color = Brown)
                    Text("We sent a verification link to $email. Verify your email, then log in.")
                    OutlinedButton(onClick = { verificationSent = false; registering = false }) {
                        Text("Back to log in")
                    }
                }
            }
        } else {
            Card(
                colors = CardDefaults.cardColors(containerColor = Color.White),
                shape = RoundedCornerShape(22.dp),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(18.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        if (registering) "Create your account" else "Welcome back",
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.Bold,
                    )
                    Text(
                        if (registering) "A few details, then we’ll send you a secure verification link."
                        else "Sign in to pick up where you left off.",
                        color = Muted,
                    )
                    if (registering) {
                        AccountField("Username", username, { username = it })
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            AccountField("First name", firstname, { firstname = it }, modifier = Modifier.weight(1f))
                            AccountField("Last name", lastname, { lastname = it }, modifier = Modifier.weight(1f))
                        }
                        AccountField("Phone number", phone, { phone = it }, keyboardType = KeyboardType.Phone)
                    }
                    AccountField("Email address", email, { email = it }, keyboardType = KeyboardType.Email)
                    AccountField(
                        "Password",
                        password,
                        { password = it },
                        keyboardType = KeyboardType.Password,
                        password = true,
                        passwordVisible = passwordVisible,
                        onPasswordVisibilityChange = { passwordVisible = !passwordVisible },
                    )
                    if (registering) {
                        Text("Use at least 8 characters. We’ll email a link to verify your address.", color = Muted, style = MaterialTheme.typography.bodySmall)
                    }
                    Button(
                        onClick = {
                            val cleanEmail = email.trim()
                            when {
                                !cleanEmail.contains('@') -> {
                                    onError("Enter a valid email address.")
                                    return@Button
                                }
                                password.length < 8 -> {
                                    onError("Use a password with at least 8 characters.")
                                    return@Button
                                }
                                registering && listOf(username, firstname, lastname, phone).any { it.isBlank() } -> {
                                    onError("Complete each field to create your account.")
                                    return@Button
                                }
                            }
                            scope.launch {
                                onBusy(true)
                                onError(null)
                                try {
                                    if (registering) {
                                        api.signup(
                                            SignupDetails(
                                                username.trim(),
                                                firstname.trim(),
                                                lastname.trim(),
                                                phone.trim(),
                                                cleanEmail,
                                                password,
                                            ),
                                        )
                                        verificationSent = true
                                    } else {
                                        onLogin(api.login(cleanEmail, password))
                                    }
                                } catch (failure: ApiFailure) {
                                    onError(failure.message)
                                } finally {
                                    onBusy(false)
                                }
                            }
                        },
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        if (busy) {
                            CircularProgressIndicator(Modifier.size(18.dp), color = Color.White, strokeWidth = 2.dp)
                            Spacer(Modifier.width(8.dp))
                        }
                        Text(if (registering) "Create account" else "Log in")
                    }
                    OutlinedButton(
                        onClick = { registering = !registering; onError(null) },
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Text(if (registering) "I already have an account" else "New to Luxeora? Create account")
                    }
                }
            }
        }
    }
}

@Composable
private fun AccountField(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    keyboardType: KeyboardType = KeyboardType.Text,
    password: Boolean = false,
    passwordVisible: Boolean = false,
    onPasswordVisibilityChange: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = modifier.fillMaxWidth(),
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(
            keyboardType = keyboardType,
            capitalization = if (
                password || keyboardType == KeyboardType.Email || keyboardType == KeyboardType.Phone
            ) {
                KeyboardCapitalization.None
            } else {
                KeyboardCapitalization.Words
            },
            imeAction = ImeAction.Next,
        ),
        visualTransformation = if (password && !passwordVisible) PasswordVisualTransformation() else VisualTransformation.None,
        trailingIcon = if (password && onPasswordVisibilityChange != null) {
            {
                IconButton(onClick = onPasswordVisibilityChange) {
                    Icon(
                        if (passwordVisible) Icons.Filled.VisibilityOff else Icons.Filled.Visibility,
                        contentDescription = if (passwordVisible) "Hide password" else "Show password",
                    )
                }
            }
        } else {
            null
        },
        shape = RoundedCornerShape(16.dp),
    )
}

@Composable
private fun EmptyState(
    message: String,
    action: String,
    onAction: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier
            .fillMaxSize()
            .padding(24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(
                Modifier
                    .size(64.dp)
                    .clip(CircleShape)
                    .background(PaleOrange),
                contentAlignment = Alignment.Center,
            ) {
                Text("N", color = OrangeDark, fontSize = 28.sp, fontWeight = FontWeight.Bold)
            }
            Spacer(Modifier.height(14.dp))
            Text(message, color = Muted)
            Spacer(Modifier.height(14.dp))
            OutlinedButton(onClick = onAction, shape = RoundedCornerShape(14.dp)) { Text(action) }
        }
    }
}

@Composable
private fun ScreenTitle(title: String) {
    Text(
        title,
        style = MaterialTheme.typography.headlineSmall,
        fontWeight = FontWeight.Bold,
        color = Ink,
        modifier = Modifier.padding(top = 16.dp, bottom = 12.dp),
    )
}

@Composable
private fun MessageBanner(message: String) {
    Card(
        Modifier
            .fillMaxWidth()
            .padding(top = 8.dp),
        colors = CardDefaults.cardColors(containerColor = Color(0xFFFFE9E7)),
        shape = RoundedCornerShape(14.dp),
    ) {
        Text(message, color = Color(0xFF8F302B), modifier = Modifier.padding(12.dp))
    }
}

private fun money(amount: Long): String = "%,d".format(amount)
