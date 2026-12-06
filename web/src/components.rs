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
    view! {
        <header class="topbar">
            <span class="logo">"Njiwa"</span>
            <nav>
                <A href="/">"Shop"</A>
                <Show
                    when=move || auth.token().is_some()
                    fallback=|| view! {
                        <A href="/login">"Login"</A>
                        <A href="/signup">"Sign up"</A>
                    }
                >
                <A href="/sell">"Sell"</A>
                <A href="/sales">"Sales"</A>
                <A href="/cart">"Cart"</A>
                <A href="/orders">"Orders"</A>
                <A href="/listings">"Listings"</A>
                    <a href="#" on:click=move |ev| {
                        ev.prevent_default();
                        auth.clear();
                    }>"Log out"</a>
                </Show>
            </nav>
        </header>
    }
}