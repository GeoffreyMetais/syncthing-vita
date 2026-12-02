use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use super::http::{https_request, json_string_array};
use crate::device_id::DeviceId;
use crate::tls::https::{HttpsClient, HttpsServer};

pub const DEFAULT_LOOKUP_SERVER: &str = concat!(
    "https://discovery-lookup.syncthing.net/v2/?noannounce&id=",
    "LYXKCHX-VI3NYZR-ALCJBHF-WMZYSPK-QG6QJA3-MPFYMSO-U56GTUK-NA2MIAW"
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeerEndpoint {
    Direct(SocketAddr),
    Relay {
        addr: SocketAddr,
        device_id: DeviceId,
    },
}

fn resolve_socket_addr(host_port: &str) -> Option<SocketAddr> {
    if let Ok(sock) = host_port.parse::<SocketAddr>() {
        return (!sock.ip().is_unspecified()).then_some(sock);
    }
    host_port
        .to_socket_addrs()
        .ok()?
        .find(|s| !s.ip().is_unspecified())
}

pub fn resolve_endpoint_uri(uri: &str) -> Option<PeerEndpoint> {
    if let Some(rest) = uri.strip_prefix("tcp://") {
        let host_port = rest.split(['/', '?']).next()?;
        let addr = resolve_socket_addr(host_port)?;
        return Some(PeerEndpoint::Direct(addr));
    }
    if let Some(rest) = uri.strip_prefix("relay://") {
        let (authority, query) = match rest.split_once('?') {
            Some((left, right)) => (left.trim_end_matches('/'), right),
            None => return None,
        };
        let addr = resolve_socket_addr(authority)?;
        let id_str = query.split('&').find_map(|kv| kv.strip_prefix("id="))?;
        let device_id = DeviceId::parse_user_id(id_str).ok()?;
        return Some(PeerEndpoint::Relay { addr, device_id });
    }
    None
}

pub fn parse_global_discovery_json(json: &str) -> Vec<String> {
    json_string_array(json, "addresses")
}

pub fn lookup_global_peer(device_id: DeviceId, timeout: Duration) -> io::Result<Vec<PeerEndpoint>> {
    let server = HttpsServer::parse(DEFAULT_LOOKUP_SERVER)
        .ok_or_else(|| io::Error::other("Invalid default lookup server"))?;
    lookup_peer_on(&server, &HttpsClient::default(), device_id, timeout)
}

pub fn lookup_peer_on(
    server: &HttpsServer,
    client: &HttpsClient,
    device_id: DeviceId,
    timeout: Duration,
) -> io::Result<Vec<PeerEndpoint>> {
    let base = server.path.split('?').next().unwrap_or("/");
    let path = format!("{base}?device={}", device_id.to_syncthing_string());
    let response = https_request(server, client, "GET", &path, None, None, timeout)?;
    if response.status == 404 {
        return Ok(Vec::new());
    }
    if response.status != 200 {
        return Err(io::Error::other(format!(
            "Global Discovery HTTP {}",
            response.status
        )));
    }

    let mut endpoints = Vec::new();
    for uri in parse_global_discovery_json(&response.body) {
        if let Some(ep) = resolve_endpoint_uri(&uri) {
            if !endpoints.contains(&ep) {
                endpoints.push(ep);
            }
        }
    }
    Ok(endpoints)
}
