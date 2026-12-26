//! The module `runtime`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Arguments(#[rkyv(omit_bounds)]pub Vec<Reference>);
protos::held!(Arguments Vec<Reference>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct AssociatedType {
    pub name: protos::Name,
    pub bounds: Bounds,
}
protos::sculpted!(AssociatedType { name bounds } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct AssociatedTypes(pub Vec<AssociatedType>);
protos::held!(AssociatedTypes Vec<AssociatedType>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Bearer(pub Identity);
protos::wrapped!(Bearer);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Bearing(pub Reference);
protos::wrapped!(Bearing);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Bounds(pub Vec<Reference>);
protos::held!(Bounds Vec<Reference>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Capabilities(pub Vec<Capability>);
protos::held!(Capabilities Vec<Capability>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Capability {
    pub word: protos::Word,
    pub receiver: Receiver,
    pub inputs: Inputs,
    pub passed_option: Option<Passed>,
}
protos::sculpted!(Capability { word receiver inputs } { passed_option });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Constant {
    pub name: protos::Name,
    pub reference: Reference,
}
protos::sculpted!(Constant { name reference } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Constants(pub Vec<Constant>);
protos::held!(Constants Vec<Constant>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Definition {
    Newtype(Newtype),
    Struct(Struct),
    Enum(Enum),
    Structural(Structural),
    Vector(Vector),
    Map(Map),
    Trait(Trait),
}
protos::variants!(Definition {  } { Newtype Struct Enum Structural Vector Map Trait });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Definitions(pub Vec<Definition>);
protos::held!(Definitions Vec<Definition>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Enum {
    pub identity: Identity,
    pub variants: Variants,
}
protos::sculpted!(Enum { identity variants } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Fields(pub Vec<Reference>);
protos::held!(Fields Vec<Reference>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Identity {
    pub library: Library,
    pub name: protos::Name,
}
protos::sculpted!(Identity { library name } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Implementation {
    pub bearer: Bearer,
    pub reference: Reference,
}
protos::sculpted!(Implementation { bearer reference } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Implementations(pub Vec<Implementation>);
protos::held!(Implementations Vec<Implementation>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Inputs(pub Vec<Passed>);
protos::held!(Inputs Vec<Passed>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Key(pub Reference);
protos::wrapped!(Key);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Library(pub protos::Word);
protos::wrapped!(Library);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Map {
    pub identity: Identity,
    pub key: Key,
    pub value: Value,
}
protos::sculpted!(Map { identity key value } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Module {
    pub library: Library,
    pub definitions: Definitions,
    pub implementations: Implementations,
}
protos::sculpted!(Module { library definitions implementations } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Newtype {
    pub identity: Identity,
    pub reference: Reference,
}
protos::sculpted!(Newtype { identity reference } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Optional(pub Vec<Reference>);
protos::held!(Optional Vec<Reference>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Passed {
    Typed(Typed),
    Bearing(Bearing),
}
protos::variants!(Passed {  } { Typed Bearing });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Receiver {
    Shared,
    Mutable,
    Selfless,
}
protos::variants!(Receiver { Shared Mutable Selfless } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Reference {
#[rkyv(omit_bounds)]
    pub library: Library,
#[rkyv(omit_bounds)]
    pub name: protos::Name,
#[rkyv(omit_bounds)]
    pub arguments_option: Option<Arguments>,
}
protos::sculpted!(Reference { library name } { arguments_option });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Shape {
    BareName,
    BareWord,
    Named,
    Exclaimed,
    Coloned,
    Applied,
    Feathered,
    Sculpted,
    Serial,
    Pillared,
    Molded,
    Supple,
    Rimmed,
    Chiseled,
    Fluted,
    Discreet,
    Shielded,
    Directional,
}
protos::variants!(Shape { BareName BareWord Named Exclaimed Coloned Applied Feathered Sculpted Serial Pillared Molded Supple Rimmed Chiseled Fluted Discreet Shielded Directional } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct ShapedVariant {
    pub shape: Shape,
    pub name: protos::Name,
    pub reference: Reference,
}
protos::sculpted!(ShapedVariant { shape name reference } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct ShapedVariants(pub Vec<ShapedVariant>);
protos::held!(ShapedVariants Vec<ShapedVariant>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Struct {
    pub identity: Identity,
    pub fields: Fields,
    pub optional: Optional,
}
protos::sculpted!(Struct { identity fields optional } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Structural {
    pub identity: Identity,
    pub shaped_variants: ShapedVariants,
}
protos::sculpted!(Structural { identity shaped_variants } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Supertraits(pub Vec<Reference>);
protos::held!(Supertraits Vec<Reference>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Trait {
    pub identity: Identity,
    pub supertraits: Supertraits,
    pub associated_types: AssociatedTypes,
    pub constants: Constants,
    pub capabilities: Capabilities,
}
protos::sculpted!(Trait { identity supertraits associated_types constants capabilities } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Typed(pub Reference);
protos::wrapped!(Typed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Value(pub Reference);
protos::wrapped!(Value);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Variant {
    pub name: protos::Name,
    pub reference_option: Option<Reference>,
}
protos::sculpted!(Variant { name } { reference_option });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Variants(pub Vec<Variant>);
protos::held!(Variants Vec<Variant>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Vector {
    pub identity: Identity,
    pub reference: Reference,
}
protos::sculpted!(Vector { identity reference } {  });
