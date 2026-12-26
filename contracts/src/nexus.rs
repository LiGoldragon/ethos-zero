//! The module `nexus`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Rejection {
    Unadmitted,
    Undecodable,
}
protos::variants!(Rejection { Unadmitted Undecodable } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Unobserved {
    Unsubmitted,
    Rejection(Rejection),
    Unanswered,
}
protos::variants!(Unobserved { Unsubmitted Unanswered } { Rejection });
