use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Login {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct Signup {
    pub username: String,
    pub firstname: String,
    pub lastname: String,
    pub phone: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct VerifySignup {
    pub token: String,
}

#[derive(Deserialize)]
pub struct PasswordResetRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct PasswordReset {
    pub token: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,
    pub exp: usize,
    #[serde(default)]
    pub ver: i32,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
}

#[derive(Serialize)]
pub struct ProductCreated {
    pub id: i32,
}

#[derive(Serialize)]
pub struct ImageUploaded {
    pub id: i32,
    pub filename: String,
}

#[derive(Deserialize)]
pub struct ProductSearch {
    pub q: Option<String>,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

#[derive(Serialize)]
pub struct ProductView {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
    pub images: Vec<String>,
}

#[derive(Deserialize)]
pub struct AddToCart {
    pub product_id: i32,
    pub quantity: Option<i32>,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct CartView {
    pub items: Vec<CartLine>,
    pub total: i64,
}

#[derive(Deserialize)]
pub struct UpdateCartItem {
    pub quantity: i32,
}

#[derive(Serialize)]
pub struct CheckoutResponse {
    pub order_ids: Vec<i32>,
}

#[derive(Serialize)]
pub struct Contact {
    pub name: String,
    pub phone: String,
}

#[derive(Serialize)]
pub struct OrderLine {
    pub product_id: Option<i32>,
    pub name: String,
    pub unit_price: i64,
    pub quantity: i32,
    pub line_total: i64,
}

#[derive(Serialize)]
pub struct OrderDetail {
    pub id: i32,
    pub total: i64,
    pub status: String,
    pub created_at: String,
    pub contact: Contact,
    pub items: Vec<OrderLine>,
}

#[derive(Deserialize)]
pub struct SetStatus {
    pub status: String,
}

#[derive(Serialize)]
pub struct PendingSalesCount {
    pub count: u64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct PayRequest {
    pub provider: String,
    pub phone: String,
}

#[allow(dead_code)]
#[derive(Serialize)]
pub struct PayResponse {
    pub payment_id: i32,
    pub reference: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct ProductDetail {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
    pub images: Vec<String>,
    pub seller_name: String,
}

#[derive(Serialize)]
pub struct ChatStarted {
    pub conversation_id: i32,
}

#[derive(Deserialize)]
pub struct SendMessage {
    pub body: String,
}

#[derive(Deserialize)]
pub struct MessagesQuery {
    pub after: Option<i32>,
}

#[derive(Serialize)]
pub struct MessageView {
    pub id: i32,
    pub mine: bool,
    pub body: String,
    pub offer_price: Option<i64>,
    pub offer_status: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct ChatView {
    pub id: i32,
    pub product_id: i32,
    pub product_name: String,
    pub product_price: i64,
    pub agreed_price: Option<i64>,
    pub other_name: String,
    pub i_am_seller: bool,
    pub messages: Vec<MessageView>,
    pub offers: Vec<OfferState>,
}

#[derive(Serialize)]
pub struct OfferState {
    pub id: i32,
    pub status: String,
}

#[derive(Deserialize)]
pub struct NewOffer {
    pub price: i64,
}

#[derive(Deserialize)]
pub struct OfferDecision {
    pub status: String,
}

#[derive(Serialize)]
pub struct ChatSummary {
    pub id: i32,
    pub product_id: i32,
    pub product_name: String,
    pub other_name: String,
    pub last_message: Option<String>,
    pub last_at: String,
    pub unread: u64,
}

#[derive(Serialize)]
pub struct UnreadCount {
    pub unread: u64,
}
