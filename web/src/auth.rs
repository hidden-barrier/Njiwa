use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct Auth(RwSignal<Option<String>>);

impl Auth {
    pub fn load() -> Self {
        Self(RwSignal::new(LocalStorage::get("token").ok()))
    }
    pub fn token(&self) -> Option<String> {
        self.0.get()
    }
    pub fn set(&self, token: String) {
        let _ = LocalStorage::set("token", &token);
        self.0.set(Some(token));
    }
    pub fn clear(&self) {
        LocalStorage::delete("token");
        self.0.set(None);
    }
    pub fn token_untracked(&self) -> Option<String> {
        self.0.get_untracked()
    }
}
#[derive(Clone, Copy)]
pub struct Unread(pub RwSignal<u64>);

#[derive(Clone, Copy)]
pub struct PendingSales(pub RwSignal<u64>);
