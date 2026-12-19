use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

use crate::config::API;

#[derive(Serialize)]
struct LoginBody {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginResp {
    token: String,
}

#[derive(Serialize)]
pub struct SignupBody {
    pub username: String,
    pub firstname: String,
    pub lastname: String,
    pub phone: String,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Deserialize)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
    pub images: Vec<String>,
}

pub async fn login_request(email: String, password: String) -> Result<String, String> {
    let res = Request::post(&format!("{API}/login"))
        .json(&LoginBody { email, password })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Can't reach the server".to_string())?;

    match res.status() {
        200 => res
            .json::<LoginResp>()
            .await
            .map(|r| r.token)
            .map_err(|_| "Unexpected response".to_string()),
        401 => Err("Wrong email or password".to_string()),
        _ => Err("Something went wrong".to_string()),
    }
}

pub async fn signup_request(body: SignupBody) -> Result<(), String> {
    let res = Request::post(&format!("{API}/signup"))
        .json(&body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Can't reach the server".to_string())?;

    match res.status() {
        202 => Ok(()),
        409 => Err("That username or email is already taken".to_string()),
        400 => Err(
            "Check the signup details and use a password with at least 8 characters".to_string(),
        ),
        429 => Err("Too many signup attempts. Please wait before trying again.".to_string()),
        503 => Err("We couldn't send the verification email. Please try again later.".to_string()),
        _ => Err("Something went wrong".to_string()),
    }
}

#[derive(Serialize)]
struct VerifyEmailBody<'a> {
    token: &'a str,
}

pub async fn verify_email_request(token: &str) -> Result<(), String> {
    let res = Request::post(&format!("{API}/signup/verify"))
        .json(&VerifyEmailBody { token })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Can't reach the server".to_string())?;

    match res.status() {
        200 => Ok(()),
        400 | 401 => Err("This verification link is invalid or has expired".to_string()),
        409 => Err("An account already exists for this username or email".to_string()),
        _ => Err("Something went wrong".to_string()),
    }
}

#[derive(Serialize)]
struct PasswordResetRequestBody<'a> {
    email: &'a str,
}

pub async fn request_password_reset(email: &str) -> Result<(), String> {
    let res = Request::post(&format!("{API}/password/forgot"))
        .json(&PasswordResetRequestBody { email })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Can't reach the server".to_string())?;

    match res.status() {
        202 => Ok(()),
        400 => Err("Enter a valid email address".to_string()),
        429 => Err("Too many requests. Please wait before trying again.".to_string()),
        _ => Err("Something went wrong".to_string()),
    }
}

#[derive(Serialize)]
struct PasswordResetBody<'a> {
    token: &'a str,
    password: &'a str,
}

pub async fn reset_password(token: &str, password: &str) -> Result<(), String> {
    let res = Request::post(&format!("{API}/password/reset"))
        .json(&PasswordResetBody { token, password })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Can't reach the server".to_string())?;

    match res.status() {
        200 => Ok(()),
        400 => Err("Use a valid reset link and a password with at least 8 characters".to_string()),
        401 => Err("This password reset link is invalid or has expired".to_string()),
        429 => Err("Too many attempts. Please wait before trying again.".to_string()),
        _ => Err("Something went wrong".to_string()),
    }
}

pub async fn fetch_products(q: String) -> Result<Vec<Product>, String> {
    let url = format!("{API}/products");
    let response = Request::get(&url)
        .query([("q", q.as_str())])
        .send()
        .await
        .map_err(|_| "We couldn’t reach the marketplace. Check your connection and try again.".to_string())?;
    if !response.ok() {
        return Err("Listings are temporarily unavailable. Please try again.".to_string());
    }
    response
        .json::<Vec<Product>>()
        .await
        .map_err(|_| "The marketplace returned an unexpected response.".to_string())
}

#[derive(Serialize)]
struct AddToCartBody {
    product_id: i32,
    quantity: i32,
}

pub enum ApiError {
    Unauthorized,
    Failed(String),
}

