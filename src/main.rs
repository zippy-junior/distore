pub mod transport;
pub mod peer;
pub mod encoding;
use std::sync::Arc;

use transport::tcp::TcpTransport;

use crate::transport::{TransportBuilder, handshake::{FailHandshakeHandler, NoOpHandshakeHandler, TcpHandshakeHandler}, udp::UdpTransport};

fn main() {
    let test = Arc::new(TransportBuilder::<TcpTransport>::new()
        .with_listen_address("127.0.0.1:8000")
        .bind()
        .unwrap()
        .with_handshake(Arc::new(NoOpHandshakeHandler {})));
    _ = test.listen_and_accept();
}
