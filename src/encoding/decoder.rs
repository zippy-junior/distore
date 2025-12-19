use std::{io::{Read, Write}};

pub trait Decode {
    fn decode(r: dyn Read) -> Result<(),Box<dyn std::error::Error>>;
}