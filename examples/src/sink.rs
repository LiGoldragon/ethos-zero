//! The module `sink`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Held(#[rkyv(omit_bounds)] pub std::vec::Vec<String>);
#[cfg(feature = "datom")]
protos::held!(Held std::vec::Vec<String>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Label(#[rkyv(omit_bounds)] pub String);
#[cfg(feature = "datom")]
protos::wrapped!(Label);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Sink {
    #[rkyv(omit_bounds)] pub label: Label,
    #[rkyv(omit_bounds)] pub held: Held,
}
#[cfg(feature = "datom")]
protos::sculpted!(Sink { label held } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum SinkError {
    Closed,
    Full,
}
#[cfg(feature = "datom")]
protos::variants!(SinkError { Closed Full } {});

pub trait Fillable: Summarizable {
    type Item: Summarizable;
    const CAPACITY: i64;
    fn push(&mut self, summarizable: impl Summarizable) -> Result<i64, SinkError>;
    fn take(&mut self, item: Self::Item);
    fn drain(&mut self) -> std::vec::Vec<String>;
    fn create() -> Self;
}

pub trait Summarizable {
    fn summarize(&self) -> String;
}

const _: () = {
    fn bears<T: Summarizable>() {}
    let _ = bears::<Sink>;
};

const _: () = {
    fn bears<T: Fillable>() {}
    let _ = bears::<Sink>;
};
