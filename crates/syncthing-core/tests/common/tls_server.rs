use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use syncthing_core::tls::verifier::{ObservedDeviceId, SyncthingClientVerifier};
use syncthing_core::{DeviceId, DeviceIdentity};

pub type ServerStream = StreamOwned<ServerConnection, TcpStream>;

const SERVER_IO_TIMEOUT: Duration = Duration::from_secs(10);

pub struct TlsTestServer<T> {
    pub port: u16,
    pub device_id: DeviceId,
    observed: ObservedDeviceId,
    handle: JoinHandle<T>,
}

impl<T> TlsTestServer<T> {
    pub fn join(self) -> (T, Option<DeviceId>) {
        let result = self.handle.join().expect("TLS test server panicked");
        let presented = *self.observed.lock().expect("observed device ID lock");
        (result, presented)
    }
}

pub fn test_identity(seed: u8) -> DeviceIdentity {
    DeviceIdentity::from_seed(&[seed; 32]).expect("test identity")
}

pub fn spawn_tls_server<T, F>(
    identity: DeviceIdentity,
    alpn: &[u8],
    require_client_cert: bool,
    exchange: F,
) -> TlsTestServer<T>
where
    F: FnOnce(&mut ServerStream) -> T + Send + 'static,
    T: Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    spawn_tls_server_on(listener, 0, identity, alpn, require_client_cert, exchange)
}

pub fn spawn_tls_server_on<T, F>(
    listener: TcpListener,
    dropped: usize,
    identity: DeviceIdentity,
    alpn: &[u8],
    require_client_cert: bool,
    exchange: F,
) -> TlsTestServer<T>
where
    F: FnOnce(&mut ServerStream) -> T + Send + 'static,
    T: Send + 'static,
{
    let device_id = identity.device_id;
    let port = listener.local_addr().expect("listener address").port();
    let observed: ObservedDeviceId = Arc::new(Mutex::new(None));

    let provider = Arc::new(syncthing_core::tls::crypto_provider());
    let builder = ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()
        .expect("TLS protocol versions");
    let builder = if require_client_cert {
        builder.with_client_cert_verifier(Arc::new(SyncthingClientVerifier::new(
            provider,
            Arc::clone(&observed),
        )))
    } else {
        builder.with_no_client_auth()
    };
    let mut config = builder
        .with_single_cert(
            vec![CertificateDer::from(identity.cert_der.clone())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(identity.key_pkcs8_der.clone())),
        )
        .expect("server certificate");
    config.alpn_protocols = vec![alpn.to_vec()];
    let config = Arc::new(config);

    let handle = std::thread::spawn(move || {
        for _ in 0..dropped {
            let _ = listener.accept();
        }
        let (tcp, _) = listener.accept().expect("accept client");
        tcp.set_read_timeout(Some(SERVER_IO_TIMEOUT))
            .expect("read timeout");
        tcp.set_write_timeout(Some(SERVER_IO_TIMEOUT))
            .expect("write timeout");
        let tls = ServerConnection::new(config).expect("server connection");
        let mut stream = StreamOwned::new(tls, tcp);
        exchange(&mut stream)
    });
    TlsTestServer {
        port,
        device_id,
        observed,
        handle,
    }
}

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub head: String,
    pub body: String,
}

impl HttpRequest {
    pub fn request_line(&self) -> &str {
        self.head.lines().next().unwrap_or("")
    }
}

pub fn try_read_http_request(stream: &mut ServerStream) -> io::Result<HttpRequest> {
    let mut raw = Vec::new();
    while !raw.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8; 1];
        if stream.read(&mut byte)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "client closed before the end of the request head",
            ));
        }
        raw.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&raw).into_owned();
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body)?;
    Ok(HttpRequest {
        head,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

pub fn write_http_response(
    stream: &mut ServerStream,
    status_line: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> io::Result<()> {
    let mut response = format!("HTTP/1.1 {status_line}\r\n");
    for (name, value) in headers {
        response.push_str(&format!("{name}: {value}\r\n"));
    }
    response.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    ));
    stream.write_all(response.as_bytes())?;
    stream.conn.send_close_notify();
    stream.flush()
}
