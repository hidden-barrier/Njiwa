package com.hiddenbarrier.njiwa

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

data class Product(
    val id: Int,
    val name: String,
    val description: String?,
    val price: Long,
    val images: List<String>,
)

data class CartLine(
    val productId: Int,
    val name: String,
    val price: Long,
    val quantity: Int,
    val lineTotal: Long,
    val image: String?,
)

data class ShoppingCart(val items: List<CartLine>, val total: Long)

data class OrderItem(val name: String, val quantity: Int, val lineTotal: Long)

data class MarketplaceOrder(
    val id: Int,
    val total: Long,
    val status: String,
    val createdAt: String,
    val contactName: String,
    val contactPhone: String,
    val items: List<OrderItem>,
)

data class SignupDetails(
    val username: String,
    val firstname: String,
    val lastname: String,
    val phone: String,
    val email: String,
    val password: String,
)

class ApiFailure(val status: Int?, message: String) : Exception(message)

class ApiClient(private val baseUrl: String) {
    suspend fun products(query: String): List<Product> = withContext(Dispatchers.IO) {
        val encoded = URLEncoder.encode(query, Charsets.UTF_8.name())
        decodeResponse {
            val response = request("GET", "/products?q=$encoded")
            parseProducts(JSONArray(response))
        }
    }

    suspend fun login(email: String, password: String): String = withContext(Dispatchers.IO) {
        try {
            decodeResponse {
                val body = JSONObject().put("email", email).put("password", password)
                JSONObject(request("POST", "/login", body = body)).getString("token")
            }
        } catch (failure: ApiFailure) {
            if (failure.status == 401) throw ApiFailure(401, "Email or password is incorrect.")
            throw failure
        }
    }

    suspend fun signup(details: SignupDetails) = withContext(Dispatchers.IO) {
        val body = JSONObject()
            .put("username", details.username)
            .put("firstname", details.firstname)
            .put("lastname", details.lastname)
            .put("phone", details.phone)
            .put("email", details.email)
            .put("password", details.password)
        try {
            request("POST", "/signup", body = body, expectedStatuses = setOf(202))
        } catch (failure: ApiFailure) {
            when (failure.status) {
                400 -> throw ApiFailure(400, "Check your details and use a password with at least 8 characters.")
                409 -> throw ApiFailure(409, "That username or email is already in use.")
                429 -> throw ApiFailure(429, "Too many signup attempts. Please wait before trying again.")
                503 -> throw ApiFailure(503, "Verification email could not be sent. Please try again later.")
                else -> throw failure
            }
        }
    }

    suspend fun addToCart(token: String, productId: Int) = withContext(Dispatchers.IO) {
        val body = JSONObject().put("product_id", productId).put("quantity", 1)
        request("POST", "/cart", token, body, setOf(200))
    }

    suspend fun cart(token: String): ShoppingCart = withContext(Dispatchers.IO) {
        decodeResponse {
            val response = JSONObject(request("GET", "/cart", token))
            val items = response.getJSONArray("items").let { array ->
                (0 until array.length()).map { index ->
                    val item = array.getJSONObject(index)
                    CartLine(
                        productId = item.getInt("product_id"),
                        name = item.getString("name"),
                        price = item.getLong("price"),
                        quantity = item.getInt("quantity"),
                        lineTotal = item.getLong("line_total"),
                        image = item.optString("image").takeIf(String::isNotBlank),
                    )
                }
            }
            ShoppingCart(items, response.getLong("total"))
        }
    }

    suspend fun updateQuantity(token: String, productId: Int, quantity: Int) =
        withContext(Dispatchers.IO) {
            val body = JSONObject().put("quantity", quantity)
            request("PUT", "/cart/$productId", token, body, setOf(200))
        }

    suspend fun removeFromCart(token: String, productId: Int) = withContext(Dispatchers.IO) {
        request("DELETE", "/cart/$productId", token, expectedStatuses = setOf(204))
    }

    suspend fun checkout(token: String): Int = withContext(Dispatchers.IO) {
        decodeResponse {
            val response =
                JSONObject(request("POST", "/checkout", token, expectedStatuses = setOf(201)))
            response.getJSONArray("order_ids").length()
        }
    }

    suspend fun orders(token: String): List<MarketplaceOrder> = withContext(Dispatchers.IO) {
        decodeResponse {
            parseOrders(JSONArray(request("GET", "/orders", token)))
        }
    }

    suspend fun myProducts(token: String): List<Product> = withContext(Dispatchers.IO) {
        decodeResponse { parseProducts(JSONArray(request("GET", "/seller/products", token))) }
    }

