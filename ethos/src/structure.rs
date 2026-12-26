//! The module `structure`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Applied {
    #[rkyv(omit_bounds)] pub structure_box: Box<Structure>,
    #[rkyv(omit_bounds)] pub structure_vector: std::vec::Vec<Structure>,
}
#[cfg(feature = "datom")]
protos::sculpted!(Applied { structure_box structure_vector } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Chiseled(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Chiseled std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Coloned {
    #[rkyv(omit_bounds)] pub structure_box_1: Box<Structure>,
    #[rkyv(omit_bounds)] pub structure_box_2: Box<Structure>,
}
#[cfg(feature = "datom")]
protos::sculpted!(Coloned { structure_box_1 structure_box_2 } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Directional(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Directional std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Discreet(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Discreet std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Exclaimed {
    #[rkyv(omit_bounds)] pub structure_box_1: Box<Structure>,
    #[rkyv(omit_bounds)] pub structure_box_2: Box<Structure>,
}
#[cfg(feature = "datom")]
protos::sculpted!(Exclaimed { structure_box_1 structure_box_2 } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Feathered(#[rkyv(omit_bounds)] pub String);
#[cfg(feature = "datom")]
protos::wrapped!(Feathered);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Fluted(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Fluted std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Molded(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Molded std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Named {
    #[rkyv(omit_bounds)] pub structure_box_1: Box<Structure>,
    #[rkyv(omit_bounds)] pub structure_box_2: Box<Structure>,
}
#[cfg(feature = "datom")]
protos::sculpted!(Named { structure_box_1 structure_box_2 } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Pillared(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Pillared std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Rimmed(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Rimmed std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Sculpted(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Sculpted std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Serial(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Serial std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Shielded(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Shielded std::vec::Vec<Structure>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Structure {
    Name(#[rkyv(omit_bounds)] protos::Name),
    Word(#[rkyv(omit_bounds)] protos::Word),
    Feathered(#[rkyv(omit_bounds)] Feathered),
    Named(#[rkyv(omit_bounds)] Named),
    Exclaimed(#[rkyv(omit_bounds)] Exclaimed),
    Coloned(#[rkyv(omit_bounds)] Coloned),
    Applied(#[rkyv(omit_bounds)] Applied),
    Sculpted(#[rkyv(omit_bounds)] Sculpted),
    Serial(#[rkyv(omit_bounds)] Serial),
    Pillared(#[rkyv(omit_bounds)] Pillared),
    Molded(#[rkyv(omit_bounds)] Molded),
    Supple(#[rkyv(omit_bounds)] Supple),
    Rimmed(#[rkyv(omit_bounds)] Rimmed),
    Chiseled(#[rkyv(omit_bounds)] Chiseled),
    Fluted(#[rkyv(omit_bounds)] Fluted),
    Discreet(#[rkyv(omit_bounds)] Discreet),
    Shielded(#[rkyv(omit_bounds)] Shielded),
    Directional(#[rkyv(omit_bounds)] Directional),
}
#[cfg(feature = "datom")]
protos::variants!(Structure {} { Name Word Feathered Named Exclaimed Coloned Applied Sculpted Serial Pillared Molded Supple Rimmed Chiseled Fluted Discreet Shielded Directional });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Supple(#[rkyv(omit_bounds)] pub std::vec::Vec<Structure>);
#[cfg(feature = "datom")]
protos::held!(Supple std::vec::Vec<Structure>);
