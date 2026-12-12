use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use crate::api::reset_password;
use crate::components::Field;

#[component]
pub fn ResetPasswordPage() -> impl IntoView {
    let query = use_query_map();
    let password = RwSignal::new(String::new());
    let confirmation = RwSignal::new(String::new());
    let message = RwSignal::new(None::<String>);
    let error = RwSignal::new(None::<String>);
    let completed = RwSignal::new(false);

    view! {
        <Show
            when=move || !completed.get()
            fallback=move || view! {
                <section class="page">
                    <h2>"Password updated"</h2>
                    {move || message.get().map(|text| view! { <p class="notice">{text}</p> })}
                    <a class="btn solid" href="/login">"Go to log in"</a>
                </section>
            }
        >
            <form class="auth" on:submit=move |ev: leptos::ev::SubmitEvent| {
                ev.prevent_default();
                let Some(token) = query.get().get("token") else {
                    error.set(Some(
                        "This password reset link is invalid or has expired".to_string(),
                    ));
                    return;
                };
                let new_password = password.get_untracked();
                if new_password != confirmation.get_untracked() {
                    error.set(Some("The passwords do not match".to_string()));
                    return;
                }

                spawn_local(async move {
                    match reset_password(&token, &new_password).await {
                        Ok(()) => {
                            error.set(None);
                            completed.set(true);
                            message.set(Some(
                                "Your password has been updated. You can now log in.".to_string(),
                            ));
                        }
                        Err(reason) => error.set(Some(reason)),
                    }
                });
            }>
                <h2>"Choose a new password"</h2>
                <Field label="New password (at least 8 characters)" kind="password" value=password />
                <Field label="Confirm new password" kind="password" value=confirmation />
                {move || error.get().map(|text| view! { <p class="error">{text}</p> })}
                <button class="btn solid" type="submit">"Update password"</button>
            </form>
        </Show>
    }
}
