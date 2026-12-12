use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::request_password_reset;
use crate::components::Field;

#[component]
pub fn ForgotPasswordPage() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let message = RwSignal::new(None::<String>);
    let error = RwSignal::new(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let address = email.get_untracked().trim().to_string();
        spawn_local(async move {
            match request_password_reset(&address).await {
                Ok(()) => {
                    error.set(None);
                    message.set(Some(
                        "If an account exists for that email, a password reset link will be sent."
                            .to_string(),
                    ));
                }
                Err(reason) => {
                    message.set(None);
                    error.set(Some(reason));
                }
            }
        });
    };

    view! {
        <form class="auth" on:submit=on_submit>
            <h2>"Reset your password"</h2>
            <p class="muted">"Enter your account email and we’ll send a reset link if it matches an account."</p>
            <Field label="Email" kind="email" value=email />
            {move || error.get().map(|text| view! { <p class="error">{text}</p> })}
            {move || message.get().map(|text| view! { <p class="notice">{text}</p> })}
            <button class="btn solid" type="submit">"Send reset link"</button>
        </form>
    }
}
