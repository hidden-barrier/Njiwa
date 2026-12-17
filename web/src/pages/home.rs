use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::api::{ApiError, Product, add_to_cart_request, fetch_products};
use crate::auth::Auth;
use crate::config::API;
use crate::util::money;

#[component]
pub fn Home() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (products, set_products) = signal(Vec::<Product>::new());
    let loaded = RwSignal::new(false);

    let load = move || {
        let q = query.get_untracked();
        spawn_local(async move {
            set_products.set(fetch_products(q).await);
            loaded.set(true);
        });
    };
    load();

    view! {
        <section class="hero">
            <div class="hero-inner">
                <p class="hero-kicker">"NJIWA MARKETPLACE"</p>
                <h1>"Good finds, from independent sellers."</h1>
                <p>"Explore the latest listings, chat directly with sellers, and keep your orders in one place."</p>
                <form class="search" role="search" on:submit=move |ev| {
                    ev.prevent_default();
                    load();
                }>
                    <input
                        type="text"
                        aria-label="Search listings"
                        placeholder="What are you looking for?"
                        prop:value=move || query.get()
                        on:input=move |ev| set_query.set(event_target_value(&ev))
                    />
                    <button type="submit">"Search"</button>
                </form>
                <div class="hero-highlights" aria-label="Marketplace features">
                    <span>"Discover products"</span>
                    <span>"Message sellers"</span>
                    <span>"Track your orders"</span>
                </div>
            </div>
        </section>

        <div class="section-head">
            <h2>"Latest listings"</h2>
            <span class="muted">{move || {
                let count = products.get().len();
                format!("{count} {}", if count == 1 { "listing" } else { "listings" })
            }}</span>
        </div>

        <main class="grid">
            {move || (!loaded.get()).then(|| {
                (0..8).map(|_| view! { <div class="skeleton"></div> }).collect_view()
            })}
            <For
                each=move || products.get()
                key=|p| p.id
                children=move |p| {
                    let auth = expect_context::<Auth>();
                    let navigate = use_navigate();
                    let id = p.id;
                    let add_label = format!("Add {} to cart", p.name);
                    let label = RwSignal::new("Add to cart".to_string());
                    let img = p.images.first().map(|i| format!("{API}{i}"));
                    let initial: String = p
                        .name
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().to_string())
                        .unwrap_or_default();

                    let on_add = move |_| {
                        let Some(token) = auth.token_untracked() else {
                            navigate("/login", Default::default());
                            return;
                        };
                        let navigate = navigate.clone();
                        spawn_local(async move {
                            match add_to_cart_request(&token, id).await {
                                Ok(()) => label.set("Added ✓".to_string()),
                                Err(ApiError::Unauthorized) => {
                                    auth.clear();
                                    navigate("/login", Default::default());
                                }
                                Err(ApiError::Failed(msg)) => label.set(msg),
                            }
                        });
                    };

                    view! {
                        <article class="card">
                            <A href=format!("/product/{id}")>
                                <div class="card-img">
                                    {match img {
                                        Some(src) => view! { <img src=src alt=p.name.clone() /> }.into_any(),
                                        None => view! { <span class="ph">{initial}</span> }.into_any(),
                                    }}
                                </div>
                                <div class="card-body">
                                    <h3>{p.name.clone()}</h3>
                                    <span class="price">"MWK " {money(p.price)}</span>
                                </div>
                            </A>
                            <div class="actions">
                                <button class="btn solid" aria-label=add_label on:click=on_add>
                                    {move || label.get()}
                                </button>
                            </div>
                        </article>
                    }
                }
            />
            {move || (loaded.get() && products.get().is_empty()).then(|| view! {
                <p class="empty">"No products found."</p>
            })}
        </main>
    }
}
