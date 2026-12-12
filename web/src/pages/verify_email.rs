use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use crate::api::verify_email_request;

#[component]
pub fn VerifyEmailPage() -> impl IntoView {
    let query = use_query_map();
    let message = RwSignal::new("Verifying your email address...".to_string());
    let verified = RwSignal::new(false);

    Effect::new(move |_| {
        let token = query.get().get("token");
        let Some(token) = token else {
            message.set("This verification link is invalid or has expired.".to_string());
            return;
        };
        spawn_local(async move {
            match verify_email_request(&token).await {
                Ok(()) => {
                    verified.set(true);
                    message.set(
                        "Email verified. Your account is ready; you can now log in.".to_string(),
                    );
                }
                Err(error) => message.set(error),
            }
        });
    });

    view! {
        <section class="page">
            <h2>"Verify your email"</h2>
            <p class=move || if verified.get() { "notice" } else { "muted" }>
                {move || message.get()}
            </p>
            <Show when=move || verified.get()>
                <a class="btn solid" href="/login">"Go to log in"</a>
            </Show>
        </section>
    }
}
