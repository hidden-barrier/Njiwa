use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::auth::{Auth, PendingSales, Unread};
use crate::components::Header;
use crate::pages::{
    CartPage, ChatPage, ForgotPasswordPage, Home, InboxPage, ListingsPage, LoginPage, OrdersPage,
    ProductPage, ResetPasswordPage, SalesPage, SellPage, SignupPage, VerifyEmailPage,
};

#[component]
pub fn App() -> impl IntoView {
    provide_context(Auth::load());
    provide_context(Unread(RwSignal::new(0)));
    provide_context(PendingSales(RwSignal::new(0)));
    provide_context(Auth::load());

    view! {
        <Router>
            <Header />
            <Routes fallback=|| view! { <p class="empty">"Page not found."</p> }>
                <Route path=path!("/") view=Home />
                <Route path=path!("/login") view=LoginPage />
                <Route path=path!("/forgot-password") view=ForgotPasswordPage />
                <Route path=path!("/reset-password") view=ResetPasswordPage />
                <Route path=path!("/signup") view=SignupPage />
                <Route path=path!("/verify-email") view=VerifyEmailPage />
                <Route path=path!("/cart") view=CartPage />
                <Route path=path!("/orders") view=OrdersPage />
                <Route path=path!("/sales") view=SalesPage />
                <Route path=path!("/sell") view=SellPage />
                <Route path=path!("/listings") view=ListingsPage />
                <Route path=path!("/product/:id") view=ProductPage />
                <Route path=path!("/chat/:id") view=ChatPage />
                <Route path=path!("/chats") view=InboxPage />
            </Routes>
        </Router>
    }
}
