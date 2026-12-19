use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::{ApiError, Order, fetch_orders, set_order_status_request};
use crate::auth::{Auth, PendingSales};
use crate::util::{money, status_label};

#[component]
pub fn SalesPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let pending_sales = expect_context::<PendingSales>().0;
    let navigate = use_navigate();

    let orders = RwSignal::new(Vec::<Order>::new());
    let loaded = RwSignal::new(false);
    let updating = RwSignal::new(false);
    let confirming = RwSignal::new(None::<(i32, &'static str)>);
    let message = RwSignal::new(None::<String>);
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
            match fetch_orders(&token, "/seller/orders").await {
                Ok(list) => {
                    pending_sales.set(
                        list.iter()
                            .filter(|order| order.status == "pending")
                            .count() as u64,
                    );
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

    let apply_status = move |order_id: i32, status: &'static str| {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        updating.set(true);
        spawn_local(async move {
            match set_order_status_request(&token, order_id, status).await {
                Ok(()) => reload(),
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
            updating.set(false);
        });
    };
    let set_status = move |order_id: i32, status: &'static str| {
        confirming.set(Some((order_id, status)));
    };

    view! {
        <section class="page">
            <header class="page-heading">
                <p class="hero-kicker">"YOUR SELLER STUDIO"</p>
                <h2>"Sales and orders"</h2>
                <p class="muted">"Keep each order moving. Contact the buyer to agree on payment and delivery, then update its status."</p>
            </header>

            {move || message.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
            {move || (!loaded.get()).then(|| view! { <div class="loading-panel" role="status">"Loading your sales…"</div> })}
            {move || (loaded.get() && orders.get().is_empty())
                .then(|| view! {
                    <div class="empty-panel">
                        <span class="auth-icon" aria-hidden="true">"♡"</span>
                        <strong>"Your next sale starts with a good listing"</strong>
                        <p>"When a buyer orders one of your products, you’ll find it here with their contact details."</p>
                        <a class="btn solid" href="/sell">"Create a listing"</a>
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
                                "Buyer: " <strong>{o.contact.name.clone()}</strong>
                                " · " <a href=phone_link>{o.contact.phone.clone()}</a>
                            </p>
                            <p class="muted">
                                "Contact the buyer to arrange payment and delivery, then mark the order completed."
                            </p>
                            {pending.then(|| view! {
                                <div class="actions">
                                    <button class="btn solid" disabled=move || updating.get() on:click=move |_| set_status(id, "completed")>
                                        "Mark completed"
                                    </button>
                                    <button class="btn" disabled=move || updating.get() on:click=move |_| set_status(id, "cancelled")>
                                        "Cancel"
                                    </button>
                                </div>
                            })}
                        </article>
                    }
                }
            />
            {move || confirming.get().map(|(order_id, status)| {
                let heading = if status == "completed" { "Mark this sale complete?" } else { "Cancel this order?" };
                let details = if status == "completed" {
                    "Only mark the order complete after the buyer has received the item."
                } else {
                    "This closes the order as cancelled. Contact the buyer if you need to explain."
                };
                view! {
                    <div class="dialog-backdrop" role="presentation" on:click=move |_| confirming.set(None)>
                        <section
                            class="checkout-dialog"
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="seller-action-title"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <p class="hero-kicker">"ORDER #{order_id}"</p>
                            <h2 id="seller-action-title">{heading}</h2>
                            <p>{details}</p>
                            <button
                                class="btn solid"
                                disabled=move || updating.get()
                                on:click=move |_| {
                                    confirming.set(None);
                                    apply_status(order_id, status);
                                }
                            >
                                {if status == "completed" { "Complete sale" } else { "Cancel order" }}
                            </button>
                            <button class="btn" on:click=move |_| confirming.set(None)>"Keep order open"</button>
                        </section>
                    </div>
                }
            })}
        </section>
    }
}
