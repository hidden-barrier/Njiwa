use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::login_request;
use crate::auth::Auth;
use crate::components::Field;

#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let (error, set_error) = signal(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let navigate = navigate.clone();
        let (e, p) = (email.get_untracked(), password.get_untracked());
        spawn_local(async move {
            match login_request(e, p).await {
                Ok(token) => {
                    auth.set(token);
                    navigate("/", Default::default());
                }
                Err(msg) => set_error.set(Some(msg)),
            }
        });
    };

    view! {
        <form class="auth" on:submit=on_submit>
            <h2>"Log in"</h2>
            <Field label="Email" kind="email" value=email />
            <Field label="Password" kind="password" value=password />
            <a href="/forgot-password">"Forgot your password?"</a>
            {move || error.get().map(|m| view! { <p class="error">{m}</p> })}
            <button class="btn solid" type="submit">"Log in"</button>
        </form>
    }
}
