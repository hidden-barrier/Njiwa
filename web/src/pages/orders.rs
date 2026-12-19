use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::{ApiError, Order, cancel_order_request, fetch_orders};
use crate::auth::Auth;
use crate::util::{money, status_label};

#[component]
pub fn OrdersPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();

    let orders = RwSignal::new(Vec::<Order>::new());
    let loaded = RwSignal::new(false);
    let cancelling = RwSignal::new(false);
    let message = RwSignal::new(None::<String>);
    let success = RwSignal::new(None::<String>);
    let needs_login = RwSignal::new(false);

    Effect::new(move |_| {
        if needs_login.get() {
            auth.clear();
            navigate("/login", Default::default());
        }
    });

    let reload = move || {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            match fetch_orders(&token, "/orders").await {
                Ok(list) => {
                    orders.set(list);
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
    reload();

    let cancel = move |order_id: i32| {
        if cancelling.get_untracked() {
            return;
        }
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let confirmed = web_sys::window()
            .and_then(|window| {
                window
                    .confirm_with_message("Cancel this pending order?")
                    .ok()
            })
            .unwrap_or(false);
        if !confirmed {
            return;
        }
        cancelling.set(true);
        spawn_local(async move {
            match cancel_order_request(&token, order_id).await {
                Ok(()) => {
                    success.set(Some(format!("Order #{order_id} was cancelled.")));
                    reload();
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    message.set(Some(m));
                    success.set(None);
                }
            }
            cancelling.set(false);
        });
    };

    view! {
        <section class="page">
            <header class="page-heading">
                <p class="hero-kicker">"YOUR SHOPPING JOURNEY"</p>
                <h2>"My orders"</h2>
                <p class="muted">"Follow each order and contact the seller directly to arrange payment and delivery."</p>
            </header>

            {move || message.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
            {move || success.get().map(|m| view! { <p class="notice" role="status">{m}</p> })}
            {move || (!loaded.get()).then(|| view! { <div class="loading-panel" role="status">"Loading your orders…"</div> })}
            {move || (loaded.get() && orders.get().is_empty())
                .then(|| view! {
                    <div class="empty-panel">
                        <span class="auth-icon" aria-hidden="true">"♡"</span>
                        <strong>"Your orders will feel right at home here"</strong>
                        <p>"When you find something you love, your order and seller contact details will appear here."</p>
                        <a class="btn solid" href="/">"Explore the marketplace"</a>
                    </div>
                })}

            <For
                each=move || orders.get()
                key=|o| (o.id, o.status.clone())
                children=move |o| {
                    let id = o.id;
                    let pending = o.status == "pending";
                    let date: String = o.created_at.chars().take(10).collect();
                    let phone_link = format!("tel:{}", o.contact.phone);
                    view! {
                        <article class="order">
                            <div class="order-head">
                                <strong>"Order #" {id}</strong>
                                <span class=format!("badge {}", o.status)>
                                    {status_label(&o.status)}
                                </span>
                            </div>
                            <p class="muted">{date}</p>
                            <ul class="order-items">
                                {o.items.iter().map(|i| view! {
                                    <li>
                                        <span>{i.quantity} " × " {i.name.clone()}</span>
                                        <span>"MWK " {money(i.line_total)}</span>
                                    </li>
                                }).collect_view()}
                            </ul>
                            <div class="cart-total">
                                <span>"Total"</span>
                                <strong>"MWK " {money(o.total)}</strong>
                            </div>
                            <p class="contact">
                                "Seller: " <strong>{o.contact.name.clone()}</strong>
                                " · " <a href=phone_link>{o.contact.phone.clone()}</a>
                            </p>
                            <p class="muted">"Arrange payment and delivery directly with the seller."</p>
                            {pending.then(|| view! {
                                <button class="btn" disabled=move || cancelling.get() on:click=move |_| cancel(id)>
                                    {move || if cancelling.get() { "Cancelling…" } else { "Cancel order" }}
                                </button>
                            })}
                        </article>
                    }
                }
            />
        </section>
    }
}
