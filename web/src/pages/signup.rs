use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::api::{SignupBody, signup_request};
use crate::components::Field;

#[component]
pub fn SignupPage() -> impl IntoView {
    let username = RwSignal::new(String::new());
    let firstname = RwSignal::new(String::new());
    let lastname = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let (error, set_error) = signal(None::<String>);
    let (success, set_success) = signal(None::<String>);
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let body = SignupBody {
            username: username.get_untracked().trim().to_string(),
            firstname: firstname.get_untracked().trim().to_string(),
            lastname: lastname.get_untracked().trim().to_string(),
            phone: phone.get_untracked().trim().to_string(),
            email: email.get_untracked().trim().to_string(),
            password: password.get_untracked(),
        };
        submitting.set(true);
        spawn_local(async move {
            match signup_request(body).await {
                Ok(()) => {
                    set_error.set(None);
                    set_success.set(Some(
                        "Check your email for a verification link. Your account will be created after you verify it.".to_string(),
                    ));
                }
                Err(msg) => {
                    set_success.set(None);
                    set_error.set(Some(msg));
                }
            }
            submitting.set(false);
        });
    };

    view! {
        <main class="auth-shell">
            <aside class="auth-story">
                <img class="brand-art" src="/luxeora-logo.png" alt="Luxeora — Your world, beautiful choices"/>
                <p class="hero-kicker">"A MARKETPLACE WITH HEART"</p>
                <h1>"Good things start here."</h1>
                <p>"Discover thoughtful finds, meet local sellers, and keep every order close at hand."</p>
                <div class="auth-promises">
                    <span>"✓  Shop independent"</span>
                    <span>"✓  Talk directly with sellers"</span>
                    <span>"✓  A little more local"</span>
                </div>
            </aside>
            <Show
                when=move || success.get().is_none()
                fallback=move || view! {
                    <section class="auth auth-success" role="status">
                        <span class="auth-icon" aria-hidden="true">"✉"</span>
                        <p class="hero-kicker">"ONE LAST STEP"</p>
                        <h2>"Check your inbox"</h2>
                        <p class="muted">{move || success.get().unwrap_or_default()}</p>
                        <A href="/login" attr:class="btn solid">"Continue to log in"</A>
                        <p class="muted small">"If the email isn’t there, check your spam folder."</p>
                    </section>
                }
            >
                <form class="auth auth-signup" on:submit=on_submit>
                    <p class="hero-kicker">"JOIN LUXEORA"</p>
                    <h2>"Create your account"</h2>
                    <p class="muted">"Your email keeps your account secure and helps sellers connect with you after an order."</p>
                    <div class="auth-fields">
                        <Field label="Username" kind="text" value=username />
                        <Field label="First name" kind="text" value=firstname />
                        <Field label="Last name" kind="text" value=lastname />
                        <Field label="Phone" kind="tel" value=phone />
                        <Field label="Email" kind="email" value=email />
                        <Field label="Create password" kind="password" value=password />
                    </div>
                    <p class="field-help">"Use at least 8 characters. We’ll email a verification link before activating your account."</p>
                    {move || error.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
                    <button class="btn solid" type="submit" prop:disabled=move || submitting.get()>
                        {move || if submitting.get() { "Sending verification link…" } else { "Create account" }}
                    </button>
                    <p class="auth-switch">"Already have an account? " <A href="/login">"Log in"</A></p>
                </form>
            </Show>
        </main>
    }
}
