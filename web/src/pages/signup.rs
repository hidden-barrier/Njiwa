use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::{login_request, signup_request, SignupBody};
use crate::auth::Auth;
use crate::components::Field;

#[component]
pub fn SignupPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();
    let username = RwSignal::new(String::new());
    let firstname = RwSignal::new(String::new());
    let lastname = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let (error, set_error) = signal(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let navigate = navigate.clone();
        let body = SignupBody {
            username: username.get_untracked(),
            firstname: firstname.get_untracked(),
            lastname: lastname.get_untracked(),
            phone: phone.get_untracked(),
            email: email.get_untracked(),
            password: password.get_untracked(),
        };
        let (e, p) = (body.email.clone(), body.password.clone());
        spawn_local(async move {
            if let Err(msg) = signup_request(body).await {
                set_error.set(Some(msg));
                return;
            }
            // account created, log straight in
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
            <h2>"Create an account"</h2>
            <Field label="Username" kind="text" value=username />
            <Field label="First name" kind="text" value=firstname />
            <Field label="Last name" kind="text" value=lastname />
            <Field label="Phone" kind="tel" value=phone />
            <Field label="Email" kind="email" value=email />
            <Field label="Password" kind="password" value=password />
            {move || error.get().map(|m| view! { <p class="error">{m}</p> })}
            <button class="btn solid" type="submit">"Sign up"</button>
        </form>
    }
}