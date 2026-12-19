use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::api::{
    ApiError, ChatView, Message, OfferState, decide_offer_request, fetch_chat, fetch_unread,
    make_offer_request, send_message_request,
};
use crate::auth::{Auth, Unread};
use crate::util::{clock, money, offer_label};

#[component]
pub fn ChatPage() -> impl IntoView {
    let unread = expect_context::<Unread>().0;
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let params = use_params_map();

    let head = RwSignal::new(None::<ChatView>);
    let msgs = RwSignal::new(Vec::<Message>::new());
    let offers = RwSignal::new(Vec::<OfferState>::new());
    let last_id = RwSignal::new(0i32);
    let draft = RwSignal::new(String::new());
    let show_offer = RwSignal::new(false);
    let offer_input = RwSignal::new(String::new());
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

    let chat_id = move || {
        params
            .read_untracked()
            .get("id")
            .and_then(|s| s.parse::<i32>().ok())
    };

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
                    let seen = last_id.get_untracked();
                    let new: Vec<Message> = new.into_iter().filter(|m| m.id > seen).collect();
                    let got_new = !new.is_empty();
                    if let Some(m) = new.last() {
                        last_id.set(m.id);
                    }
                    if got_new {
                        msgs.update(|v| v.extend(new));
                    }
                    // statuses of every offer in the chat, so old cards update too
                    offers.set(c.offers.clone());
                    head.set(Some(c));
                    error.set(None);

                    // the server just marked this chat read, so update the header now
                    if got_new {
                        let t = token.clone();
                        spawn_local(async move {
                            if let Ok(n) = fetch_unread(&t).await {
                                unread.set(n);
                            }
                        });
                    }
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
            if document().hidden() {
                continue; // background tab: let the header notify instead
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

    let on_offer = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Ok(price) = offer_input
            .get_untracked()
            .trim()
            .replace(',', "")
            .parse::<i64>()
        else {
            error.set(Some("Enter a valid price".to_string()));
            return;
        };
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let Some(id) = chat_id() else { return };
        spawn_local(async move {
            match make_offer_request(&token, id, price).await {
                Ok(()) => {
                    offer_input.set(String::new());
                    show_offer.set(false);
                    error.set(None);
                    refresh();
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => error.set(Some(m)),
            }
        });
    };

    let decide = move |message_id: i32, status: &'static str| {
        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };
        let Some(id) = chat_id() else { return };
        spawn_local(async move {
            match decide_offer_request(&token, id, message_id, status).await {
                Ok(()) => refresh(),
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => {
                    error.set(Some(m));
                    refresh();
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
                            {c.agreed_price.map(|p| view! {
                                <div class="agreed">"Agreed price: MWK " {money(p)}</div>
                            })}
                        </div>
                    }
                })}

                <div class="chat-list" node_ref=list>
                    <For
                        each=move || msgs.get()
                        key=|m| m.id
                        children=move |m| {
                            let mid = m.id;
                            let mine = m.mine;
                            let base = if mine { "bubble mine" } else { "bubble" };
                            let time = clock(&m.created_at);
                            match m.offer_price {
                                Some(price) => {
                                    // current status comes from the polled list, so cards update live
                                    let first = m.offer_status.clone();
                                    let status = Memo::new(move |_| {
                                        offers
                                            .get()
                                            .iter()
                                            .find(|o| o.id == mid)
                                            .map(|o| o.status.clone())
                                            .or_else(|| first.clone())
                                            .unwrap_or_default()
                                    });
                                    view! {
                                        <div class=format!("{base} offer")>
                                            <small class="offer-label">"Price offer"</small>
                                            <strong class="offer-price">"MWK " {money(price)}</strong>
                                            <span class=move || format!("badge {}", status.get())>
                                                {move || offer_label(&status.get())}
                                            </span>
                                            {move || (status.get() == "pending" && !mine).then(|| view! {
                                                <div class="actions">
                                                    <button class="btn solid" on:click=move |_| decide(mid, "accepted")>
                                                        "Accept"
                                                    </button>
                                                    <button class="btn" on:click=move |_| decide(mid, "declined")>
                                                        "Decline"
                                                    </button>
                                                </div>
                                            })}
                                            <small>{time}</small>
                                        </div>
                                    }
                                    .into_any()
                                }
                                None => view! {
                                    <div class=base>
                                        <span>{m.body.clone()}</span>
                                        <small>{time}</small>
                                    </div>
                                }
                                .into_any(),
                            }
                        }
                    />
                    {move || (head.get().is_some() && msgs.get().is_empty()).then(|| view! {
                        <p class="muted">"No messages yet. Say hello and ask about the price."</p>
                    })}
                </div>

                <div class="chat-tools">
                    <button class="btn" on:click=move |_| show_offer.update(|v| *v = !*v)>
                        "Make an offer"
                    </button>
                </div>
                {move || show_offer.get().then(|| view! {
                    <form class="chat-form offer-form" on:submit=on_offer>
                        <span class="muted">"MWK"</span>
                        <input
                            type="number"
                            min="1"
                            placeholder="Your price"
                            prop:value=move || offer_input.get()
                            on:input=move |ev| offer_input.set(event_target_value(&ev))
                        />
                        <button class="btn solid" type="submit">"Send offer"</button>
                    </form>
                })}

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
