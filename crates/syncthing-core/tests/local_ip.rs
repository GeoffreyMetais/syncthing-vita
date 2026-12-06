use std::net::{SocketAddr, UdpSocket};

use syncthing_core::discovery::local_ip::{detect_local_ipv4, detect_local_ipv4_from};

#[test]
fn a_loopback_local_address_is_not_reported() {
    assert_eq!(detect_local_ipv4_from(&["127.0.0.1:80"]), None);
    assert_eq!(detect_local_ipv4_from(&[]), None);
}

#[test]
fn the_primary_address_is_found_when_the_host_has_a_route() {
    let routed = UdpSocket::bind("0.0.0.0:0")
        .and_then(|sock| {
            sock.connect("8.8.8.8:80")?;
            sock.local_addr()
        })
        .ok();
    let Some(SocketAddr::V4(local)) = routed else {
        eprintln!("no route to a public address: primary address test skipped");
        return;
    };
    if local.ip().is_loopback() || local.ip().is_unspecified() {
        return;
    }
    let detected = detect_local_ipv4().expect("a local address with a route");
    assert!(
        !detected.is_loopback() && !detected.is_unspecified(),
        "{detected}"
    );
}
