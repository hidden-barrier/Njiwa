use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::api::{ApiError, CartView, checkout_request, fetch_cart, remove_item, set_quantity};
use crate::auth::Auth;
use crate::config::API;
use crate::util::money;

#[component]
pub fn CartPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();

    let cart = RwSignal::new(CartView::default());
    let loaded = RwSignal::new(false);
    let message = RwSignal::new(None::<String>);
    let placed = RwSignal::new(None::<usize>);
    let needs_login = RwSignal::new(false);
    let confirm_checkout = RwSignal::new(false);
    let submitting = RwSignal::new(false);
    let updating = RwSignal::new(false);

    // one place does the redirect, so every handler can just set the flag
    Effect::new(move |_| {
        if needs_login.get() {
            auth.clear();
            navigate("/login", Default::default());
        }
    });

    let reloaded = move || {
        let Some(token) = auth.token() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            match fetch_cart(&token).await {
                Ok(c) => {
                    cart.set(c);
                    loaded.set(true);
                    message.set(None);
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    message.set(Some(m));
                    loaded.set(true);
                }
            }
        });
    };
    reloaded();

    // qty < 1 removes the item
    let change = move |product_id: i32, qty: i32| {
        if updating.get_untracked() {
            return;
        }
        let Some(token) = auth.token() else {
            needs_login.set(true);
            return;
        };
        updating.set(true);
        spawn_local(async move {
            let result = if qty < 1 {
                remove_item(&token, product_id).await
            } else {
                set_quantity(&token, product_id, qty).await
            };
            match result {
                Ok(()) => match fetch_cart(&token).await {
                    Ok(updated) => {
                        cart.set(updated);
                        loaded.set(true);
                        message.set(None);
                    }
                    Err(ApiError::Unauthorized) => needs_login.set(true),
                    Err(ApiError::Failed(m)) => message.set(Some(m)),
                },
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
            updating.set(false);
        });
    };

    let place_order = move |_| {
        confirm_checkout.set(true);
    };

    let confirm_order = move |_| {
        if submitting.get_untracked() {
            return;
        }
        confirm_checkout.set(false);
        let Some(token) = auth.token() else {
            needs_login.set(true);
            return;
        };
        submitting.set(true);
        spawn_local(async move {
            match checkout_request(&token).await {
                Ok(count) => {
                    cart.set(CartView::default());
                    message.set(None);
                    placed.set(Some(count));
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
            submitting.set(false);
        });
    };

    view! {
        <section class="page">
            <header class="page-heading">
                <p class="hero-kicker">"YOUR PICKS"</p>
                <h2>"Your cart"</h2>
                <p class="muted">"Take one last look. Each seller receives their own order."</p>
            </header>

            {move || message.get().map(|m| view! {<p class="error">{m}</p>})}
            {move || placed.get().map(|n| view! {
                <section class="checkout-success" role="status">
                    <span class="auth-icon" aria-hidden="true">"✓"</span>
                    <div>
                        <strong>"Your order is on its way"</strong>
                        <p>"We sent " {n} " " {if n == 1 { "order" } else { "orders" }} " to the seller" {if n == 1 { "" } else { "s" }} ". They’ll contact you to arrange payment and delivery. You haven’t been charged in the app."</p>
                        <A href="/orders">"View your orders →"</A>
                    </div>
                </section>
            })}
            {move || (loaded.get() && cart.get().items.is_empty() && placed.get().is_none())
            .then(|| view! {
                <div class="empty-panel">
                    <span class="auth-icon" aria-hidden="true">"♡"</span>
                    <strong>"Your cart is waiting for a good find"</strong>
                    <p>"Explore independent listings and save your favorites here."</p>
                    <A href="/" attr:class="btn solid">"Explore the marketplace"</A>
                </div>
            })}

            <For
            each=move || cart.get().items
            key=|l| l.product_id
            children=move |l| {
                let id = l.product_id;
                let qty = l.quantity;
                let negotiated = l.negotiated;
                let list_price = l.list_price;
                let img = l.image.clone().map(|i| format!("{API}{i}"));
                view! {
                    <div class="cart-row">
                    <div class="cart-thumb">
                    {img.map(|src| view! {<img src=src alt=l.name.clone() />})}
                    </div>
                    <div class="cart-info">
        <h3>{l.name.clone()}</h3>
        <span class="muted">
            {negotiated.then(|| view! { <s class="was">"MWK " {money(list_price)}</s> })}
            "MWK " {money(l.price)}
        </span>
        {negotiated.then(|| view! { <span class="badge accepted">"Negotiated price"</span> })}
    </div>
                    <div class="qty">
                    <button
                    class="btn"
                    prop:disabled=move || updating.get() || submitting.get() || qty <= 1
                    on:click=move |_| change(id, qty - 1)
                    >"-"</button>
                    <span>{qty}</span>
                    <button class="btn" prop:disabled=move || updating.get() || submitting.get() on:click=move |_| change(id, qty +1)>"+"</button>
                    </div>
                    <span class="price">"MWK " {money(l.line_total)}</span>
                    <button class="btn" prop:disabled=move || updating.get() || submitting.get() on:click=move |_| change(id, 0)>"Remove"</button>
                    </div>
                }
            }
            />
            <Show when=move || !cart.get().items.is_empty()>
            <aside class="checkout-panel">
                <div class="checkout-panel-head">
                    <div>
                        <p class="hero-kicker">"READY WHEN YOU ARE"</p>
                        <h3>"Order summary"</h3>
                    </div>
                    <span class="badge">{move || format!("{} item{}", cart.get().items.iter().map(|line| line.quantity).sum::<i32>(), if cart.get().items.iter().map(|line| line.quantity).sum::<i32>() == 1 { "" } else { "s" })}</span>
                </div>
                <div class="checkout-line">
                    <span>"Items"</span>
                    <strong>"MWK " {move || money(cart.get().total)}</strong>
                </div>
                <div class="checkout-total">
                    <span>"Total due to sellers"</span>
                    <strong>"MWK " {move || money(cart.get().total)}</strong>
                </div>
                <p class="muted">"No payment is taken here. Sellers will contact you directly to arrange payment and delivery."</p>
                <button class="btn solid" disabled=move || submitting.get() || updating.get() on:click=place_order>
                    "Review and place order"
                </button>
                <A href="/" attr:class="checkout-back">"Continue browsing"</A>
            </aside>
            </Show>
            {move || confirm_checkout.get().then(|| view! {
                <div class="dialog-backdrop" role="presentation" on:click=move |_| confirm_checkout.set(false)>
                    <section
                        class="checkout-dialog"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="checkout-title"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <p class="hero-kicker">"ALMOST YOURS"</p>
                        <h2 id="checkout-title">"Place your order?"</h2>
                        <p>"We’ll send each item to its seller as a separate order."</p>
                        <div class="checkout-dialog-total">
                            <span>"Total"</span>
                            <strong>"MWK " {move || money(cart.get().total)}</strong>
                        </div>
                        <p class="muted">"You won’t be charged in the app. Sellers will contact you to arrange payment and delivery."</p>
                        <button class="btn solid" disabled=move || submitting.get() on:click=confirm_order>
                            {move || if submitting.get() { "Sending your order…" } else { "Confirm order" }}
                        </button>
                        <button class="btn" disabled=move || submitting.get() on:click=move |_| confirm_checkout.set(false)>
                            "Keep shopping"
                        </button>
                    </section>
                </div>
            })}
        </section>
    }
}
