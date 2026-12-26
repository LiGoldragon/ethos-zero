//! The module `alarm`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Event {
    Timer(#[rkyv(omit_bounds)] super::clock::Timer),
    Snooze(#[rkyv(omit_bounds)] super::clock::Snooze),
    Stopped,
}
#[cfg(feature = "datom")]
protos::variants!(Event { Stopped } { Timer Snooze });
