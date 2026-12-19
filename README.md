# Luxeora Marketplace

Luxeora is a Rust marketplace application with a browser client and a PostgreSQL-backed API.

Buyers can browse listings, maintain a cart, negotiate a price through chat, and create orders. Sellers can publish products, respond to offers, and manage incoming orders.

## Features

- Account signup and login with JWT bearer authentication
- Email verification during signup and email-based password recovery
- Product search and listings
- Product images
- Buyer carts with quantity management
- Buyer-seller chat and unread message markers
- Price offers with pending, accepted, declined, and superseded states
- Negotiated cart and checkout prices
- Buyer and seller order views
- Order status and cancellation workflows

## Architecture

- `src/` - Axum HTTP API, authentication, handlers, models, and SeaORM entities
- `web/` - Leptos client-side web application
- `migration/` - Standalone SeaORM migration CLI
- `uploads/` - Uploaded product images

The API listens on `127.0.0.1:2000` by default. Set `BIND_ADDR=0.0.0.0:2000` or provide `PORT` (and optionally `HOST`) when running behind a container or network proxy; `PORT` defaults the host to `0.0.0.0`. The web client expects the API at `http://127.0.0.1:2000` by default.

All data-changing and buyer/seller-specific API routes require:

```http
Authorization: Bearer <JWT>
```

## Prerequisites

- Rust 1.85 or newer
- PostgreSQL
- Trunk, for the browser client
- `jq` and `curl` for the seed scripts

## Configuration

Set the PostgreSQL connection string in the environment or a root `.env` file:

```dotenv
DATABASE_URL=postgres://<user>:<password>@<host>:5432/<database>
JWT_SECRET=<secret>
SITE_ORIGIN=http://127.0.0.1:8080
SMTP_HOST=smtp-relay.brevo.com
SMTP_PORT=587
SMTP_USE_STARTTLS=true
SMTP_USERNAME=<brevo-smtp-login>
SMTP_PASSWORD=<brevo-smtp-key>
SMTP_FROM="Luxeora <no-reply@example.com>"
```

`JWT_SECRET` is used by the authentication middleware. Use a strong, stable secret in deployed environments.
`SITE_ORIGIN` is the browser origin allowed by CORS. Set it to the exact HTTPS site address in production.
Signup verification and password recovery send one-time links through SMTP. The example uses Brevo's SMTP relay; production startup requires an HTTPS `SITE_ORIGIN`, configured SMTP sender, SMTP login and SMTP key, and STARTTLS. For local Mailpit, use `SMTP_HOST=localhost`, `SMTP_PORT=1025`, `SMTP_USE_STARTTLS=false`, and a local sender such as `Luxeora <no-reply@luxeora.local>`; plaintext SMTP is accepted only in development builds and cannot use authentication. See [Brevo production email setup](docs/brevo-email.md) for account, DNS, and deployment configuration.
Protected requests validate a JWT token version against the user record; password resets revoke existing tokens. Signup attempts are limited by peer IP, email, and a global cap. Behind a reverse proxy, configure source-IP limits at the proxy; the API sees the proxy as its peer and does not trust forwarded client-IP headers. The API sets `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, and `Permissions-Policy`; terminate TLS and configure HSTS at the production proxy.

For a production web build, set the API address at compile time:

```bash
NJIWA_API_URL=https://api.example.com trunk build --release
```

## Hosting

The repository includes Docker Compose deployment files for PostgreSQL, the API, database migrations, and the static web client. See [docs/hosting.md](docs/hosting.md) for production environment setup, HTTPS reverse-proxy requirements, persistent storage, backups, and deployment commands. The web client's API URL is compiled into the web image; set `NJIWA_API_URL` before building it.

## Database Setup

Apply migrations from the migration crate:

```bash
cd migration
cargo run
```

The migration CLI also supports:

```bash
cargo run -- up
cargo run -- up -n 10
cargo run -- down
cargo run -- status
cargo run -- reset
cargo run -- fresh
```

See [migration/README.md](migration/README.md) for the complete migration command reference.

## Run the API

From the repository root:

```bash
cargo run
```

The API is available at `http://127.0.0.1:2000`.

