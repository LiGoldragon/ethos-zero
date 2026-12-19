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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Record {
    pub string: alloc::string::String,
    pub integer: i64,
}
#[rustfmt::skip]
impl ::signal::Contracted for Record {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7779625537661063370i64),
        &[],
    );
}
