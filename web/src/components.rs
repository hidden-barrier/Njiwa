use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::api::{ApiError, fetch_pending_sales_count, fetch_unread};
use crate::auth::{Auth, PendingSales, Unread};

#[component]
pub fn Field(label: &'static str, kind: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label>
            {label}
            <input
                type=kind
                autocomplete=match label {
                    "Username" => "username",
                    "First name" => "given-name",
                    "Last name" => "family-name",
                    "Phone" => "tel",
                    "Email" => "email",
                    "Password" => "current-password",
                    "Create password" => "new-password",
                    "New password (at least 8 characters)" => "new-password",
                    "Confirm new password" => "new-password",
                    _ => "off",
                }
                required
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            />
        </label>
    }
}

#[component]
pub fn Header() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let unread = expect_context::<Unread>().0;
    let pending_sales = expect_context::<PendingSales>().0;
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));

    let menu = NodeRef::<leptos::html::Details>::new();
    let close_menu = move |_: leptos::ev::MouseEvent| {
        if let Some(d) = menu.get_untracked() {
            let _ = d.remove_attribute("open");
        }
    };

    let check = move || {
        let Some(token) = auth.token_untracked() else {
            unread.set(0);
            pending_sales.set(0);
            return;
        };
        let sales_token = token.clone();
        spawn_local(async move {
            match fetch_pending_sales_count(&sales_token).await {
                Ok(count) => pending_sales.set(count),
                Err(ApiError::Unauthorized) => auth.clear(),
                Err(ApiError::Failed(_)) => {}
            }
        });
        spawn_local(async move {
            match fetch_unread(&token).await {
                Ok(n) => unread.set(n),
                Err(ApiError::Unauthorized) => auth.clear(),
                Err(ApiError::Failed(_)) => {}
            }
        });
    };

    // runs on load and whenever you log in or out
    Effect::new(move |_| {
        let _ = auth.token();
        check();
    });

    spawn_local(async move {
        loop {
            TimeoutFuture::new(10_000).await;
            if !alive.try_get_untracked().unwrap_or(false) {
                break;
            }
            check();
        }
    });

    // Include the unread count in the branded tab title.
    Effect::new(move |_| {
        let n = unread.get();
        document().set_title(&if n > 0 {
            format!("({n}) Luxeora")
        } else {
            "Luxeora".to_string()
        });
    });

    view! {
        <header class="topbar">
            <A href="/">
                <span class="logo">
                    <img class="logo-mark" src="/luxeora-app-icon.png" alt=""/>
                    "Luxeora"
                </span>
            </A>
            <nav aria-label="Main navigation">
                <A href="/">"Shop"</A>
                <Show
                    when=move || auth.token().is_some()
                    fallback=|| view! {
                        <A href="/login">"Log in"</A>
                        <A href="/signup"><span class="pill solid">"Sign up"</span></A>
                    }
                >
                    <A href="/sell"><span class="pill">"+ Sell"</span></A>
                    <A href="/chats">
                        "Messages"
                        {move || (unread.get() > 0).then(|| view! {
                            <span class="dot">{unread.get()}</span>
                        })}
                    </A>
                    <A href="/cart">"Cart"</A>
                    <details class="menu" node_ref=menu>
                        <summary>"Account"</summary>
                        <div class="menu-list" on:click=close_menu>
                            <A href="/orders">"My orders"</A>
                            <A href="/sales">
                                "Sales"
                                {move || (pending_sales.get() > 0).then(|| view! {
                                    <span class="dot">{pending_sales.get()}</span>
                                })}
                            </A>
                            <A href="/listings">"My listings"</A>
                            <a href="#" on:click=move |ev| {
                                ev.prevent_default();
                                auth.clear();
                            }>"Log out"</a>
                        </div>
                    </details>
                </Show>
            </nav>
        </header>
    }
}
