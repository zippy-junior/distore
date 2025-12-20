use std::{io::{Read, Write}};
use std::fmt::Debug;

pub trait Decoder: Send + Sync + Debug {
    fn decode(&self, r: dyn Read, buf: &mut String) -> Result<(),Box<dyn std::error::Error>>;
}

#[derive(Debug)]
pub struct StandardDecoder;

// impl Decoder for StandardDecoder {
//     fn decode(&self, r: dyn Read, buf: &mut String) -> Result<(),Box<dyn std::error::Error>> {
//         Ok(())
//     }
// }