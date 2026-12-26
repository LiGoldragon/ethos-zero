//! The module `prelude`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Attribute(pub String);
protos::wrapped!(Attribute);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Attributes(pub Vec<Attribute>);
protos::held!(Attributes Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Keyword(pub protos::Word);
protos::wrapped!(Keyword);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Keywords(pub Vec<Keyword>);
protos::held!(Keywords Vec<Keyword>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct MapPath(pub RustPath);
protos::wrapped!(MapPath);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct OptionName(pub protos::Name);
protos::wrapped!(OptionName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct OrderAttributes(pub Vec<Attribute>);
protos::held!(OrderAttributes Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct OwnLibrary(pub super::runtime::Library);
protos::wrapped!(OwnLibrary);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Prelude {
    pub library: super::runtime::Library,
    pub scope: Scope,
    pub vector: Vector,
    pub map_path: MapPath,
    pub option_name: OptionName,
    pub own_library: OwnLibrary,
    pub shape_words: ShapeWords,
    pub attributes: Attributes,
    pub order_attributes: OrderAttributes,
    pub recursive_attributes: RecursiveAttributes,
    pub recursive_field_attributes: RecursiveFieldAttributes,
    pub keywords: Keywords,
}
protos::sculpted!(Prelude { library scope vector map_path option_name own_library shape_words attributes order_attributes recursive_attributes recursive_field_attributes keywords } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct RecursiveAttributes(pub Vec<Attribute>);
protos::held!(RecursiveAttributes Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct RecursiveFieldAttributes(pub Vec<Attribute>);
protos::held!(RecursiveFieldAttributes Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct RustPath(pub String);
protos::wrapped!(RustPath);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Scope(pub std::collections::BTreeMap<protos::Name, RustPath>);
protos::molded!(Scope ArchivedScope std::collections::BTreeMap<protos::Name, RustPath>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct ShapeWords(pub std::collections::BTreeMap<protos::Name, super::runtime::Shape>);
protos::molded!(ShapeWords ArchivedShapeWords std::collections::BTreeMap<protos::Name, super::runtime::Shape>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Vector {
    pub name: protos::Name,
    pub rust_path: RustPath,
}
protos::sculpted!(Vector { name rust_path } {  });
