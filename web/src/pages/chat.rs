use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::api::{fetch_chat, send_message_request, ApiError, ChatView, Message};
use crate::auth::Auth;
use crate::util::{clock, money};

#[component]
pub fn ChatPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let params = use_params_map();

    let head = RwSignal::new(None::<ChatView>);
    let msgs = RwSignal::new(Vec::<Message>::new());
    let last_id = RwSignal::new(0i32);
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let needs_login = RwSignal::new(false);
    let alive = RwSignal::new(true);
    let list = NodeRef::<leptos::html::Div>::new();

    // stops the polling loop when you leave the page
    on_cleanup(move || alive.set(false));

    Effect::new(move |_| {
        if needs_login.get() {
            auth.clear();
            navigate("/login", Default::default());
        }
    });

    let chat_id = move || params.read_untracked().get("id").and_then(|s| s.parse::<i32>().ok());

    let refresh = move || {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let Some(id) = chat_id() else {
            error.set(Some("Bad chat address".to_string()));
            return;
        };
        spawn_local(async move {
            let after = last_id.try_get_untracked().unwrap_or(0);
            let result = fetch_chat(&token, id, after).await;
            if !alive.try_get_untracked().unwrap_or(false) {
                return; // page was left while the request was in flight
            }
            match result {
                Ok(mut c) => {
                    let new = std::mem::take(&mut c.messages);
                    // two overlapping refreshes could return the same message twice
                    let seen = last_id.get_untracked();
                    let new: Vec<Message> = new.into_iter().filter(|m| m.id > seen).collect();
                    if let Some(m) = new.last() {
                        last_id.set(m.id);
                    }
                    if !new.is_empty() {
                        msgs.update(|v| v.extend(new));
                    }
                    head.set(Some(c));
                    error.set(None);
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => error.set(Some(m)),
            }
        });
    };

    refresh();
    spawn_local(async move {
        loop {
            TimeoutFuture::new(3_000).await;
            if !alive.try_get_untracked().unwrap_or(false) {
                break;
            }
            refresh();
        }
    });

    // keep the newest message in view
    Effect::new(move |_| {
        let _ = msgs.get();
        if let Some(el) = list.get() {
            el.set_scroll_top(el.scroll_height());
        }
    });

    let on_send = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = draft.get_untracked().trim().to_string();
        if text.is_empty() {
            return;
        }
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let Some(id) = chat_id() else { return };
        draft.set(String::new());
        spawn_local(async move {
            match send_message_request(&token, id, &text).await {
                Ok(()) => refresh(),
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    error.set(Some(m));
                    draft.set(text);
                }
            }
        });
    };

    view! {
        <section class="page">
            <A href="/">"← Back to shop"</A>
            {move || error.get().map(|m| view! { <p class="error">{m}</p> })}

            <div class="chat">
                {move || head.get().map(|c| {
                    let link = format!("/product/{}", c.product_id);
                    view! {
                        <div class="chat-head">
                            <strong>{c.other_name.clone()}</strong>
                            <div class="muted">
                                {if c.i_am_seller { "Asking about " } else { "About " }}
                                <A href=link>{c.product_name.clone()}</A>
                                " · MWK " {money(c.product_price)}
                            </div>
                        </div>
                    }
                })}

                <div class="chat-list" node_ref=list>
                    <For
                        each=move || msgs.get()
                        key=|m| m.id
                        children=move |m| {
                            let cls = if m.mine { "bubble mine" } else { "bubble" };
                            view! {
                                <div class=cls>
                                    <span>{m.body.clone()}</span>
                                    <small>{clock(&m.created_at)}</small>
                                </div>
                            }
                        }
                    />
                    {move || (head.get().is_some() && msgs.get().is_empty()).then(|| view! {
                        <p class="muted">"No messages yet. Say hello and ask about the price."</p>
                    })}
                </div>

                <form class="chat-form" on:submit=on_send>
                    <input
                        type="text"
                        placeholder="Type a message"
                        maxlength="1000"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                    <button class="btn solid" type="submit">"Send"</button>
                </form>
            </div>
        </section>
    }
}