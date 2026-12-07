// 8500 -> "8,500"
pub fn money(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.chars().rev().collect()
}

pub fn status_label(s: &str) -> &'static str {
    match s {
        "pending" => "Pending",
        "completed" => "Completed",
        "cancelled" => "Cancelled",
        _ => "Unknown",
    }
}
// "2026-12-06T13:57:36.114632+00:00" -> local time like "15:57"
pub fn clock(rfc3339: &str) -> String {
    let base = rfc3339.get(..19).unwrap_or(rfc3339);
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&format!("{base}Z")));
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}
pub fn offer_label(s: &str) -> &'static str {
    match s {
        "pending" => "Waiting",
        "accepted" => "Accepted",
        "declined" => "Declined",
        "superseded" => "Replaced",
        _ => "",
    }
}