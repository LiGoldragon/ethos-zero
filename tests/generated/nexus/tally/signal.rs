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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Total(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Sum(alloc::vec::Vec<i64>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Summed(Total),
    Overflowed,
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn sum(
        &self,
        integer_vector: &alloc::vec::Vec<i64>,
    ) -> core::result::Result<Total, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Sum(carried) => {
                nexus.sum(carried).map_or_else(|refusal| refusal, Output::Summed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Total {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5844768706426246338i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5545960692517437832i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7020241480926891257i64),
        &[<Total as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
