use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::api::{ApiError, ChatSummary, fetch_chats};
use crate::auth::Auth;
use crate::util::clock;

#[component]
pub fn InboxPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();

    let chats = RwSignal::new(Vec::<ChatSummary>::new());
    let loaded = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let needs_login = RwSignal::new(false);
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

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
            let result = fetch_chats(&token).await;
            if !alive.try_get_untracked().unwrap_or(false) {
                return;
            }
            match result {
                Ok(list) => {
                    chats.set(list);
                    loaded.set(true);
                    error.set(None);
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => error.set(Some(m)),
            }
        });
    };
    reload();

    spawn_local(async move {
        loop {
            TimeoutFuture::new(5_000).await;
            if !alive.try_get_untracked().unwrap_or(false) {
                break;
            }
            reload();
        }
    });

    view! {
        <section class="page">
            <h2>"Messages"</h2>
            {move || error.get().map(|m| view! { <p class="error">{m}</p> })}
            {move || (loaded.get() && chats.get().is_empty()).then(|| view! {
                <p class="empty">
                    "No conversations yet. Open a product and tap Chat with seller to start one."
                </p>
            })}

            <div class="chat-links">
                <For
                    each=move || chats.get()
                    key=|c| (c.id, c.unread, c.last_at.clone())
                    children=move |c| {
                        let link = format!("/chat/{}", c.id);
                        let unread = c.unread;
                        let time = clock(&c.last_at);
                        let preview = c
                            .last_message
                            .clone()
                            .unwrap_or_else(|| "No messages yet".to_string());
                        let cls = if unread > 0 { "chat-row unread" } else { "chat-row" };
                        view! {
                            <A href=link>
                                <div class=cls>
                                    <div class="chat-row-main">
                                        <strong>{c.other_name.clone()}</strong>
                                        <span class="muted">" · " {c.product_name.clone()}</span>
                                        <p class="chat-preview">{preview}</p>
                                    </div>
                                    <div class="chat-row-side">
                                        <small class="muted">{time}</small>
                                        {(unread > 0).then(|| view! { <span class="dot">{unread}</span> })}
                                    </div>
                                </div>
                            </A>
                        }
                    }
                />
            </div>
        </section>
    }
}
