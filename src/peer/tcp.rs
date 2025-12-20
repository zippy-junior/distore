use std::{io::{Read, Write}, net::{self, TcpStream}, sync::Arc};

pub struct Tcp;


#[derive(Debug)]
pub struct TcpPeer {
    conn: Arc<TcpStream>,
    outbound: bool
}

impl TcpPeer {
    pub fn new(conn: Arc<TcpStream>, outbound: bool) -> Self{
        Self {
            conn: conn,
            outbound: outbound
        }
    }
    pub fn get_peer_addr(&self) -> std::io::Result<String> {
        let peer_addr = self.conn.peer_addr()?.to_string();
        Ok(peer_addr)
    }
    pub fn start(&mut self) -> std::io::Result<()> {
        println!("Handling connection from: {}", self.get_peer_addr()?);
        Ok(())
    }
}

#[cfg(test)]
mod test {
    
}