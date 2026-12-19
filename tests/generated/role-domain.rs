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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash, datom_codec::OpenEnum)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Domain {
    System,
    Added(datom_codec::OpenEnumAdded<Domain, ()>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash, datom_codec::OpenEnum)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Role {
    Direction(Domain),
    Design(Domain),
    Code(Domain),
    Audit(Domain),
    Operation(Domain),
    Added(datom_codec::OpenEnumAdded<Role, Domain>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Model {
    Opus,
    Sol,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Faculty {
    pub role: Role,
    pub model: Model,
    pub domain_option: core::option::Option<Domain>,
}
#[rustfmt::skip]
impl ::signal::Contracted for Domain {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6263704939680467256i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Role {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8195783077680473491i64),
        &[<Domain as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Model {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3155365263417223710i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Faculty {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1866155424555438256i64),
        &[
            <Role as ::signal::Contracted>::CONTRACT_DIGEST,
            <Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <Domain as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
