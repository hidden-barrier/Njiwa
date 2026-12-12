pub const API: &str = match option_env!("NJIWA_API_URL") {
    Some(value) => value,
    None => "http://127.0.0.1:2000",
};