pub async fn add_to_cart_request(token: &str, product_id: i32) -> Result<(), ApiError> {
    let res = Request::post(&format!("{API}/cart"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(&AddToCartBody {
            product_id,
            quantity: 1,
        })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| ApiError::Failed("Can't reach the server".to_string()))?;

    match res.status() {
        200 => Ok(()),
        401 => Err(ApiError::Unauthorized),
        403 => Err(ApiError::Failed("That's your own product".to_string())),
        404 => Err(ApiError::Failed("Product no longer exists".to_string())),
        _ => Err(ApiError::Failed("Something went wrong".to_string())),
    }
}

#[derive(Clone, Deserialize)]
pub struct CartLine {
    pub product_id: i32,
    pub name: String,
    pub list_price: i64,
    pub price: i64,
    pub negotiated: bool,
    pub quantity: i32,
    pub line_total: i64,
    pub image: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
pub struct CartView {
    pub items: Vec<CartLine>,
    pub total: i64,
}

#[derive(Serialize)]
struct QuantityBody {
    quantity: i32,
}

#[derive(Deserialize)]
struct CheckoutResp {
    order_ids: Vec<i32>,
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

fn failed(status: u16) -> ApiError {
    match status {
        401 => ApiError::Unauthorized,
        404 => ApiError::Failed("Item not found".to_string()),
        s => ApiError::Failed(format!("Something went wrong ({s})")),
    }
}

fn unreachable() -> ApiError {
    ApiError::Failed("Can't reach the server".to_string())
}

pub async fn fetch_cart(token: &str) -> Result<CartView, ApiError> {
    let res = Request::get(&format!("{API}/cart"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<CartView>()
        .await
        .map_err(|_| ApiError::Failed("unexpected response".to_string()))
}

pub async fn set_quantity(token: &str, product_id: i32, quantity: i32) -> Result<(), ApiError> {
    let res = Request::put(&format!("{API}/cart/{product_id}"))
        .header("Authorization", &bearer(token))
        .json(&QuantityBody { quantity })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.ok() {
        Ok(())
    } else {
        Err(failed(res.status()))
    }
}

pub async fn remove_item(token: &str, product_id: i32) -> Result<(), ApiError> {
    let res = Request::delete(&format!("{API}/cart/{product_id}"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.ok() {
        Ok(())
    } else {
        Err(failed(res.status()))
    }
}

pub async fn checkout_request(token: &str) -> Result<usize, ApiError> {
    let res = Request::post(&format!("{API}/checkout"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        201 => res
            .json::<CheckoutResp>()
            .await
            .map(|r| r.order_ids.len())
            .map_err(|_| ApiError::Failed("Unexpected response".to_string())),
        400 => Err(ApiError::Failed("Your cart is empty".to_string())),
        409 => Err(ApiError::Failed(
            "Your cart has a product you listed yourself. Remove it to continue.".to_string(),
        )),
        s => Err(failed(s)),
    }
}

#[derive(Clone, Deserialize)]
pub struct Contact {
    pub name: String,
    pub phone: String,
}

#[derive(Clone, Deserialize)]
pub struct OrderLine {
    pub name: String,
    pub quantity: i32,
    pub line_total: i64,
}

#[derive(Clone, Deserialize)]
pub struct Order {
    pub id: i32,
    pub total: i64,
    pub status: String,
    pub created_at: String,
    pub contact: Contact,
    pub items: Vec<OrderLine>,
}

pub async fn fetch_orders(token: &str, path: &str) -> Result<Vec<Order>, ApiError> {
    let res = Request::get(&format!("{API}{path}"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<Vec<Order>>()
        .await
        .map_err(|_| ApiError::Failed("Unexpected response".to_string()))
}

#[derive(Deserialize)]
struct PendingSalesCountResp {
    count: u64,
}

pub async fn fetch_pending_sales_count(token: &str) -> Result<u64, ApiError> {
    let res = Request::get(&format!("{API}/seller/orders/pending-count"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<PendingSalesCountResp>()
        .await
        .map(|response| response.count)
        .map_err(|_| ApiError::Failed("Unexpected response".to_string()))
}

pub async fn cancel_order_request(token: &str, order_id: i32) -> Result<(), ApiError> {
    let res = Request::post(&format!("{API}/orders/{order_id}/cancel"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => Ok(()),
        409 => Err(ApiError::Failed("This order is already closed".to_string())),
        s => Err(failed(s)),
    }
}
#[derive(Serialize)]
struct StatusBody<'a> {
    status: &'a str,
}

pub async fn set_order_status_request(
    token: &str,
    order_id: i32,
    status: &str,
) -> Result<(), ApiError> {
    let res = Request::put(&format!("{API}/seller/orders/{order_id}"))
        .header("Authorization", &bearer(token))
        .json(&StatusBody { status })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => Ok(()),
        409 => Err(ApiError::Failed("This order is already closed".to_string())),
        s => Err(failed(s)),
    }
}
#[derive(Serialize)]
struct CreateProductBody {
    name: String,
    description: Option<String>,
    price: i64,
}

#[derive(Deserialize)]
struct ProductCreatedResp {
    id: i32,
}

pub async fn create_product_request(
    token: &str,
    name: String,
    description: Option<String>,
    price: i64,
) -> Result<i32, ApiError> {
    let res = Request::post(&format!("{API}/products"))
        .header("Authorization", &bearer(token))
        .json(&CreateProductBody {
            name,
            description,
            price,
        })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        201 => res
            .json::<ProductCreatedResp>()
            .await
            .map(|r| r.id)
            .map_err(|_| ApiError::Failed("Unexpected response".to_string())),
        400 => Err(ApiError::Failed("Check product name and price".to_string())),
        s => Err(failed(s)),
    }
}

pub async fn upload_product_image_request(
    token: &str,
    product_id: i32,
    filename: &str,
    mime_type: &str,
    bytes: Vec<u8>,
) -> Result<(), ApiError> {
    let form = web_sys::FormData::new()
        .map_err(|_| ApiError::Failed("Failed to build form data".to_string()))?;
    let uint8 = js_sys::Uint8Array::from(bytes.as_slice());
    let parts = js_sys::Array::new();
    parts.push(&uint8.buffer());

    let opts = web_sys::FilePropertyBag::new();
    opts.set_type(mime_type);

    let file = web_sys::File::new_with_buffer_source_sequence_and_options(&parts, filename, &opts)
        .map_err(|_| ApiError::Failed("Failed to create file part".to_string()))?;

    form.append_with_blob_and_filename("image", &file, filename)
        .map_err(|_| ApiError::Failed("Failed to attach image".to_string()))?;

    let res = Request::post(&format!("{API}/products/{product_id}/images"))
        .header("Authorization", &bearer(token))
        .body(form)
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        201 => Ok(()),
        403 => Err(ApiError::Failed("Not your product".to_string())),
        404 => Err(ApiError::Failed("Product not found".to_string())),
        413 => Err(ApiError::Failed("Image exceeds the 5 MB limit".to_string())),
        415 => Err(ApiError::Failed(
            "Only JPEG, PNG, or WebP images are supported".to_string(),
        )),
        s => Err(failed(s)),
    }
}

pub async fn fetch_my_products(token: &str) -> Result<Vec<Product>, ApiError> {
    let res = Request::get(&format!("{API}/seller/products"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<Vec<Product>>()
        .await
        .map_err(|_| ApiError::Failed("Unexpected response".to_string()))
}

pub async fn update_product_request(
    token: &str,
    id: i32,
    name: String,
    description: Option<String>,
    price: i64,
) -> Result<(), ApiError> {
    let res = Request::put(&format!("{API}/products/{id}"))
        .header("Authorization", &bearer(token))
        .json(&CreateProductBody {
            name,
            description,
            price,
        })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => Ok(()),
        400 => Err(ApiError::Failed("Check product name and price".to_string())),
        404 => Err(ApiError::Failed("Product not found".to_string())),
        s => Err(failed(s)),
    }
}

pub async fn delete_product_request(token: &str, id: i32) -> Result<(), ApiError> {
    let res = Request::delete(&format!("{API}/products/{id}"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.ok() {
        Ok(())
    } else {
        Err(failed(res.status()))
    }
}

#[derive(Clone, Deserialize)]
pub struct ProductDetail {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
    pub images: Vec<String>,
    pub seller_name: String,
}

pub async fn fetch_product(id: i32) -> Result<ProductDetail, ApiError> {
    let res = Request::get(&format!("{API}/products/{id}"))
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => res
            .json::<ProductDetail>()
            .await
            .map_err(|_| ApiError::Failed("Unexpected response".to_string())),
        404 => Err(ApiError::Failed("Product not found".to_string())),
        s => Err(failed(s)),
    }
}
#[derive(Clone, Deserialize)]
pub struct Message {
    pub id: i32,
    pub mine: bool,
    pub body: String,
    pub offer_price: Option<i64>,
    pub offer_status: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Deserialize)]
pub struct OfferState {
    pub id: i32,
    pub status: String,
}

#[derive(Clone, Deserialize)]
pub struct ChatView {
    pub product_id: i32,
    pub product_name: String,
    pub product_price: i64,
    pub agreed_price: Option<i64>,
    pub other_name: String,
    pub i_am_seller: bool,
    pub messages: Vec<Message>,
    pub offers: Vec<OfferState>,
}

#[derive(Serialize)]
struct OfferBody {
    price: i64,
}

#[derive(Serialize)]
struct DecisionBody<'a> {
    status: &'a str,
}

#[derive(Deserialize)]
struct ChatStartedResp {
    conversation_id: i32,
}

#[derive(Serialize)]
struct MessageBody<'a> {
    body: &'a str,
}

pub async fn start_chat_request(token: &str, product_id: i32) -> Result<i32, ApiError> {
    let res = Request::post(&format!("{API}/products/{product_id}/chat"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => res
            .json::<ChatStartedResp>()
            .await
            .map(|r| r.conversation_id)
            .map_err(|_| ApiError::Failed("Unexpected response".to_string())),
        403 => Err(ApiError::Failed("That's your own product".to_string())),
        404 => Err(ApiError::Failed("Product not found".to_string())),
        s => Err(failed(s)),
    }
}

pub async fn fetch_chat(token: &str, id: i32, after: i32) -> Result<ChatView, ApiError> {
    let res = Request::get(&format!("{API}/chats/{id}?after={after}"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => res
            .json::<ChatView>()
            .await
            .map_err(|_| ApiError::Failed("Unexpected response".to_string())),
        404 => Err(ApiError::Failed("Chat not found".to_string())),
        s => Err(failed(s)),
    }
}

pub async fn send_message_request(token: &str, id: i32, body: &str) -> Result<(), ApiError> {
    let res = Request::post(&format!("{API}/chats/{id}/messages"))
        .header("Authorization", &bearer(token))
        .json(&MessageBody { body })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        201 => Ok(()),
        400 => Err(ApiError::Failed(
            "Message can't be empty or over 1000 characters".to_string(),
        )),
        404 => Err(ApiError::Failed("Chat not found".to_string())),
        s => Err(failed(s)),
    }
}
#[derive(Clone, Deserialize)]
pub struct ChatSummary {
    pub id: i32,
    pub product_name: String,
    pub other_name: String,
    pub last_message: Option<String>,
    pub last_at: String,
    pub unread: u64,
}

#[derive(Deserialize)]
struct UnreadResp {
    unread: u64,
}

pub async fn fetch_chats(token: &str) -> Result<Vec<ChatSummary>, ApiError> {
    let res = Request::get(&format!("{API}/chats"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<Vec<ChatSummary>>()
        .await
        .map_err(|_| ApiError::Failed("Unexpected response".to_string()))
}

pub async fn fetch_unread(token: &str) -> Result<u64, ApiError> {
    let res = Request::get(&format!("{API}/chats/unread"))
        .header("Authorization", &bearer(token))
        .send()
        .await
        .map_err(|_| unreachable())?;

    if res.status() != 200 {
        return Err(failed(res.status()));
    }
    res.json::<UnreadResp>()
        .await
        .map(|r| r.unread)
        .map_err(|_| ApiError::Failed("Unexpected response".to_string()))
}

pub async fn make_offer_request(token: &str, chat_id: i32, price: i64) -> Result<(), ApiError> {
    let res = Request::post(&format!("{API}/chats/{chat_id}/offers"))
        .header("Authorization", &bearer(token))
        .json(&OfferBody { price })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        201 => Ok(()),
        400 => Err(ApiError::Failed("Enter a price above 0".to_string())),
        404 => Err(ApiError::Failed("Chat not found".to_string())),
        s => Err(failed(s)),
    }
}

pub async fn decide_offer_request(
    token: &str,
    chat_id: i32,
    message_id: i32,
    status: &str,
) -> Result<(), ApiError> {
    let res = Request::put(&format!("{API}/chats/{chat_id}/offers/{message_id}"))
        .header("Authorization", &bearer(token))
        .json(&DecisionBody { status })
        .map_err(|e| ApiError::Failed(e.to_string()))?
        .send()
        .await
        .map_err(|_| unreachable())?;

    match res.status() {
        200 => Ok(()),
        403 => Err(ApiError::Failed(
            "You can't answer your own offer".to_string(),
        )),
        404 => Err(ApiError::Failed("Offer not found".to_string())),
        409 => Err(ApiError::Failed(
            "That offer was already answered or replaced".to_string(),
        )),
        s => Err(failed(s)),
    }
}
