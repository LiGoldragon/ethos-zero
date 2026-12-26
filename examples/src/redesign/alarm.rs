//! The module `alarm`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Event {
    Timer(super::clock::Timer),
    Snooze(super::clock::Snooze),
    Stopped,
}
protos::variants!(Event { Stopped } { Timer Snooze });
