//! The module `problem`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Arity {
    pub wanted: Wanted,
    pub found: Found,
}
protos::sculpted!(Arity { wanted found } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Expected(pub String);
protos::wrapped!(Expected);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Feathers(pub String);
protos::wrapped!(Feathers);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Found(pub i64);
protos::wrapped!(Found);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Problem {
    Missing,
    Several,
    Unclosed(Unclosed),
    Unexpected(Unexpected),
    Expected(Expected),
    Arity(Arity),
    Unknown(Unknown),
    Twice(Twice),
    Feathers(Feathers),
}
protos::variants!(Problem { Missing Several } { Unclosed Unexpected Expected Arity Unknown Twice Feathers });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Twice(pub String);
protos::wrapped!(Twice);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Unclosed(pub String);
protos::wrapped!(Unclosed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Unexpected(pub String);
protos::wrapped!(Unexpected);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Unknown(pub String);
protos::wrapped!(Unknown);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Wanted(pub i64);
protos::wrapped!(Wanted);
