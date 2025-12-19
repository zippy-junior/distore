use std::{net};

use crate::transport::{Transport};

pub struct Udp;

#[derive(Debug)]
pub struct UdpTransport {
    listen_address: String,
    listener: Option<net::UdpSocket>,
}

impl Transport for UdpTransport {
    type Protocol = Udp;

    fn create() -> Self {
        Self::default()
    }
}

impl Default for UdpTransport {
    fn default() -> Self {
        Self {
            listen_address: "127.0.0.1".to_string(),
            listener: None,
        }
    }
}