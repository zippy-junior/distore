use std::{any::Any, collections::HashMap, fmt::Debug, io::{Read, Write}, net::{self, TcpStream}, sync::Mutex};

use crate::{encoding::decoder::Decoder, peer::tcp::TcpPeer, transport::{Transport, handshake::{HandshakeHandler, NoOpHandshakeHandler, TcpHandshakeHandler}}};
use std::sync::Arc;

pub struct Tcp;

pub struct TcpTransport {
    listen_address: String,
    listener: Option<net::TcpListener>,
    handshake: Arc<dyn HandshakeHandler>,
    // decoder: Arc<dyn Decoder>,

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
                Ok(s) => {
                    let transport_clone = Arc::clone(self);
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
    fn handle_conn(self: &Arc<Self>, stream: TcpStream) -> std::io::Result<()> {
        let stream_ref = Arc::new(stream);
        let peer = TcpPeer::new(stream_ref.clone(), true);
        let mut conn = Arc::as_ref(&stream_ref);
        // TODO Remove unwrap
        let peer_addr = peer.get_peer_addr().unwrap();
        if let Err(e) = self.handshake.handle(stream_ref.clone()) {
            println!("Error on handhake: {}", e);
            stream_ref.shutdown(net::Shutdown::Both).expect("shutdown call failed");
        }
        let mut buffer = [0; 5];
        // Keep reading until client disconnects
        loop {
            match conn.read(&mut buffer) {
                Ok(0) => {
                    // Connection closed by client
                    println!("Connection closed by {}", peer_addr);
                    return Ok(());
                }
                Ok(size) => {
                    println!("Received {} bytes from {}", size, peer_addr);
                    
                    // Echo back
                    if let Err(e) = conn.write_all(&buffer[..size]) {
                        eprintln!("Error writing to {}: {}", peer_addr, e);
                        return Err(e);
                    }
                }
                Err(e) => {
                    return Err(e);
                }
            }
        }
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