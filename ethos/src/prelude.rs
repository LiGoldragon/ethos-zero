//! The module `prelude`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ArchiveAttributes(#[rkyv(omit_bounds)] pub std::vec::Vec<Attribute>);
#[cfg(feature = "datom")]
protos::held!(ArchiveAttributes std::vec::Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Attribute(#[rkyv(omit_bounds)] pub String);
#[cfg(feature = "datom")]
protos::wrapped!(Attribute);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Attributes(#[rkyv(omit_bounds)] pub std::vec::Vec<Attribute>);
#[cfg(feature = "datom")]
protos::held!(Attributes std::vec::Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FieldAttributes(#[rkyv(omit_bounds)] pub std::vec::Vec<Attribute>);
#[cfg(feature = "datom")]
protos::held!(FieldAttributes std::vec::Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Keyword(#[rkyv(omit_bounds)] pub protos::Word);
#[cfg(feature = "datom")]
protos::wrapped!(Keyword);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Keywords(#[rkyv(omit_bounds)] pub std::vec::Vec<Keyword>);
#[cfg(feature = "datom")]
protos::held!(Keywords std::vec::Vec<Keyword>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct MapArchiveAttributes(#[rkyv(omit_bounds)] pub std::vec::Vec<Attribute>);
#[cfg(feature = "datom")]
protos::held!(MapArchiveAttributes std::vec::Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct MapPath(#[rkyv(omit_bounds)] pub RustPath);
#[cfg(feature = "datom")]
protos::wrapped!(MapPath);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct OptionName(#[rkyv(omit_bounds)] pub protos::Name);
#[cfg(feature = "datom")]
protos::wrapped!(OptionName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct OwnLibrary(#[rkyv(omit_bounds)] pub super::runtime::Library);
#[cfg(feature = "datom")]
protos::wrapped!(OwnLibrary);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Prelude {
    #[rkyv(omit_bounds)] pub library: super::runtime::Library,
    #[rkyv(omit_bounds)] pub scope: Scope,
    #[rkyv(omit_bounds)] pub vector: Vector,
    #[rkyv(omit_bounds)] pub map_path: MapPath,
    #[rkyv(omit_bounds)] pub option_name: OptionName,
    #[rkyv(omit_bounds)] pub own_library: OwnLibrary,
    #[rkyv(omit_bounds)] pub shape_words: ShapeWords,
    #[rkyv(omit_bounds)] pub attributes: Attributes,
    #[rkyv(omit_bounds)] pub archive_attributes: ArchiveAttributes,
    #[rkyv(omit_bounds)] pub map_archive_attributes: MapArchiveAttributes,
    #[rkyv(omit_bounds)] pub field_attributes: FieldAttributes,
    #[rkyv(omit_bounds)] pub text_attributes: TextAttributes,
    #[rkyv(omit_bounds)] pub keywords: Keywords,
}
#[cfg(feature = "datom")]
protos::sculpted!(Prelude { library scope vector map_path option_name own_library shape_words attributes archive_attributes map_archive_attributes field_attributes text_attributes keywords } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RustPath(#[rkyv(omit_bounds)] pub String);
#[cfg(feature = "datom")]
protos::wrapped!(RustPath);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq))]
pub struct Scope(#[rkyv(omit_bounds)] pub std::collections::BTreeMap<protos::Name, RustPath>);
impl std::cmp::PartialOrd for ArchivedScope {
    fn partial_cmp(&self, other: &Self) -> std::option::Option<std::cmp::Ordering> {
        std::option::Option::Some(self.cmp(other))
    }
}
impl std::cmp::Ord for ArchivedScope {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.iter().cmp(other.0.iter())
    }
}
#[cfg(feature = "datom")]
protos::held!(Scope std::collections::BTreeMap<protos::Name, RustPath>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq))]
pub struct ShapeWords(#[rkyv(omit_bounds)] pub std::collections::BTreeMap<protos::Name, super::runtime::Shape>);
impl std::cmp::PartialOrd for ArchivedShapeWords {
    fn partial_cmp(&self, other: &Self) -> std::option::Option<std::cmp::Ordering> {
        std::option::Option::Some(self.cmp(other))
    }
}
impl std::cmp::Ord for ArchivedShapeWords {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.iter().cmp(other.0.iter())
    }
}
#[cfg(feature = "datom")]
protos::held!(ShapeWords std::collections::BTreeMap<protos::Name, super::runtime::Shape>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TextAttributes(#[rkyv(omit_bounds)] pub std::vec::Vec<Attribute>);
#[cfg(feature = "datom")]
protos::held!(TextAttributes std::vec::Vec<Attribute>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Vector {
    #[rkyv(omit_bounds)] pub name: protos::Name,
    #[rkyv(omit_bounds)] pub rust_path: RustPath,
}
#[cfg(feature = "datom")]
protos::sculpted!(Vector { name rust_path } {});
