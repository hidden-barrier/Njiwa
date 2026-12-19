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
    let (error, set_error) = signal(None::<String>);
    let loaded = RwSignal::new(false);
    let loading = RwSignal::new(false);
    let request_id = RwSignal::new(0_u64);

    let load = move || {
        let q = query.get_untracked();
        let current_request = request_id.get_untracked() + 1;
        request_id.set(current_request);
        loading.set(true);
        set_error.set(None);
        spawn_local(async move {
            match fetch_products(q).await {
                Ok(found) if request_id.get_untracked() == current_request => {
                    set_products.set(found);
                }
                Ok(_) => {}
                Err(reason) if request_id.get_untracked() == current_request => {
                    set_error.set(Some(reason));
                    set_products.set(Vec::new());
                }
                Err(_) => {}
            }
            if request_id.get_untracked() == current_request {
                loading.set(false);
            }
            loaded.set(true);
        });
    };
    load();

    view! {
        <section class="hero">
            <div class="hero-inner">
                <p class="hero-kicker">"LUXEORA MARKETPLACE"</p>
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
                    <span>"♡  Discover thoughtfully"</span>
                    <span>"♡  Meet local sellers"</span>
                    <span>"♡  Keep orders together"</span>
                </div>
                <p class="hero-sell">"Have something lovely to sell? " <A href="/sell">"Open your shop"</A></p>
            </div>
        </section>

        <div class="section-head">
            <div>
                <p class="hero-kicker">"FRESH FROM THE COMMUNITY"</p>
                <h2>"Find something to love"</h2>
            </div>
            <span class="muted">{move || if loading.get() {
                "Finding lovely things…".to_string()
            } else {
                let count = products.get().len();
                format!("{count} {}", if count == 1 { "listing" } else { "listings" })
            }}</span>
        </div>

        <main class="grid">
            {move || (loading.get() && !loaded.get()).then(|| {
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
                    let adding = RwSignal::new(false);
                    let img = p.images.first().map(|i| format!("{API}{i}"));
                    let initial: String = p
                        .name
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().to_string())
                        .unwrap_or_default();

                    let on_add = move |_| {
                        if adding.get_untracked() {
                            return;
                        }
                        let Some(token) = auth.token_untracked() else {
                            navigate("/login?next=%2Fcart", Default::default());
                            return;
                        };
                        let navigate = navigate.clone();
                        adding.set(true);
                        spawn_local(async move {
                            match add_to_cart_request(&token, id).await {
                                Ok(()) => label.set("Added ✓".to_string()),
                                Err(ApiError::Unauthorized) => {
                                    auth.clear();
                                    navigate("/login?next=%2Fcart", Default::default());
                                }
                                Err(ApiError::Failed(msg)) => label.set(msg),
                            }
                            adding.set(false);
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
                                <button class="btn solid" aria-label=add_label prop:disabled=move || adding.get() on:click=on_add>
                                    {move || if adding.get() { "Adding…".to_string() } else { label.get() }}
                                </button>
                            </div>
                        </article>
                    }
                }
            />
            {move || error.get().map(|message| view! {
                <div class="empty-panel" role="alert">
                    <strong>"We couldn’t load the listings"</strong>
                    <p>{message}</p>
                    <button class="btn" on:click=move |_| load()>"Try again"</button>
                </div>
            })}
            {move || (loaded.get() && !loading.get() && error.get().is_none() && products.get().is_empty()).then(|| view! {
                <div class="empty-panel">
                    <strong>"No finds just yet"</strong>
                    <p>"Try another search, or be the first to share something with the community."</p>
                    <button class="btn" on:click=move |_| {
                        set_query.set(String::new());
                        load();
                    }>"Clear search"</button>
                    <A href="/sell">"Create a listing"</A>
                </div>
            })}
        </main>
    }
}
