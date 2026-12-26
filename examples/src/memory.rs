//! The module `memory`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq))]
pub struct Locks(#[rkyv(omit_bounds)] pub std::collections::BTreeMap<super::lock::LockId, super::lock::LockRequest>);
impl std::cmp::PartialOrd for ArchivedLocks {
    fn partial_cmp(&self, other: &Self) -> std::option::Option<std::cmp::Ordering> {
        std::option::Option::Some(self.cmp(other))
    }
}
impl std::cmp::Ord for ArchivedLocks {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.iter().cmp(other.0.iter())
    }
}
#[cfg(feature = "datom")]
protos::held!(Locks std::collections::BTreeMap<super::lock::LockId, super::lock::LockRequest>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Memory {
    #[rkyv(omit_bounds)] pub locks: Locks,
    #[rkyv(omit_bounds)] pub next_id: NextId,
}
#[cfg(feature = "datom")]
protos::sculpted!(Memory { locks next_id } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NextId(#[rkyv(omit_bounds)] pub super::lock::LockId);
#[cfg(feature = "datom")]
protos::wrapped!(NextId);
