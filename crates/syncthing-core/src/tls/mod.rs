pub mod client;
pub mod https;
pub mod polling;
pub mod provider;
pub mod proxy;
pub mod server;
pub mod verifier;

use std::io::{self, Read, Write};
use std::net::TcpStream;

use rustls::{ClientConnection, ServerConnection, StreamOwned};

pub use client::probe_bep_peer_device_id;
pub use provider::crypto_provider;
pub use server::{accept_bep_tls_stream, IncomingBepStream};

pub const BEP_ALPN: &[u8] = b"bep/1.0";

pub enum BepTlsStream {
    Client(StreamOwned<ClientConnection, TcpStream>),
    Server(StreamOwned<ServerConnection, TcpStream>),
}

impl BepTlsStream {
    pub fn get_mut(&mut self) -> &mut TcpStream {
        match self {
            Self::Client(s) => s.get_mut(),
            Self::Server(s) => s.get_mut(),
        }
    }

    pub fn get_ref(&self) -> &TcpStream {
        match self {
            Self::Client(s) => s.get_ref(),
            Self::Server(s) => s.get_ref(),
        }
    }

    pub fn is_server(&self) -> bool {
        matches!(self, Self::Server(_))
    }

    pub fn send_close_notify(&mut self) {
        match self {
            Self::Client(s) => {
                s.conn.send_close_notify();
                let _ = s.flush();
            }
            Self::Server(s) => {
                s.conn.send_close_notify();
                let _ = s.flush();
            }
        }
    }
}

impl Read for BepTlsStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Client(s) => s.read(buf),
            Self::Server(s) => s.read(buf),
        }
    }
}

impl Write for BepTlsStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Client(s) => s.write(buf),
            Self::Server(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Client(s) => s.flush(),
            Self::Server(s) => s.flush(),
        }
    }
}
