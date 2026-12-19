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
pub struct LaunchRequest {
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FlowId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Selection {
    All,
    Mine,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Pane {
    pub string: alloc::string::String,
    pub integer: i64,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Changed {
    Opened(Pane),
    Closed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Launch(LaunchRequest),
    Watch(Selection),
    Subscribe,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Launched(FlowId),
    Watched(signal::Frame<alloc::vec::Vec<Pane>, Changed>),
    Subscribed(signal::Frame<FlowId, Changed>),
    Refused(alloc::string::String),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Watched(signal::Stream<alloc::vec::Vec<Pane>, Changed>),
    Subscribed(signal::Stream<FlowId, Changed>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn launch(
        &self,
        launch_request: &LaunchRequest,
    ) -> core::result::Result<FlowId, Output>;
    fn watch(
        &self,
        selection: &Selection,
    ) -> core::result::Result<signal::Stream<alloc::vec::Vec<Pane>, Changed>, Output>;
    fn subscribe(&self) -> core::result::Result<signal::Stream<FlowId, Changed>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Launch(carried) => {
                Answer::Once(
                    nexus
                        .launch(carried)
                        .map_or_else(|refusal| refusal, Output::Launched),
                )
            }
            Input::Watch(carried) => {
                nexus.watch(carried).map_or_else(Answer::Once, Answer::Watched)
            }
            Input::Subscribe => {
                nexus.subscribe().map_or_else(Answer::Once, Answer::Subscribed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for LaunchRequest {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1084023077903508697i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FlowId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3493530989643709113i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Selection {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-861212499239929940i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Pane {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2218991072822420845i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Changed {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6484942705924137055i64),
        &[<Pane as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2515819453459721092i64),
        &[
            <LaunchRequest as ::signal::Contracted>::CONTRACT_DIGEST,
            <Selection as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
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
        ::signal::ContractDigest(3013629092043900359i64),
        &[
            <FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
            <Pane as ::signal::Contracted>::CONTRACT_DIGEST,
            <Changed as ::signal::Contracted>::CONTRACT_DIGEST,
            <FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
            <Changed as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
