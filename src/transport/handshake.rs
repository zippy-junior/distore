use std::{any::Any, fmt::Debug, net::TcpStream, sync::Arc};

pub trait HandshakeHandler: Send + Sync + Debug {
    fn handle(&self, connection: &mut dyn Any) -> Result<(),Box<dyn std::error::Error>>;
}

#[derive(Debug)]
pub struct NoOpHandshakeHandler {}
#[derive(Debug)]
pub struct TcpHandshakeHandler {}

impl HandshakeHandler for NoOpHandshakeHandler {
    fn handle(&self, connection: &mut dyn Any) -> Result<(),Box<dyn std::error::Error>> {
        Ok(())
    }
}

impl HandshakeHandler for TcpHandshakeHandler {
    fn handle(&self, connection: &mut dyn Any) -> Result<(),Box<dyn std::error::Error>> {
        println!("{:?}", connection);
        Ok(())
    }
}