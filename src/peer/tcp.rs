use std::{io::{Read, Write}, net::{self, TcpStream}};

pub struct Tcp;


#[derive(Debug)]
pub struct TcpPeer {
    conn: TcpStream,
    outbound: bool
}

impl TcpPeer {
    pub fn new(conn: TcpStream, outbound: bool) -> Self{
        Self {
            conn: conn,
            outbound: outbound
        }
    }
    pub fn start(&mut self) -> std::io::Result<()> {
        let peer_addr = match self.conn.peer_addr() {
            Ok(addr) => addr.to_string(),
            Err(_) => "unknown".to_string(),
        };

        println!("Handling connection from: {}", peer_addr);
        
        // Echo back data to keep connection alive
        let mut buffer = [0; 1024];
        
        // Keep reading until client disconnects
        loop {
            match self.conn.read(&mut buffer) {
                Ok(0) => {
                    // Connection closed by client
                    println!("Connection closed by {}", peer_addr);
                    return Ok(());
                }
                Ok(size) => {
                    println!("Received {} bytes from {}", size, peer_addr);
                    
                    // Echo back
                    if let Err(e) = self.conn.write_all(&buffer[..size]) {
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
    
}