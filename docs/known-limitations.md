# Known Limitations

The following items describe remaining behavioral and operational constraints. Concurrency fixes for the reviewed offer and checkout paths are intended to keep agreed deals from being applied twice or decided simultaneously.

## Offer decisions are vulnerable to concurrent updates

**Area:** `src/handlers/chat.rs`

The accepted/declined status is checked while loading the offer and conversation, before the transaction begins. The final updates are not conditional on the offer still being `pending`.

Two simultaneous decisions can therefore both pass validation and update the same offer. Acceptance can update `conversations.agreed_price` while another request changes the offer status.

**Current mitigation**

- The decision handler conditionally updates a pending offer and checks `rows_affected`.
- A conflicting decision returns `409 Conflict`.
- The agreed price is updated only after the offer transition succeeds.

## Checkout can clear or reuse deals concurrently

**Area:** `src/handlers/orders.rs`

Checkout loads negotiated prices and later clears every non-null agreed price for the buyer and product IDs in the cart. It does not lock or compare the exact price used to create the order.

Concurrent checkouts or an acceptance racing with checkout can clear a newly accepted deal or allow the same deal to be used by more than one checkout.

**Current mitigation**

- Checkout locks cart rows and matching conversation deals in the transaction.
- It consumes only a deal whose agreed price equals the price used for the checkout line.
- The transaction is committed only after orders and cart changes are complete.

## Agreed prices above list price are handled inconsistently

**Area:** `src/handlers/cart.rs`, `src/handlers/chat.rs`

The decision handler stores every accepted offer in `conversations.agreed_price`, even if it exceeds the current product price. Chat displays that agreed price, but `deal_price` ignores offers at or above the list price and charges the list price.

**Current mitigation**

- Offer creation rejects prices at or above the current product list price.
- Offer acceptance rechecks the current product price and rejects stale or invalid agreements.
