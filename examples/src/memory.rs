//! The module `memory`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Locks(pub std::collections::BTreeMap<super::lock::LockId, super::lock::LockRequest>);
protos::molded!(Locks ArchivedLocks std::collections::BTreeMap<super::lock::LockId, super::lock::LockRequest>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Memory {
    pub locks: Locks,
    pub next_id: NextId,
}
protos::sculpted!(Memory { locks next_id } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NextId(pub super::lock::LockId);
protos::wrapped!(NextId);
