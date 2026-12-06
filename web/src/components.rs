use leptos::prelude::*;
use leptos_router::components::A;

use crate::auth::Auth;

#[component]
pub fn Field(label: &'static str, kind: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label>
            {label}
            <input
                type=kind
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            />
        </label>
    }
}

#[component]
pub fn Header() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let menu = NodeRef::<leptos::html::Details>::new();
    let close_menu = move |_: leptos::ev::MouseEvent| {
        if let Some(d) = menu.get_untracked() {
            let _ = d.remove_attribute("open");
        }
    };

    view! {
        <header class="topbar">
            <A href="/">
                <span class="logo"><span class="logo-mark">"N"</span>"Njiwa"</span>
            </A>
            <nav>
                <A href="/">"Shop"</A>
                <Show
                    when=move || auth.token().is_some()
                    fallback=|| view! {
                        <A href="/login">"Log in"</A>
                        <A href="/signup"><span class="pill solid">"Sign up"</span></A>
                    }
                >
                    <A href="/sell"><span class="pill">"+ Sell"</span></A>
                    <A href="/cart">"Cart"</A>
                    <details class="menu" node_ref=menu>
                        <summary>"Account"</summary>
                        <div class="menu-list" on:click=close_menu>
                            <A href="/orders">"My orders"</A>
                            <A href="/sales">"Sales"</A>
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