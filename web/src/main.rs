mod api;
mod app;
mod auth;
mod components;
mod config;
mod pages;
mod util;

fn main() {
    leptos::mount::mount_to_body(app::App);
}