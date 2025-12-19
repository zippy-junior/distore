pub mod transport;
pub mod peer;
use std::sync::Arc;

use transport::tcp::TcpTransport;

use crate::transport::{TransportBuilder, handshake::TcpHandshakeHandler, udp::UdpTransport};

fn main() {
    let test = Arc::new(TransportBuilder::<TcpTransport>::new()
        .with_listen_address("127.0.0.1:8000")
        .bind()
        .unwrap()
        .with_handshake(Arc::new(TcpHandshakeHandler {})));
    _ = test.listen_and_accept();
}
