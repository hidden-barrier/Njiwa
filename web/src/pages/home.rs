use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::{add_to_cart_request, fetch_products, ApiError, Product};
use crate::auth::Auth;
use crate::config::API;
use crate::util::money;

#[component]
pub fn Home() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (products, set_products) = signal(Vec::<Product>::new());

    let load = move || {
        let q = query.get_untracked();
        spawn_local(async move {
            set_products.set(fetch_products(q).await);
        });
    };
    load();

    view! {
        <section class="hero">
        <h1>"Shop"</h1>
        </section>

        <div class="searchbar">
        <h2>"Find what you need"</h2>
        <form class="search" on:submit=move |ev| {
            ev.prevent_default();
            load();
        }>
        <input
        type="text"
        placeholder="Search products" //should be search njiwa
        prop:value=move || query.get()
        on:input=move |ev| set_query.set(event_target_value(&ev))
        />
        <button type="submit">"Search"</button>
        </form>
        </div>

        <main class="grid">
        <For
        each=move || products.get()
        key=|p| p.id
        children=move |p| {
            let auth = expect_context::<Auth>();
            let navigate = use_navigate();
            let id = p.id;
            let label =  RwSignal::new("Add to Cart".to_string());
            let img = p.images.first().map(|i| format!("{API}{i}"));

            let on_add = move |_| {
                let Some(token) = auth.token() else {
                    navigate("/login", Default::default());
                    return;
                };
                let navigate = navigate.clone();
                spawn_local(async move {
                    match add_to_cart_request(&token, id).await {
                        Ok(()) => label.set("Added".to_string()),
                        Err(ApiError::Unauthorized) => {
                            // token expired or invalid
                            auth.clear();
                            navigate("/login", Default::default());
                        }
                        Err(ApiError::Failed(msg)) => label.set(msg),
                    }
                });
            };

            view! {
                <article class="card">
                <div class="card-img">
                {img.map(|src| view! {<img src=src alt=p.name.clone() />})}
                </div>
                <div class="row">
                <h3>{p.name.clone()}</h3>
                <span class="price">"MWK " {money(p.price)}</span>
                </div>
                <div class="actions">
                <button class="btn" on:click=on_add>
                {move || label.get()}
                </button>
                </div>
                </article>
            }
        }
        />
        {move || products.get().is_empty().then(|| view! {
            <p class="empty">"No products found"</p>
        })}
        </main>
    }
}