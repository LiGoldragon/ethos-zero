//! The module `syntax`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Applied {
#[rkyv(omit_bounds)]
    pub name: protos::Name,
#[rkyv(omit_bounds)]
    pub given: Given,
}
protos::sculpted!(Applied { name given } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum AssociatedType {
    Name(protos::Name),
    Applied(Applied),
}
protos::structural!(AssociatedType { BareName Name Applied Applied });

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
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub enum Body {
    StructBody(#[rkyv(omit_bounds)]StructBody),
    EnumBody(#[rkyv(omit_bounds)]EnumBody),
    VectorBody(#[rkyv(omit_bounds)]VectorBody),
    MapBody(#[rkyv(omit_bounds)]MapBody),
    StructuralBody(#[rkyv(omit_bounds)]StructuralBody),
    Newtype(#[rkyv(omit_bounds)]Newtype),
    Applied(#[rkyv(omit_bounds)]Applied),
}
protos::structural!(Body { Sculpted StructBody Serial EnumBody Pillared VectorBody Molded MapBody Chiseled StructuralBody BareName Newtype Applied Applied });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Borne(pub Vec<Place>);
protos::held!(Borne Vec<Place>);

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
pub enum Capability {
    Shared(Shared),
    Mutable(Mutable),
    Selfless(Selfless),
}
protos::structural!(Capability { Named Shared Exclaimed Mutable Coloned Selfless });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Chiseled {
}
protos::sculpted!(Chiseled {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Constant {
    NamedConstant(NamedConstant),
}
protos::structural!(Constant { Named NamedConstant });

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
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Definition {
#[rkyv(omit_bounds)]
    pub name: protos::Name,
#[rkyv(omit_bounds)]
    pub body_box: Box<Body>,
}
protos::sculpted!(Definition { name body_box } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Directional {
}
protos::sculpted!(Directional {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Discreet {
}
protos::sculpted!(Discreet {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Element(#[rkyv(omit_bounds)]pub Box<Place>);
protos::wrapped!(Element);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Emission {
    pub imports: Imports,
    pub emissions: Emissions,
    pub outcomes: Outcomes,
    pub types: Types,
}
protos::sculpted!(Emission { imports emissions outcomes types } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Emissions(pub EnumBody);
protos::wrapped!(Emissions);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct EnumBody(#[rkyv(omit_bounds)]pub Vec<Variant>);
protos::held!(EnumBody Vec<Variant>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Exchange {
    pub inputs: Inputs,
    pub r#yield: Yield,
}
protos::sculpted!(Exchange { inputs r#yield } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum File {
    Imports(Imports),
    Types(Types),
    Traits(Traits),
    Implementations(Implementations),
    Library(Library),
    Signal(Signal),
    Matrix(Matrix),
    Emission(Emission),
}
protos::variants!(File {  } { Imports Types Traits Implementations Library Signal Matrix Emission });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Fluted {
}
protos::sculpted!(Fluted {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub enum Given {
    Places(#[rkyv(omit_bounds)]Places),
}
protos::structural!(Given { Directional Places });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Implementations(pub std::collections::BTreeMap<protos::Name, Borne>);
protos::molded!(Implementations ArchivedImplementations std::collections::BTreeMap<protos::Name, Borne>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Import {
    Whole(Whole),
    Names(Names),
}
protos::structural!(Import { BareName Whole Serial Names });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Imports(pub std::collections::BTreeMap<protos::Word, Import>);
protos::molded!(Imports ArchivedImports std::collections::BTreeMap<protos::Word, Import>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Input(pub EnumBody);
protos::wrapped!(Input);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Inputs(pub Vec<Place>);
protos::held!(Inputs Vec<Place>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Key(#[rkyv(omit_bounds)]pub Box<Place>);
protos::wrapped!(Key);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Library {
    pub imports: Imports,
    pub types: Types,
    pub traits: Traits,
    pub implementations: Implementations,
}
protos::sculpted!(Library { imports types traits implementations } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct MapBody {
#[rkyv(omit_bounds)]
    pub key: Key,
#[rkyv(omit_bounds)]
    pub value: Value,
}
protos::sculpted!(MapBody { key value } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Matrix {
    pub imports: Imports,
    pub types: Types,
}
protos::sculpted!(Matrix { imports types } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Molded {
}
protos::sculpted!(Molded {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Mutable {
    pub word: protos::Word,
    pub signature: Signature,
}
protos::sculpted!(Mutable { word signature } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct NamedConstant {
    pub name: protos::Name,
    pub place: Place,
}
protos::sculpted!(NamedConstant { name place } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Names(pub Vec<protos::Name>);
protos::held!(Names Vec<protos::Name>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Newtype(pub protos::Name);
protos::wrapped!(Newtype);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Outcomes(pub EnumBody);
protos::wrapped!(Outcomes);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Output(pub EnumBody);
protos::wrapped!(Output);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Pillared {
}
protos::sculpted!(Pillared {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub enum Place {
    Name(#[rkyv(omit_bounds)]protos::Name),
    Definition(#[rkyv(omit_bounds)]Definition),
    Applied(#[rkyv(omit_bounds)]Applied),
    VectorBody(#[rkyv(omit_bounds)]VectorBody),
}
protos::structural!(Place { BareName Name Named Definition Applied Applied Pillared VectorBody });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Places(#[rkyv(omit_bounds)]pub Vec<Place>);
protos::held!(Places Vec<Place>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Rimmed {
}
protos::sculpted!(Rimmed {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Sculpted {
}
protos::sculpted!(Sculpted {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Selfless {
    pub word: protos::Word,
    pub signature: Signature,
}
protos::sculpted!(Selfless { word signature } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Serial {
}
protos::sculpted!(Serial {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Shape {
    Name(protos::Name),
    Sculpted(Sculpted),
    Serial(Serial),
    Pillared(Pillared),
    Molded(Molded),
    Supple(Supple),
    Rimmed(Rimmed),
    Chiseled(Chiseled),
    Fluted(Fluted),
    Discreet(Discreet),
    Shielded(Shielded),
    Directional(Directional),
}
protos::structural!(Shape { BareName Name Sculpted Sculpted Serial Serial Pillared Pillared Molded Molded Supple Supple Rimmed Rimmed Chiseled Chiseled Fluted Fluted Discreet Discreet Shielded Shielded Directional Directional });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Shaped {
#[rkyv(omit_bounds)]
    pub shape: Shape,
#[rkyv(omit_bounds)]
    pub place: Place,
}
protos::sculpted!(Shaped { shape place } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub enum ShapedVariant {
    Name(#[rkyv(omit_bounds)]protos::Name),
    Shaped(#[rkyv(omit_bounds)]Shaped),
}
protos::structural!(ShapedVariant { BareName Name Named Shaped });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Shared {
    pub word: protos::Word,
    pub signature: Signature,
}
protos::sculpted!(Shared { word signature } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Shielded {
}
protos::sculpted!(Shielded {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Signal {
    pub imports: Imports,
    pub input: Input,
    pub output: Output,
    pub types: Types,
}
protos::sculpted!(Signal { imports input output types } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Signature {
    Yielded(Yielded),
    Exchange(Exchange),
}
protos::structural!(Signature { Serial Yielded Sculpted Exchange });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct StructBody(#[rkyv(omit_bounds)]pub Vec<Place>);
protos::held!(StructBody Vec<Place>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct StructuralBody(#[rkyv(omit_bounds)]pub Vec<ShapedVariant>);
protos::held!(StructuralBody Vec<ShapedVariant>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Supertraits(pub Vec<Place>);
protos::held!(Supertraits Vec<Place>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Supple {
}
protos::sculpted!(Supple {  } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum TraitBody {
    Capabilities(Capabilities),
    WholeTrait(WholeTrait),
}
protos::structural!(TraitBody { Serial Capabilities Sculpted WholeTrait });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Traits(pub std::collections::BTreeMap<protos::Name, TraitBody>);
protos::molded!(Traits ArchivedTraits std::collections::BTreeMap<protos::Name, TraitBody>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
pub struct Types(pub std::collections::BTreeMap<protos::Name, Body>);
protos::molded!(Types ArchivedTypes std::collections::BTreeMap<protos::Name, Body>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct Value(#[rkyv(omit_bounds)]pub Box<Place>);
protos::wrapped!(Value);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub enum Variant {
    Name(#[rkyv(omit_bounds)]protos::Name),
    Definition(#[rkyv(omit_bounds)]Definition),
}
protos::structural!(Variant { BareName Name Named Definition });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source))]
#[rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))]
#[rkyv(bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
pub struct VectorBody {
#[rkyv(omit_bounds)]
    pub element: Element,
}
protos::sculpted!(VectorBody { element } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Whole {
    All,
}
protos::variants!(Whole { All } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct WholeTrait {
    pub supertraits: Supertraits,
    pub associated_types: AssociatedTypes,
    pub constants: Constants,
    pub capabilities: Capabilities,
}
protos::sculpted!(WholeTrait { supertraits associated_types constants capabilities } {  });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub enum Yield {
    Yielded(Yielded),
}
protos::structural!(Yield { Serial Yielded });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq))]
#[rkyv(derive(PartialOrd, Ord))]
pub struct Yielded {
    pub place_option: Option<Place>,
}
protos::sculpted!(Yielded {  } { place_option });
