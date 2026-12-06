use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::components::Header;
use crate::pages::{Home, LoginPage, SignupPage, CartPage, OrdersPage, SalesPage, SellPage, ListingsPage, ProductPage, ChatPage, InboxPage};
use crate::auth::{Auth, Unread};


#[component]
pub fn App() -> impl IntoView {
    provide_context(Auth::load());
    provide_context(Unread(RwSignal::new(0)));
    provide_context(Auth::load());

    view! {
        <Router>
            <Header />
            <Routes fallback=|| view! { <p class="empty">"Page not found."</p> }>
                <Route path=path!("/") view=Home />
                <Route path=path!("/login") view=LoginPage />
                <Route path=path!("/signup") view=SignupPage />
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