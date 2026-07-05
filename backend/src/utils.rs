use rand::{distributions::Alphanumeric, Rng};
use regex::Regex;

pub fn generate_order_number(sequence: i32) -> String {
    let date = chrono::Utc::now().format("%Y%m%d");
    format!("FC-{}-{:04}", date, sequence)
}

pub fn generate_random_string(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

pub fn is_valid_email(email: &str) -> bool {
    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    email_regex.is_match(email)
}

pub fn haversine_distance(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let r = 6371.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lng = (lng2 - lng1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

pub fn format_currency(amount: f64) -> String {
    format!("${:.2}", amount)
}

pub fn sanitize_input(input: &str) -> String {
    input.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

pub fn generate_slug(name: &str) -> String {
    let slug = name.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != ' ', "").replace(' ', "-");
    format!("{}-{}", slug, generate_random_string(6).to_lowercase())
}

pub fn truncate(text: &str, max_length: usize) -> String {
    if text.len() <= max_length { text.to_string() }
    else { format!("{}...", &text[..max_length.saturating_sub(3)]) }
}
