use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::api::{ApiError, ProductDetail, add_to_cart_request, fetch_product, start_chat_request};
use crate::auth::Auth;
use crate::config::API;
use crate::util::money;

#[component]
pub fn ProductPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let params = use_params_map();

    let product = RwSignal::new(None::<ProductDetail>);
    let error = RwSignal::new(None::<String>);
    let label = RwSignal::new("Add to Cart".to_string());
    let needs_login = RwSignal::new(false);

    Effect::new(move |_| {
        if needs_login.get() {
            navigate("/login", Default::default());
        }
    });

    // reruns if the id in the address changes
    Effect::new(move |_| {
        let id = params.read().get("id").and_then(|s| s.parse::<i32>().ok());
        let Some(id) = id else {
            error.set(Some("Bad product address".to_string()));
            return;
        };
        spawn_local(async move {
            match fetch_product(id).await {
                Ok(p) => {
                    product.set(Some(p));
                    error.set(None);
                }
                Err(ApiError::Failed(m)) => error.set(Some(m)),
                Err(ApiError::Unauthorized) => {}
            }
        });
    });

    let add = move |pid: i32| {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            match add_to_cart_request(&token, pid).await {
                Ok(()) => label.set("Added ✓".to_string()),
                Err(ApiError::Unauthorized) => {
                    auth.clear();
                    needs_login.set(true);
                }
                Err(ApiError::Failed(m)) => label.set(m),
            }
        });
    };
    let chat_label = RwSignal::new("Chat with seller".to_string());
    let go_chat = RwSignal::new(None::<i32>);
    let nav_chat = use_navigate();

    Effect::new(move |_| {
        if let Some(cid) = go_chat.get() {
            nav_chat(&format!("/chat/{cid}"), Default::default());
        }
    });

    let start_chat = move |pid: i32| {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        spawn_local(async move {
            match start_chat_request(&token, pid).await {
                Ok(cid) => go_chat.set(Some(cid)),
                Err(ApiError::Unauthorized) => {
                    auth.clear();
                    needs_login.set(true);
                }
                Err(ApiError::Failed(m)) => chat_label.set(m),
            }
        });
    };

    view! {
            <section class="page">
                <A href="/">"← Back to shop"</A>
                {move || error.get().map(|m| view! { <p class="error">{m}</p> })}
                {move || product.get().map(|p| {
                    let id = p.id;
                    let alt = p.name.clone();
                    let imgs: Vec<String> = p.images.iter().map(|i| format!("{API}{i}")).collect();
                    view! {
                        <div class="detail">
                            {if imgs.is_empty() {
                                view! { <div class="card-img"></div> }.into_any()
                            } else {
                                view! {
                                    <div class="gallery">
                                        {imgs.into_iter().map(move |src| view! {
                                            <img src=src alt=alt.clone() />
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                            <div class="detail-info">
                                <h1>{p.name.clone()}</h1>
                                <p class="muted">"Sold by " {p.seller_name.clone()}</p>
                                <div class="detail-price">"MWK " {money(p.price)}</div>
                                <p>{p.description.clone().unwrap_or_default()}</p>
                                <div class="actions">
        <button class="btn solid" on:click=move |_| add(id)>
            {move || label.get()}
        </button>
        <button class="btn" on:click=move |_| start_chat(id)>
            {move || chat_label.get()}
        </button>
    </div>
    <p class="muted">
        "Ask questions or negotiate the price in the app. Your phone number stays private until you place an order."
    </p>
                            </div>
                        </div>
                    }
                })}
            </section>
        }
}
