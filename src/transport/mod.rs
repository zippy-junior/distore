use std::marker::PhantomData;
use std::any::type_name;

pub mod tcp;
pub mod udp;
pub mod handshake;

pub trait Transport {
    type Protocol;
    fn create() -> Self;
}

#[derive(Debug)]
pub struct TransportBuilder<T: Transport> {
    _protomarker: PhantomData<T>
}

impl <T: Transport> TransportBuilder<T> {
    pub fn new() -> T {
        T::create()
    }
}
