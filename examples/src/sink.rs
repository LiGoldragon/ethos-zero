//! The module `sink`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Held(pub Vec<String>);
protos::held!(Held Vec<String>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Label(pub String);
protos::wrapped!(Label);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Sink {
    pub label: Label,
    pub held: Held,
}
protos::sculpted!(Sink { label held } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum SinkError {
    Closed,
    Full,
}
protos::variants!(SinkError { Closed Full } {});

pub trait Fillable: Summarizable {
    type Item: Summarizable;
    const CAPACITY: i64;
    fn push(&mut self, summarizable: impl Summarizable) -> Result<i64, SinkError>;
    fn take(&mut self, item: Self::Item);
    fn drain(&mut self) -> Vec<String>;
    fn create() -> Self where Self: Sized;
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
