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
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
        });
    };
    reload();

    let set_status = move |order_id: i32, status: &'static str| {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            match set_order_status_request(&token, order_id, status).await {
                Ok(()) => reload(),
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
        });
    };

    view! {
        <section class="page">
            <h2>"Orders for my products"</h2>

            {move || message.get().map(|m| view! { <p class="error">{m}</p> })}
            {move || (loaded.get() && orders.get().is_empty())
                .then(|| view! { <p class="empty">"No orders for your products yet."</p> })}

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
                                    <button class="btn solid" on:click=move |_| set_status(id, "completed")>
                                        "Mark completed"
                                    </button>
                                    <button class="btn" on:click=move |_| set_status(id, "cancelled")>
                                        "Cancel"
                                    </button>
                                </div>
                            })}
                        </article>
                    }
                }
            />
        </section>
    }
}