    suspend fun sellerOrders(token: String): List<MarketplaceOrder> = withContext(Dispatchers.IO) {
        decodeResponse { parseOrders(JSONArray(request("GET", "/seller/orders", token))) }
    }

    suspend fun createProduct(
        token: String,
        name: String,
        description: String,
        price: Long,
    ): Int = withContext(Dispatchers.IO) {
        val body = JSONObject()
            .put("name", name)
            .put("description", description.takeIf(String::isNotBlank))
            .put("price", price)
        decodeResponse {
            JSONObject(request("POST", "/products", token, body, setOf(201))).getInt("id")
        }
    }

    suspend fun setOrderStatus(token: String, orderId: Int, status: String) =
        withContext(Dispatchers.IO) {
            request(
                "PUT",
                "/seller/orders/$orderId",
                token,
                JSONObject().put("status", status),
                setOf(200),
            )
        }

    suspend fun cancelOrder(token: String, orderId: Int) = withContext(Dispatchers.IO) {
        request("POST", "/orders/$orderId/cancel", token, expectedStatuses = setOf(200))
    }

    private fun request(
        method: String,
        path: String,
        token: String? = null,
        body: JSONObject? = null,
        expectedStatuses: Set<Int> = setOf(200),
    ): String {
        var connection: HttpURLConnection? = null
        try {
            val activeConnection =
                URL(baseUrl.trimEnd('/') + path).openConnection() as HttpURLConnection
            connection = activeConnection
            activeConnection.requestMethod = method
            activeConnection.connectTimeout = 10_000
            activeConnection.readTimeout = 15_000
            activeConnection.setRequestProperty("Accept", "application/json")
            token?.let { activeConnection.setRequestProperty("Authorization", "Bearer $it") }
            if (body != null) {
                activeConnection.doOutput = true
                activeConnection.setRequestProperty("Content-Type", "application/json; charset=utf-8")
                activeConnection.outputStream.use {
                    it.write(body.toString().toByteArray(Charsets.UTF_8))
                }
            }

            val status = activeConnection.responseCode
            val stream = when {
                status == HttpURLConnection.HTTP_NO_CONTENT -> null
                status in 200..299 -> activeConnection.inputStream
                else -> activeConnection.errorStream
            }
            val response = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
            if (status !in expectedStatuses) {
                val message = when (status) {
                    400 -> "Please check the information and try again."
                    401 -> "Please log in again."
                    403 -> "You can’t perform that action."
                    404 -> "That item could not be found."
                    409 -> "This action conflicts with the current order or cart."
                    429 -> "Too many requests. Please wait a moment."
                    in 500..599 -> "The service is temporarily unavailable."
                    else -> "Request failed ($status)."
                }
                throw ApiFailure(status, message)
            }
            return response
        } catch (failure: ApiFailure) {
            throw failure
        } catch (failure: Exception) {
            throw ApiFailure(null, "Could not reach the server. Check your connection.")
        } finally {
            connection?.disconnect()
        }
    }

    fun imageUrl(path: String?): String? = path?.let {
        if (it.startsWith("http://") || it.startsWith("https://")) it else baseUrl.trimEnd('/') + it
    }
}

private fun parseProducts(array: JSONArray): List<Product> =
    (0 until array.length()).map { index ->
        val item = array.getJSONObject(index)
        Product(
            id = item.getInt("id"),
            name = item.getString("name"),
            description = item.optString("description").takeIf(String::isNotBlank),
            price = item.getLong("price"),
            images = item.optJSONArray("images").toStringList(),
        )
    }

private fun parseOrders(array: JSONArray): List<MarketplaceOrder> =
    (0 until array.length()).map { index ->
        val order = array.getJSONObject(index)
        val contact = order.getJSONObject("contact")
        val items = order.getJSONArray("items").let { itemArray ->
            (0 until itemArray.length()).map { itemIndex ->
                val item = itemArray.getJSONObject(itemIndex)
                OrderItem(
                    name = item.getString("name"),
                    quantity = item.getInt("quantity"),
                    lineTotal = item.getLong("line_total"),
                )
            }
        }
        MarketplaceOrder(
            id = order.getInt("id"),
            total = order.getLong("total"),
            status = order.getString("status"),
            createdAt = order.getString("created_at"),
            contactName = contact.getString("name"),
            contactPhone = contact.getString("phone"),
            items = items,
        )
    }

private inline fun <T> decodeResponse(block: () -> T): T {
    try {
        return block()
    } catch (failure: ApiFailure) {
        throw failure
    } catch (_: Exception) {
        throw ApiFailure(null, "The server returned an unexpected response.")
    }
}

private fun JSONArray?.toStringList(): List<String> {
    if (this == null) return emptyList()
    return (0 until length()).map { getString(it) }
}
