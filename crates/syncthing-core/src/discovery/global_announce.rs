use std::io;
use std::time::Duration;

use super::http::https_request;
use crate::cert::DeviceIdentity;
use crate::tls::https::{HttpsClient, HttpsServer};

pub const DEFAULT_ANNOUNCE_SERVERS: [&str; 2] = [
    concat!(
        "https://discovery-announce-v4.syncthing.net/v2/?nolookup&id=",
        "LYXKCHX-VI3NYZR-ALCJBHF-WMZYSPK-QG6QJA3-MPFYMSO-U56GTUK-NA2MIAW"
    ),
    concat!(
        "https://discovery-announce-v6.syncthing.net/v2/?nolookup&id=",
        "LYXKCHX-VI3NYZR-ALCJBHF-WMZYSPK-QG6QJA3-MPFYMSO-U56GTUK-NA2MIAW"
    ),
];

pub const DEFAULT_REANNOUNCE_INTERVAL: Duration = Duration::from_secs(30 * 60);
pub const DEFAULT_ANNOUNCE_RETRY: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnounceOutcome {
    Accepted { reannounce_after: Duration },
    Refused { status: u16, retry_after: Duration },
}

pub fn encode_announcement(addresses: &[String]) -> String {
    let items: Vec<String> = addresses
        .iter()
        .map(|a| format!("\"{}\"", a.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    format!("{{\"addresses\":[{}]}}", items.join(","))
}

fn seconds_header(value: Option<&str>) -> Option<Duration> {
    value?.trim().parse::<u64>().ok().map(Duration::from_secs)
}

pub fn announce_on(
    server: &HttpsServer,
    client: &HttpsClient,
    identity: &DeviceIdentity,
    addresses: &[String],
    timeout: Duration,
) -> io::Result<AnnounceOutcome> {
    let body = encode_announcement(addresses);
    let response = https_request(
        server,
        client,
        "POST",
        &server.path,
        Some(&body),
        Some(identity),
        timeout,
    )?;
    Ok(match response.status {
        200..=299 => AnnounceOutcome::Accepted {
            reannounce_after: seconds_header(response.header("Reannounce-After"))
                .unwrap_or(DEFAULT_REANNOUNCE_INTERVAL),
        },
        status => AnnounceOutcome::Refused {
            status,
            retry_after: seconds_header(response.header("Retry-After"))
                .or_else(|| seconds_header(response.header("Reannounce-After")))
                .unwrap_or(DEFAULT_ANNOUNCE_RETRY),
        },
    })
}
