use std::io;
use std::time::Duration;

use crate::discovery::http::{https_request, json_string_values};
use crate::tls::https::{HttpsClient, HttpsServer};

pub const DEFAULT_RELAY_POOL: &str = "https://relays.syncthing.net/endpoint";

pub fn parse_relay_pool_json(json: &str) -> Vec<String> {
    json_string_values(json, "url")
        .into_iter()
        .filter(|u| u.starts_with("relay://"))
        .collect()
}

pub fn fetch_relay_pool(
    pool: &HttpsServer,
    client: &HttpsClient,
    timeout: Duration,
) -> io::Result<Vec<String>> {
    let response = https_request(pool, client, "GET", &pool.path, None, None, timeout)?;
    if response.status != 200 {
        return Err(io::Error::other(format!(
            "Relay pool HTTP {}",
            response.status
        )));
    }
    Ok(parse_relay_pool_json(&response.body))
}
