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
pub enum State {
    Running,
    Ended,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Flow {
    pub flow_id: flow::FlowId,
    pub voice: flow::Voice,
    pub state: State,
    pub event_vector: alloc::vec::Vec<flow::Event>,
}
#[rustfmt::skip]
impl ::signal::Contracted for Flow {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3305095668120020460i64),
        &[
            <::flow::FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::flow::Voice as ::signal::Contracted>::CONTRACT_DIGEST,
            <State as ::signal::Contracted>::CONTRACT_DIGEST,
            <::flow::Event as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for State {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6663031663728511870i64),
        &[],
    );
}
