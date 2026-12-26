//! The module `registry`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct EnvironmentName(pub protos::Word);
protos::wrapped!(EnvironmentName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Manifest(pub std::collections::BTreeMap<EnvironmentName, Registry>);
protos::molded!(Manifest ArchivedManifest std::collections::BTreeMap<EnvironmentName, Registry>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct ModuleName(pub protos::Word);
protos::wrapped!(ModuleName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct ModulePath(pub String);
protos::wrapped!(ModulePath);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Registry(pub std::collections::BTreeMap<ModuleName, ModulePath>);
protos::molded!(Registry ArchivedRegistry std::collections::BTreeMap<ModuleName, ModulePath>);
