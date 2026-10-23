use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
pub struct Login {
    email: String,
    password: String,
}

#[derive(Deserialize)]
pub struct Signup {
    username: String,
    firstname: String,
    lastname: String,
    phone: String,
    email: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
pub struct Claims {
    sub: i32,
    exp: usize,
}

#[derive(Serialize)]
pub struct LoginResponse {
    token: String,
}
