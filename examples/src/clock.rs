//! The module `clock`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Label(pub String);
protos::wrapped!(Label);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Milliseconds(pub i64);
protos::wrapped!(Milliseconds);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Timer {
    pub milliseconds: Milliseconds,
    pub label: Label,
}
protos::sculpted!(Timer { milliseconds label } {});

pub trait Elapsing {
    fn remaining(&self) -> Milliseconds;
    fn spend(&mut self, milliseconds: Milliseconds) -> bool;
    fn follow(&mut self, elapsing: impl Elapsing);
    fn started(timer: Timer) -> Self where Self: Sized;
}

const _: () = {
    fn bears<T: Elapsing>() {}
    let _ = bears::<Timer>;
};
