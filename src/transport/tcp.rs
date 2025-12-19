use std::{any::Any, collections::HashMap, fmt::Debug, io::{Read, Write}, net::{self, TcpStream}, sync::Mutex};

use crate::{peer::tcp::TcpPeer, transport::{Transport, handshake::{HandshakeHandler, NoOpHandshakeHandler, TcpHandshakeHandler}}};
use std::sync::Arc;

pub struct Tcp;

pub struct TcpTransport {
    listen_address: String,
    listener: Option<net::TcpListener>,
    handshake: Arc<dyn HandshakeHandler>,

    peers: Arc<Mutex<HashMap<net::SocketAddr, TcpPeer>>>
}

impl Debug for TcpTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TcpTransport")
        .field("listen_address", &self.listen_address)
        .field("listener", &self.listener.as_ref().map(|_| "TcpListener"))
        .field("handshake", &"HandshakeFn")
        .field("peers_count", &self.peers.lock().map(|p| p.len()).unwrap_or(0))
        .finish()
    }
}

impl Transport for TcpTransport {
    type Protocol = Tcp;

    fn create() -> Self {
        Self::default()
    }
}

impl Default for TcpTransport {
    fn default() -> Self {
        Self {
            listen_address: "127.0.0.1".to_string(),
            listener: None,
            handshake: Arc::new(NoOpHandshakeHandler {}),
            peers: Arc::new(Mutex::new(HashMap::new()))
        }
    }
}

impl TcpTransport {
    pub fn with_listen_address(mut self, listen_address: &str) -> Self {
        self.listen_address = listen_address.to_string();
        self
    }
    pub fn with_handshake(mut self, handshake_handler: Arc<dyn HandshakeHandler>) -> Self {
        self.handshake = handshake_handler;
        self
    }
    pub fn bind(mut self) -> std::io::Result<Self> {
        let listener = net::TcpListener::bind(&self.listen_address)?;
        self.listener = Some(listener);
        Ok(self)
    }
    pub fn listen_and_accept(self: &Arc<Self>) -> std::io::Result<()> {
        let listener = self.listener
        .as_ref()
        .ok_or_else(||
            std::io::Error::new(
            std::io::ErrorKind::Other, 
            "Listener not bound")
        )?;
        for stream in listener.incoming() {
            match stream {
                Ok(mut s) => {
                    let transport_clone = Arc::clone(self);
                    transport_clone.handshake.handle(&mut s)?;
                    std::thread::spawn(move || {
                        transport_clone.handle_conn(s);
                    });
                }
                Err(e) => {
                    continue;
                }
            }
        }
        Ok(())
    }
    fn handle_conn(self: &Arc<Self>, stream: TcpStream) {
        let peer = TcpPeer::new(stream, true)
        .start();
    }
}

#[cfg(test)]
mod test {
    // use crate::transport::{Transport, tcp::TcpTransport};

    // #[test]
    // fn test_tcp_transport_init_success() {
    //     // Random port initialization
    //     let bind_addr = "127.0.0.1:0"; 
    //     let tcp_tr = TcpTransport::new(bind_addr)
    //         .expect("Should create transport correctly");
        
    //     assert_eq!(tcp_tr.listen_address, bind_addr);
    // }

    // #[test]
    // fn test_tcp_transport_init_error() {
    //     // Random port initialization
    //     let bind_addr = "%$#erroraddr%$#"; 
    //     let tcp_tr = TcpTransport::new(bind_addr);
        
    //     assert!(tcp_tr.is_err());
    // }
}