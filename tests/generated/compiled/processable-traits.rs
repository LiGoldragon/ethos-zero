#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
pub trait Processable<
    A: core::clone::Clone + core::marker::Send,
    B: super::Serializable,
> {
    fn process(&self) -> alloc::string::String;
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-1767111676351088409i64),
    &[super::DIGEST],
);
