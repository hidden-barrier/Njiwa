use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

static REQUESTS: LazyLock<Mutex<HashMap<(String, &'static str), Vec<Instant>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn allow(user_id: i32, action: &'static str, limit: usize, window: Duration) -> bool {
    allow_key(&format!("user:{user_id}"), action, limit, window)
}

pub fn allow_key(key: &str, action: &'static str, limit: usize, window: Duration) -> bool {
    let now = Instant::now();
    let mut requests = REQUESTS.lock().expect("rate limiter poisoned");
    let timestamps = requests.entry((key.to_string(), action)).or_default();
    timestamps.retain(|timestamp| now.duration_since(*timestamp) < window);
    if timestamps.len() >= limit {
        return false;
    }
    timestamps.push(now);
    requests.retain(|_, timestamps| {
        timestamps.retain(|timestamp| now.duration_since(*timestamp) < window);
        !timestamps.is_empty()
    });
    true
}

#[cfg(test)]
mod tests {
    use super::allow;
    use std::time::Duration;

    #[test]
    fn rate_limit_is_per_user_and_action() {
        let window = Duration::from_secs(60);
        assert!(allow(9001, "test-a", 2, window));
        assert!(allow(9001, "test-a", 2, window));
        assert!(!allow(9001, "test-a", 2, window));
        assert!(allow(9002, "test-a", 2, window));
        assert!(allow(9001, "test-b", 2, window));
    }
}
