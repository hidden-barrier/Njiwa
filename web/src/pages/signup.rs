use leptos::prelude::*;
use leptos::task::spawn_local;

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

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let body = SignupBody {
            username: username.get_untracked(),
            firstname: firstname.get_untracked(),
            lastname: lastname.get_untracked(),
            phone: phone.get_untracked(),
            email: email.get_untracked(),
            password: password.get_untracked(),
        };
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
        });
    };

    view! {
        <form class="auth" on:submit=on_submit>
            <h2>"Create an account"</h2>
            <Field label="Username" kind="text" value=username />
            <Field label="First name" kind="text" value=firstname />
            <Field label="Last name" kind="text" value=lastname />
            <Field label="Phone" kind="tel" value=phone />
            <Field label="Email" kind="email" value=email />
            <Field label="Password (at least 8 characters)" kind="password" value=password />
            {move || error.get().map(|m| view! { <p class="error">{m}</p> })}
            {move || success.get().map(|m| view! { <p class="notice">{m}</p> })}
            <button class="btn solid" type="submit">"Sign up"</button>
        </form>
    }
}
