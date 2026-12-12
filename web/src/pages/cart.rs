use leptos::prelude::*;
use leptos::task::spawn_local;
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
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
        });
    };
    reloaded();

    // qty < 1 removes the item
    let change = move |product_id: i32, qty: i32| {
        let Some(token) = auth.token() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            let result = if qty < 1 {
                remove_item(&token, product_id).await
            } else {
                set_quantity(&token, product_id, qty).await
            };
            match result {
                Ok(()) => reloaded(),
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
        });
    };

    let place_order = move |_| {
        let Some(token) = auth.token() else {
            needs_login.set(true);
            return;
        };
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
        });
    };

    view! {
            <section class="page">
            <h2>"Your cart"</h2>

            {move || message.get().map(|m| view! {<p class="error">{m}</p>})}
            {move || placed.get().map(|n| view! {
                <p class="notice">"Sent " {n} " orders(s). The seller will contact you to arrange payment and delivery."</p>
            })}
            {move || (loaded.get() && cart.get().items.is_empty() && placed.get().is_none())
            .then(|| view! {<p class="empty">"Your cart is empty."</p>})}

            <For
            each=move || cart.get().items
            key=|l| (l.product_id, l.quantity)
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
                    prop:disabled=move || qty <= 1
                    on:click=move |_| change(id, qty - 1)
                    >"-"</button>
                    <span>{qty}</span>
                    <button class="btn" on:click=move |_| change(id, qty +1)>"+"</button>
                    </div>
                    <span class="price">"MWK " {money(l.line_total)}</span>
                    <button class="btn" on:click=move |_| change(id, 0)>"Remove"</button>
                    </div>
                }
            }
            />
            <Show when=move || !cart.get().items.is_empty()>
            <div class="cart-total">
            <span>"Total"</span>
            <strong>"MWK " {move || money(cart.get().total)}</strong>
            </div>
            <button class="btn solid" on:click=place_order>"Place order"</button>
            </Show>
            </section>
        }
}
