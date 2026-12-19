# API Reference

Luxeora uses JSON request bodies and JSON responses. `GET /healthz` is an unauthenticated liveness endpoint and returns `204 No Content` while the API is serving requests; it does not check database readiness.

Authenticate protected routes with:

```http
Authorization: Bearer <JWT>
```

## Authentication

### Sign up

```http
POST /signup
Content-Type: application/json
```

```json
{
  "username": "buyer1",
  "firstname": "Jane",
  "lastname": "Doe",
  "phone": "+265...",
  "email": "buyer@example.com",
  "password": "at-least-8-characters"
}
```

Successful signup returns `202 Accepted` after sending a verification email. The account is not created until the email link is used. Duplicate email or username returns `409`. Passwords must contain at least 8 characters; malformed fields return `400`, and email delivery failures return `503`.

### Verify an email address

The signup email links to the web app's `/verify-email` page, which submits the token to:

```http
POST /signup/verify
Content-Type: application/json
```

```json
{
  "token": "<single-use-verification-token>"
}
```

The token expires after 24 hours. Successful verification creates the account and returns `200`; an invalid or expired token returns `401`.

### Log in

```http
POST /login
Content-Type: application/json
```

```json
{
  "email": "buyer@example.com",
  "password": "secret"
}
```

```json
{
  "token": "<JWT>"
}
```

Incorrect credentials return `401`.

### Request a password reset

```http
POST /password/forgot
Content-Type: application/json
```

```json
{
  "email": "buyer@example.com"
}
```

The endpoint returns `202 Accepted` with the same response whether or not an account exists for the email. If an account matches, a reset link is sent. Links expire after 30 minutes, and each new request invalidates earlier links. Requests are rate limited.

### Set a new password

The email links to the web app's `/reset-password` page, which submits:

```http
POST /password/reset
Content-Type: application/json
```

```json
{
  "token": "<single-use-reset-token>",
  "password": "new-password-at-least-8-characters"
}
```

Successful reset returns `200`. The token is single-use; it expires after 30 minutes. Passwords must contain at least 8 characters. Invalid or expired tokens return `401`.

## Products

### Create a product

```http
POST /products
Authorization: Bearer <JWT>
Content-Type: application/json
```

```json
{
  "name": "Rice 5kg",
  "description": "Long grain white rice",
  "price": 18000
}
```

The response is:

```json
{
  "id": 12
}
```

### Search products

```http
GET /products?q=rice&limit=20&offset=0
```

The `q`, `limit`, and `offset` parameters are optional.

## Cart

### Add to cart

```http
POST /cart
Authorization: Bearer <JWT>
Content-Type: application/json
```

```json
{
  "product_id": 12,
  "quantity": 2
}
```

Quantity defaults to `1`. Buyers cannot add their own products.

### Read cart

```http
GET /cart
Authorization: Bearer <JWT>
```

```json
{
  "items": [
    {
      "product_id": 12,
      "name": "Rice 5kg",
      "list_price": 18000,
      "price": 17000,
      "negotiated": true,
      "quantity": 2,
      "line_total": 34000,
      "image": "/uploads/rice.jpg"
    }
  ],
  "total": 34000
}
```

### Checkout

```http
POST /checkout
Authorization: Bearer <JWT>
```

Checkout creates one order per seller and returns its order IDs:

```json
{
  "order_ids": [31, 32]
}
```

The cart must not be empty and cannot contain the buyer's own products.

## Seller Orders

### Count pending sales

```http
GET /seller/orders/pending-count
Authorization: Bearer <JWT>
```

Returns the number of the authenticated seller's orders that are still pending:

```json
{
  "count": 3
}
```

The web app polls this count periodically and shows it beside **Sales**. The count decreases when an order is marked completed or cancelled.

## Chat and Offers

### Start or reuse a chat

```http
POST /products/{product_id}/chat
Authorization: Bearer <JWT>
```

```json
{
  "conversation_id": 7
}
```

A user cannot start a chat for their own product.

### Read a chat

```http
GET /chats/{chat_id}?after={message_id}
Authorization: Bearer <JWT>
```

`after` is an optional message ID. The response includes product details, the other participant, the agreed price, messages, and offer states.

### Send a message

```http
POST /chats/{chat_id}/messages
Authorization: Bearer <JWT>
Content-Type: application/json
```

```json
{
  "body": "Can I collect it tomorrow?"
}
```

Message text is trimmed, must not be empty, and is limited to 1000 characters.

### Make an offer

```http
POST /chats/{chat_id}/offers
Authorization: Bearer <JWT>
Content-Type: application/json
```

```json
{
  "price": 17000
}
```

The offer must be between `1` and `1,000,000,000` MWK. Creating a new offer supersedes existing pending offers in the conversation.

### Accept or decline an offer

```http
PUT /chats/{chat_id}/offers/{message_id}
Authorization: Bearer <JWT>
Content-Type: application/json
```

```json
{
  "status": "accepted"
}
```

Allowed statuses are `accepted` and `declined`. An offer sender cannot decide their own offer. Already decided or superseded offers return `409 Conflict`.

## Common Status Codes

| Status | Meaning |
| --- | --- |
| `400 Bad Request` | Invalid or malformed request |
| `401 Unauthorized` | Missing or invalid JWT |
| `403 Forbidden` | The authenticated user may not perform the action |
| `404 Not Found` | Product, chat, order, or cart item does not exist |
| `409 Conflict` | State conflict, such as an already-decided offer |
| `429 Too Many Requests` | A password recovery or chat rate limit was reached |
| `500 Internal Server Error` | Database or server failure |
