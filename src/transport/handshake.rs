use std::{any::Any, fmt::Debug, net::TcpStream, sync::Arc};

pub trait HandshakeHandler: Send + Sync + Debug {
    fn handle(&self, connection: Arc<dyn Any>) -> Result<(), std::io::Error>;
}

#[derive(Debug)]
pub struct NoOpHandshakeHandler {}
#[derive(Debug)]
pub struct FailHandshakeHandler {}

#[derive(Debug)]
pub struct TcpHandshakeHandler {}

impl HandshakeHandler for NoOpHandshakeHandler {
    fn handle(&self, connection: Arc<dyn Any>) -> Result<(), std::io::Error> {
        Ok(())
    }
}

impl HandshakeHandler for FailHandshakeHandler {
    fn handle(&self, connection: Arc<dyn Any>) -> Result<(), std::io::Error> {
        Err(std::io::Error::new(
        std::io::ErrorKind::Other, 
        "Error on handshake")
    )
    }
}

impl HandshakeHandler for TcpHandshakeHandler {
    fn handle(&self, connection: Arc<dyn Any>) -> Result<(), std::io::Error> {
        println!("{:?}", connection);
        Ok(())
    }
}