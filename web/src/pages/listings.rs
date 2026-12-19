use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::api::{
    ApiError, Product, delete_product_request, fetch_my_products, update_product_request,
};
use crate::auth::Auth;
use crate::config::API;
use crate::util::money;

#[component]
pub fn ListingsPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();

    let products = RwSignal::new(Vec::<Product>::new());
    let loaded = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(None::<String>);
    let success = RwSignal::new(None::<String>);
    let needs_login = RwSignal::new(false);

    // which product is being edited, plus the edit form's fields
    let editing = RwSignal::new(None::<i32>);
    let edit_name = RwSignal::new(String::new());
    let edit_desc = RwSignal::new(String::new());
    let edit_price = RwSignal::new(String::new());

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
            match fetch_my_products(&token).await {
                Ok(list) => {
                    products.set(list);
                    loaded.set(true);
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

    let begin_edit = move |id: i32| {
        if let Some(p) = products.get_untracked().into_iter().find(|p| p.id == id) {
            edit_name.set(p.name);
            edit_desc.set(p.description.unwrap_or_default());
            edit_price.set(p.price.to_string());
            message.set(None);
            editing.set(Some(id));
        }
    };

    let save = move |id: i32| {
        if busy.get_untracked() {
            return;
        }
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let name = edit_name.get_untracked().trim().to_string();
        let raw_desc = edit_desc.get_untracked().trim().to_string();
        let desc = if raw_desc.is_empty() {
            None
        } else {
            Some(raw_desc)
        };
        let Ok(price) = edit_price.get_untracked().trim().parse::<i64>() else {
            message.set(Some("Enter a valid price".to_string()));
            return;
        };
        if name.is_empty() || price < 0 {
            message.set(Some(
                "Name is required and price must be 0 or more".to_string(),
            ));
            return;
        }
        busy.set(true);
        spawn_local(async move {
            match update_product_request(&token, id, name, desc, price).await {
                Ok(()) => {
                    editing.set(None);
                    message.set(None);
                    success.set(Some("Your listing has been updated.".to_string()));
                    reload();
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    message.set(Some(m));
                    success.set(None);
                }
            }
            busy.set(false);
        });
    };

    let delete = move |id: i32| {
        let confirmed = window()
            .confirm_with_message("Delete this product? This can't be undone.")
            .unwrap_or(false);
        if !confirmed {
            return;
        }
        if busy.get_untracked() {
            return;
        }
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        busy.set(true);
        spawn_local(async move {
            match delete_product_request(&token, id).await {
                Ok(()) => {
                    message.set(None);
                    success.set(Some("Your listing has been removed.".to_string()));
                    reload();
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    message.set(Some(m));
                    success.set(None);
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="page">
            <header class="page-heading seller-heading">
                <p class="hero-kicker">"YOUR SELLER STUDIO"</p>
                <h2>"My listings"</h2>
                <p class="muted">"Keep your shop current with clear details and prices buyers can trust."</p>
            </header>

            <div class="seller-toolbar">
                <span class="muted">{move || format!("{} listing{}", products.get().len(), if products.get().len() == 1 { "" } else { "s" })}</span>
                <A href="/sell" attr:class="btn solid">"+ Create a listing"</A>
            </div>
            {move || message.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
            {move || success.get().map(|m| view! { <p class="notice" role="status">{m}</p> })}
            {move || (!loaded.get()).then(|| view! { <div class="loading-panel" role="status">"Loading your listings…"</div> })}
            {move || (loaded.get() && products.get().is_empty()).then(|| view! {
                <div class="empty-panel">
                    <span class="auth-icon" aria-hidden="true">"♡"</span>
                    <strong>"Your shop is ready for its first listing"</strong>
                    <p>"Add a clear title, honest details, and a fair price to help the right buyer find it."</p>
                    <A href="/sell" attr:class="btn solid">"Create your first listing"</A>
                </div>
            })}

            <For
                each=move || products.get()
                key=|p| (p.id, p.name.clone(), p.price, p.description.clone())
                children=move |p| {
                    let id = p.id;
                    let price = p.price;
                    let name = p.name.clone();
                    let desc = p.description.clone().unwrap_or_default();
                    let img = p.images.first().map(|i| format!("{API}{i}"));
                    view! {
                        <article class="order">
                            <div class="listing-row">
                                <div class="cart-thumb">
                                    {img.map(|src| view! { <img src=src alt=name.clone() /> })}
                                </div>
                                {move || if editing.get() == Some(id) {
                                    view! {
                                        <div class="listing-edit">
                                            <input
                                                type="text"
                                                placeholder="Name"
                                                prop:disabled=move || busy.get()
                                                prop:value=move || edit_name.get()
                                                on:input=move |ev| edit_name.set(event_target_value(&ev))
                                            />
                                            <input
                                                type="text"
                                                placeholder="Description"
                                                prop:disabled=move || busy.get()
                                                prop:value=move || edit_desc.get()
                                                on:input=move |ev| edit_desc.set(event_target_value(&ev))
                                            />
                                            <input
                                                type="number"
                                                min="0"
                                                placeholder="Price (MWK)"
                                                prop:disabled=move || busy.get()
                                                prop:value=move || edit_price.get()
                                                on:input=move |ev| edit_price.set(event_target_value(&ev))
                                            />
                                            <div class="actions">
                                                <button class="btn solid" disabled=move || busy.get() on:click=move |_| save(id)>
                                                    {move || if busy.get() { "Saving…" } else { "Save changes" }}
                                                </button>
                                                <button class="btn" disabled=move || busy.get() on:click=move |_| editing.set(None)>"Cancel"</button>
                                            </div>
                                        </div>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <div class="listing-info">
                                            <h3>{name.clone()}</h3>
                                            <p class="muted">{desc.clone()}</p>
                                            <strong>"MWK " {money(price)}</strong>
                                        </div>
                                        <div class="actions">
                                            <button class="btn" disabled=move || busy.get() on:click=move |_| begin_edit(id)>"Edit details"</button>
                                            <button class="btn" disabled=move || busy.get() on:click=move |_| delete(id)>"Remove"</button>
                                        </div>
                                    }
                                    .into_any()
                                }}
                            </div>
                        </article>
                    }
                }
            />
        </section>
    }
}
