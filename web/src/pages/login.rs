use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};

use crate::api::login_request;
use crate::auth::Auth;
use crate::components::Field;

#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let query = use_query_map();
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let (error, set_error) = signal(None::<String>);
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let navigate = navigate.clone();
        let next = query
            .get()
            .get("next")
            .filter(|path| path.starts_with('/') && !path.starts_with("//"))
            .unwrap_or_else(|| "/".to_string());
        let (e, p) = (email.get_untracked().trim().to_string(), password.get_untracked());
        set_error.set(None);
        submitting.set(true);
        spawn_local(async move {
            match login_request(e, p).await {
                Ok(token) => {
                    auth.set(token);
                    navigate(&next, Default::default());
                }
                Err(msg) => set_error.set(Some(msg)),
            }
            submitting.set(false);
        });
    };

    view! {
        <main class="auth-shell auth-login-shell">
            <aside class="auth-story">
                <img class="brand-art" src="/luxeora-logo.png" alt="Luxeora — Your world, beautiful choices"/>
                <p class="hero-kicker">"WELCOME BACK"</p>
                <h1>"Your next good find is waiting."</h1>
                <p>"Pick up where you left off—your cart, conversations, and orders are right here."</p>
                <div class="auth-promises">
                    <span>"♡  Finds from local sellers"</span>
                    <span>"♡  Easy order updates"</span>
                    <span>"♡  Conversations in one place"</span>
                </div>
            </aside>
            <form class="auth" on:submit=on_submit>
                <p class="hero-kicker">"YOUR LUXEORA ACCOUNT"</p>
                <h2>"Welcome back"</h2>
                <p class="muted">"Log in to shop, follow your orders, or manage your store."</p>
                <Field label="Email" kind="email" value=email />
                <Field label="Password" kind="password" value=password />
                <A href="/forgot-password">"Forgot your password?"</A>
                {move || error.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
                <button class="btn solid" type="submit" prop:disabled=move || submitting.get()>
                    {move || if submitting.get() { "Logging in…" } else { "Log in" }}
                </button>
                <p class="auth-switch">"New to Luxeora? " <A href="/signup">"Create an account"</A></p>
            </form>
        </main>
    }
}
