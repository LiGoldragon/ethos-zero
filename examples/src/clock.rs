//! The module `clock`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Label(#[rkyv(omit_bounds)] pub String);
#[cfg(feature = "datom")]
protos::wrapped!(Label);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Milliseconds(#[rkyv(omit_bounds)] pub i64);
#[cfg(feature = "datom")]
protos::wrapped!(Milliseconds);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Timer {
    #[rkyv(omit_bounds)] pub milliseconds: Milliseconds,
    #[rkyv(omit_bounds)] pub label: Label,
}
#[cfg(feature = "datom")]
protos::sculpted!(Timer { milliseconds label } {});

pub trait Elapsing {
    fn remaining(&self) -> Milliseconds;
    fn spend(&mut self, milliseconds: Milliseconds) -> bool;
    fn follow(&mut self, elapsing: impl Elapsing);
    fn started(timer: Timer) -> Self;
}

const _: () = {
    fn bears<T: Elapsing>() {}
    let _ = bears::<Timer>;
};
