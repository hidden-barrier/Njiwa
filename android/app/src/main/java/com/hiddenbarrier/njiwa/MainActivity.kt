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
import androidx.compose.material.icons.filled.ShoppingBag
import androidx.compose.material.icons.filled.ShoppingCart
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Divider
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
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
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private val Rose = Color(0xFFB64B75)
private val Plum = Color(0xFF6F4058)
private val Cream = Color(0xFFFFFAFD)
private val Blush = Color(0xFFF7E7EF)
private val Ink = Color(0xFF33242B)
private val Muted = Color(0xFF816F77)

private enum class Destination(val title: String) {
    Shop("Shop"),
    Cart("Cart"),
    Orders("Orders"),
    Account("Account"),
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            NjiwaTheme {
                MarketplaceApp(
                    api = remember { ApiClient(BuildConfig.API_BASE_URL) },
                    tokenStore = remember { TokenStore(applicationContext) },
                )
            }
        }
    }
}

@Composable
private fun NjiwaTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = lightColorScheme(
            primary = Rose,
            onPrimary = Color.White,
            secondary = Plum,
            background = Cream,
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
    var cart by remember { mutableStateOf(ShoppingCart(emptyList(), 0)) }
    var orders by remember { mutableStateOf<List<MarketplaceOrder>>(emptyList()) }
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
                Text("Your cart will be sent to the sellers. They’ll contact you to arrange payment and delivery.")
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
                                .background(Rose),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text("N", color = Color.White, fontWeight = FontWeight.Bold)
                        }
                        Spacer(Modifier.width(10.dp))
                        Text("Njiwa", fontWeight = FontWeight.Bold, color = Ink)
                    }
                },
                actions = {
                    if (token != null) {
                        Text(
                            "Signed in",
                            color = Plum,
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
        containerColor = Cream,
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
                        onSignIn = { destination = Destination.Account },
                        onRefresh = { activeToken -> launchAction { orders = api.orders(activeToken) } },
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
        Text(
            "Good finds, from independent sellers.",
            style = MaterialTheme.typography.headlineMedium,
            fontWeight = FontWeight.Bold,
            color = Ink,
            modifier = Modifier.padding(top = 18.dp, bottom = 6.dp),
        )
        Text(
            "Discover local listings and shop directly from sellers.",
            color = Muted,
            modifier = Modifier.padding(bottom = 16.dp),
        )
        OutlinedTextField(
            value = query,
            onValueChange = onQueryChange,
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
            label = { Text("Search listings") },
            shape = RoundedCornerShape(18.dp),
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(vertical = 14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Latest listings", fontWeight = FontWeight.Bold, fontSize = 20.sp)
            Text("${products.size} found", color = Muted, style = MaterialTheme.typography.labelMedium)
        }
        when {
            loading -> Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = Rose)
            }
            products.isEmpty() -> Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                Text("No listings found yet.", color = Muted)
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
                        .background(Blush),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        product.name.take(1).uppercase(),
                        color = Rose,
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
                Spacer(Modifier.height(3.dp))
                Text("MWK ${money(product.price)}", color = Plum, fontWeight = FontWeight.Bold)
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
            Divider(color = Blush)
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(vertical = 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("Total", fontWeight = FontWeight.SemiBold)
                Text("MWK ${money(cart.total)}", fontWeight = FontWeight.Bold, color = Plum)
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
                    .background(Blush),
                contentAlignment = Alignment.Center,
            ) {
                Text(line.name.take(1).uppercase(), color = Rose, fontWeight = FontWeight.Bold)
            }
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                Text(line.name, fontWeight = FontWeight.SemiBold, maxLines = 2)
                Text("MWK ${money(line.lineTotal)}", color = Plum, fontWeight = FontWeight.Bold)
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
    onSignIn: () -> Unit,
    onRefresh: (String) -> Unit,
) {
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
                                Text(
                                    order.status.replaceFirstChar(Char::uppercase),
                                    color = Plum,
                                    fontWeight = FontWeight.SemiBold,
                                )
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
                                    Text("MWK ${money(item.lineTotal)}", color = Plum)
                                }
                            }
                            Divider(Modifier.padding(vertical = 10.dp), color = Blush)
                            Text("Seller: ${order.contactName}", fontWeight = FontWeight.Medium)
                            Text("Contact: ${order.contactPhone}", color = Muted)
                            Text(
                                "MWK ${money(order.total)}",
                                fontWeight = FontWeight.Bold,
                                color = Plum,
                                modifier = Modifier
                                    .align(Alignment.End)
                                    .padding(top = 8.dp),
                            )
                        }
                    }
                }
            }
        }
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
    var verificationSent by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()

    Column(
        Modifier
            .fillMaxSize()
            .padding(top = 20.dp)
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        ScreenTitle(if (token == null) "Welcome to Njiwa" else "Your account")
        if (token != null) {
            Text("You’re signed in and ready to shop.", color = Muted)
            FilledTonalButton(onClick = onLogout) { Text("Log out") }
        } else if (verificationSent) {
            Card(colors = CardDefaults.cardColors(containerColor = Blush)) {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Check your inbox", fontWeight = FontWeight.Bold, color = Plum)
                    Text("We sent a verification link to $email. Verify your email, then log in.")
                    OutlinedButton(onClick = { verificationSent = false; registering = false }) {
                        Text("Back to log in")
                    }
                }
            }
        } else {
            Text(
                if (registering) "Create an account to keep your orders together."
                else "Log in to add items to your cart and manage orders.",
                color = Muted,
            )
            if (registering) {
                AccountField("Username", username, { username = it })
                AccountField("First name", firstname, { firstname = it })
                AccountField("Last name", lastname, { lastname = it })
                AccountField("Phone", phone, { phone = it }, keyboardType = KeyboardType.Phone)
            }
            AccountField("Email", email, { email = it }, keyboardType = KeyboardType.Email)
            AccountField(
                "Password",
                password,
                { password = it },
                keyboardType = KeyboardType.Password,
                password = true,
            )
            Button(
                onClick = {
                    scope.launch {
                        onBusy(true)
                        onError(null)
                        try {
                            if (registering) {
                                api.signup(SignupDetails(username, firstname, lastname, phone, email, password))
                                verificationSent = true
                            } else {
                                onLogin(api.login(email, password))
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
                Text(if (registering) "Create account" else "Log in")
            }
            OutlinedButton(
                onClick = { registering = !registering; onError(null) },
                enabled = !busy,
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(16.dp),
            ) {
                Text(if (registering) "I already have an account" else "Create a new account")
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
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = Modifier.fillMaxWidth(),
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = keyboardType),
        visualTransformation = if (password) PasswordVisualTransformation() else androidx.compose.ui.text.input.VisualTransformation.None,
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
                    .background(Blush),
                contentAlignment = Alignment.Center,
            ) {
                Text("N", color = Rose, fontSize = 28.sp, fontWeight = FontWeight.Bold)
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
