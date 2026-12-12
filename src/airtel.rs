use serde_json::{Value, json};

fn base_url() -> &'static str {
    match std::env::var("AIRTEL_ENV").as_deref() {
        Ok("production") => "https://openapi.airtel.mw",
        _ => "https://openapiuat.airtel.mw",
    }
}

async fn token(client: &reqwest::Client) -> Result<String, ()> {
    let id = std::env::var("AIRTEL_CLIENT_ID").map_err(|_| ())?;
    let secret = std::env::var("AIRTEL_CLIENT_SECRET").map_err(|_| ())?;

    let res = client
        .post(format!("{}/auth/oauth2/token", base_url()))
        .json(&json!({
            "client_id": id,
            "client_secret": secret,
            "grant_type": "client_credentials",
        }))
        .send()
        .await
        .map_err(|_| ())?;

    let body: Value = res.json().await.map_err(|_| ())?;
    match body["access_token"].as_str() {
        Some(t) => Ok(t.to_string()),
        None => {
            println!("airtel token error: {body}");
            Err(())
        }
    }
}

// no country code
pub fn msisdn(phone: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    let digits = digits.strip_prefix("265").unwrap_or(&digits).to_string();
    digits.trim_start_matches('0').to_string()
}

// Ok(Some(id)) = Airtel's transaction id, Err = request not accepted
pub async fn collect(phone: &str, amount: i64, reference: &str) -> Result<Option<String>, ()> {
    let client = reqwest::Client::new();
    let tok = token(&client).await?;
    let country = std::env::var("AIRTEL_COUNTRY").unwrap_or_else(|_| "MW".to_string());
    let currency = std::env::var("AIRTEL_CURRENCY").unwrap_or_else(|_| "MWK".to_string());

    let res = client
    .post(format!("{}/merchant/v2/payments/", base_url()))
    .bearer_auth(tok)
    .header("X-Country", &country)
    .header("X-Currency", &currency)
    .header("Accept", "application/json")
    .json(&json!({
        "reference": reference,
        "subscriber": {"country": country, "currency": currency, "msisdn": msisdn(phone)},
        "transaction": {"amount": amount, "country": country, "currency": currency, "id": reference},
    }))
    .send()
    .await
    .map_err(|_| ())?;

    let status = res.status();
    let text = res.text().await.map_err(|_| ())?;
    println!("airtel collect status {status}: {text}");
    let body: Value = serde_json::from_str(&text).map_err(|_| ())?;

    if body["status"]["success"].as_bool() == Some(true) {
        Ok(None)
    } else {
        Err(())
    }
}