## Run the Web Client

Install Trunk if needed:

```bash
cargo install trunk
```

Then run the client from `web/`:

```bash
cd web
trunk serve --open
```

## Seed Data

After creating an admin/seller account and starting the API, seed sample products with:

```bash
./seed.sh
```

The script prompts for the admin email and password and uploads example images. `seed_users.sh` contains sample user setup, if additional seed users are needed.

## API Overview

The API routes are declared in `src/routes.rs`.

| Method | Route | Purpose |
| --- | --- | --- |
| `POST` | `/signup` | Create a buyer or seller account |
| `POST` | `/signup/verify` | Verify an email and finish account creation |
| `POST` | `/login` | Exchange credentials for a JWT |
| `POST` | `/password/forgot` | Request a password reset email |
| `POST` | `/password/reset` | Set a new password with a reset token |
| `GET` | `/products?q=&limit=&offset=` | Search products |
| `POST` | `/products` | Create a product |
| `GET` | `/products/{id}` | Get product details |
| `PUT` | `/products/{id}` | Update a product |
| `DELETE` | `/products/{id}` | Delete a product |
| `POST` | `/products/{id}/images` | Upload a product image |
| `GET` | `/seller/products` | List the authenticated seller's products |
| `POST` | `/cart` | Add a product to the cart |
| `GET` | `/cart` | Get cart lines and totals |
| `PUT` | `/cart/{product_id}` | Update cart quantity |
| `DELETE` | `/cart/{product_id}` | Remove a cart line |
| `POST` | `/checkout` | Create seller-separated orders |
| `GET` | `/orders` | List buyer orders |
| `POST` | `/orders/{id}/cancel` | Cancel a buyer order |
| `GET` | `/seller/orders` | List seller orders |
| `GET` | `/seller/orders/pending-count` | Count pending orders for the authenticated seller |
| `PUT` | `/seller/orders/{id}` | Update an order status |
| `POST` | `/products/{id}/chat` | Start or reuse a buyer-seller chat |
| `GET` | `/chats` | List conversations |
| `GET` | `/chats/{id}` | Read one conversation |
| `POST` | `/chats/{id}/messages` | Send a message |
| `GET` | `/chats/unread` | Get unread message totals |
| `POST` | `/chats/{id}/offers` | Create or replace an offer |
| `PUT` | `/chats/{id}/offers/{message_id}` | Accept or decline an offer |

See [docs/api.md](docs/api.md) for request and response examples.

## Android app

The native Android client is in [`android/`](android/). It supports product browsing and search, email-verified signup/login, cart checkout, buyer order history and cancellation, seller product listings, and sales management. See [docs/android-app.md](docs/android-app.md) for Android Studio setup and API configuration. Chat, product photo uploads, and account recovery remain available in the web client.

## iOS app

The native SwiftUI client is in [`ios/`](ios/). It supports product browsing and search, email-verified signup/login, cart checkout, buyer order history and cancellation, seller listings, and sales management. See [docs/ios-app.md](docs/ios-app.md) for Xcode setup and API configuration.

## Offer Flow

1. A buyer starts or reuses a chat for a product.
2. Either participant sends a price offer. The API stores it as a `pending` message.
3. A new offer supersedes older pending offers in the same conversation.
4. The other participant accepts or declines the offer.
5. Accepted offers set `conversations.agreed_price`.
6. The cart and checkout use that agreed price only when it is below the current list price.
7. Checkout clears agreed prices after creating orders and removes the buyer's cart.

The intended invariant is that an accepted deal and its use during checkout are atomic. The current implementation has concurrency-sensitive areas around repeated offer decisions and agreed-price clearing; see [docs/known-limitations.md](docs/known-limitations.md).

## Development Notes

- Prices are integer MWK amounts in the API. No decimal or currency conversion is performed.
- Product, cart, chat, and order data is stored in PostgreSQL.
- Uploaded images are served from `/uploads`.
- Chat polling uses message IDs after the requested `after` ID and keeps at most 200 newly returned messages per poll.
- Read markers are maintained separately for buyers and sellers.
