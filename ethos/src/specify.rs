//! Ethos, as it is written, becomes the runtime, fully specified: every name
//! is found in the one map of names, and every type stands at the root.

use std::collections::BTreeMap;

use protos::{Name, Word};

use crate::command::{Declared, DeclaredTwice, Refusal, Undeclared, UnknownShape};
use crate::file::Environment;
use crate::join::{Adding, Joining};
use crate::prelude::Prelude;
use crate::registry::ModuleName;
use crate::runtime::{
    self, Definition, Definitions, Identity, Module, Passed, Receiver, Reference,
};
use crate::syntax::{self, Body, Given, Import, Place, Signature, TraitBody, Yield};

pub trait Specifying {
    fn specify(&self, module: &ModuleName) -> Result<Module, Refusal>;
}

impl Specifying for Environment {
    fn specify(&self, module: &ModuleName) -> Result<Module, Refusal> {
        let library = self.library(module)?;
        let twice = |module: &ModuleName, name| {
            Refusal::DeclaredTwice(DeclaredTwice {
                module_name: module.clone(),
                declared: Declared::Name(name),
            })
        };
        let mut scope = Scope {
            module,
            prelude: &self.prelude,
            names: BTreeMap::new(),
        };
        let given = self
            .prelude
            .scope
            .0
            .keys()
            .map(|name| (name.clone(), Kind::Type));
        scope
            .declare(&self.prelude.library.0, given)
            .map_err(|name| twice(module, name))?;
        scope
            .declare(&module.0, library.declared())
            .map_err(|name| twice(module, name))?;
        for (word, import) in &library.imports.0 {
            let imported = ModuleName(word.clone());
            let mut declared = BTreeMap::new();
            declared
                .add(self.library(&imported)?.declared())
                .map_err(|name| twice(&imported, name))?;
            let taken = match import {
                Import::Whole(_) => declared.into_iter().collect(),
                Import::Names(names) => names
                    .0
                    .iter()
                    .map(|name| match declared.get(name) {
                        Some(kind) => Ok((name.clone(), *kind)),
                        None => Err(Refusal::Undeclared(Undeclared {
                            module_name: imported.clone(),
                            name: name.clone(),
                        })),
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            };
            scope
                .declare(word, taken)
                .map_err(|name| twice(module, name))?;
        }
        let mut definitions = Vec::new();
        for (name, body) in library.types() {
            definitions.push(scope.definition(name, body)?);
        }
        for (name, body) in &library.traits.0 {
            definitions.push(scope.trait_definition(name, body)?);
        }
        let mut implementations = Vec::new();
        for (bearer, borne) in &library.implementations.0 {
            for place in &borne.0 {
                implementations.push(runtime::Implementation {
                    bearer: runtime::Bearer(scope.find(bearer)?.identity),
                    reference: scope.reference(place)?,
                });
            }
        }
        Ok(Module {
            library: runtime::Library(module.0.clone()),
            definitions: Definitions(definitions),
            implementations: runtime::Implementations(implementations),
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Type,
    Trait,
}

#[derive(Clone)]
struct Found {
    identity: Identity,
    kind: Kind,
}

/// The one map of names a module sees.
#[derive(Clone)]
struct Scope<'a> {
    module: &'a ModuleName,
    prelude: &'a Prelude,
    names: BTreeMap<Name, Found>,
}

trait Scoping {
    fn declare(
        &mut self,
        library: &Word,
        names: impl IntoIterator<Item = (Name, Kind)>,
    ) -> Result<(), Name>;
    fn find(&self, name: &Name) -> Result<Found, Refusal>;
    fn is_option(&self, reference: &Reference) -> bool;
}

impl Scoping for Scope<'_> {
    fn declare(
        &mut self,
        library: &Word,
        names: impl IntoIterator<Item = (Name, Kind)>,
    ) -> Result<(), Name> {
        self.names.add(names.into_iter().map(|(name, kind)| {
            let library = runtime::Library(library.clone());
            let identity = Identity {
                library,
                name: name.clone(),
            };
            (name, Found { identity, kind })
        }))
    }

    fn find(&self, name: &Name) -> Result<Found, Refusal> {
        self.names.get(name).cloned().ok_or_else(|| {
            Refusal::Undeclared(Undeclared {
                module_name: self.module.clone(),
                name: name.clone(),
            })
        })
    }

    fn is_option(&self, reference: &Reference) -> bool {
        reference.library == self.prelude.library && reference.name == self.prelude.option_name.0
    }
}

trait Resolving {
    fn definition(&self, name: &Name, body: &Body) -> Result<Definition, Refusal>;
    fn trait_definition(&self, name: &Name, body: &TraitBody) -> Result<Definition, Refusal>;
    fn capability(&self, capability: &syntax::Capability) -> Result<runtime::Capability, Refusal>;
    fn reference(&self, place: &Place) -> Result<Reference, Refusal>;
    fn references(&self, places: &[Place]) -> Result<Vec<Reference>, Refusal>;
    fn applied(&self, applied: &syntax::Applied) -> Result<Reference, Refusal>;
    fn passed(&self, place: &Place) -> Result<Passed, Refusal>;
    fn variant(&self, variant: &syntax::Variant) -> Result<runtime::Variant, Refusal>;
    fn shaped(&self, variant: &syntax::ShapedVariant) -> Result<runtime::ShapedVariant, Refusal>;
    fn shape(&self, name: &Name) -> Result<runtime::Shape, Refusal>;
}

impl Resolving for Scope<'_> {
    fn definition(&self, name: &Name, body: &Body) -> Result<Definition, Refusal> {
        let identity = self.find(name)?.identity;
        Ok(match body {
            Body::Newtype(wrapped) => Definition::Newtype(runtime::Newtype {
                identity,
                reference: self.find(&wrapped.0)?.identity.bare(),
            }),
            Body::Definition(definition) => Definition::Newtype(runtime::Newtype {
                identity,
                reference: self.find(&definition.name)?.identity.bare(),
            }),
            Body::Applied(applied) => Definition::Newtype(runtime::Newtype {
                identity,
                reference: self.applied(applied)?,
            }),
            Body::StructBody(places) => {
                let mut fields = self.references(&places.0)?;
                let last = fields.iter().rposition(|field| !self.is_option(field));
                let optional = fields.split_off(last.map_or(0, |last| last + 1));
                Definition::Struct(runtime::Struct {
                    identity,
                    fields: runtime::Fields(fields),
                    optional: runtime::Optional(optional),
                })
            }
            Body::EnumBody(variants) => Definition::Enum(runtime::Enum {
                identity,
                variants: runtime::Variants(
                    variants
                        .0
                        .iter()
                        .map(|one| self.variant(one))
                        .collect::<Result<_, _>>()?,
                ),
            }),
            Body::StructuralBody(variants) => Definition::Structural(runtime::Structural {
                identity,
                shaped_variants: runtime::ShapedVariants(
                    variants
                        .0
                        .iter()
                        .map(|one| self.shaped(one))
                        .collect::<Result<_, _>>()?,
                ),
            }),
            Body::VectorBody(vector) => Definition::Vector(runtime::Vector {
                identity,
                reference: self.reference(&vector.element.0)?,
            }),
            Body::MapBody(map) => Definition::Map(runtime::Map {
                identity,
                key: runtime::Key(self.reference(&map.key.0)?),
                value: runtime::Value(self.reference(&map.value.0)?),
            }),
        })
    }

    fn trait_definition(&self, name: &Name, body: &TraitBody) -> Result<Definition, Refusal> {
        let identity = self.find(name)?.identity;
        let mut definition = runtime::Trait {
            identity,
            supertraits: runtime::Supertraits(Vec::new()),
            associated_types: runtime::AssociatedTypes(Vec::new()),
            constants: runtime::Constants(Vec::new()),
            capabilities: runtime::Capabilities(Vec::new()),
        };
        let mut scope = self.clone();
        let capabilities = match body {
            TraitBody::Capabilities(capabilities) => capabilities,
            TraitBody::WholeTrait(whole) => {
                definition.supertraits.0 = self.references(&whole.supertraits.0)?;
                for associated in &whole.associated_types.0 {
                    let (name, bounds) = match associated {
                        syntax::AssociatedType::Name(name) => (name, Vec::new()),
                        syntax::AssociatedType::Applied(applied) => {
                            let Given::Places(bounds) = &applied.given;
                            (&applied.name, self.references(&bounds.0)?)
                        }
                    };
                    let own = [(name.clone(), Kind::Type)];
                    scope
                        .declare(&self.prelude.own_library.0.0, own)
                        .map_err(|name| {
                            Refusal::DeclaredTwice(DeclaredTwice {
                                module_name: self.module.clone(),
                                declared: Declared::Name(name),
                            })
                        })?;
                    definition.associated_types.0.push(runtime::AssociatedType {
                        name: name.clone(),
                        bounds: runtime::Bounds(bounds),
                    });
                }
                for syntax::Constant::NamedConstant(constant) in &whole.constants.0 {
                    definition.constants.0.push(runtime::Constant {
                        name: constant.name.clone(),
                        reference: scope.reference(&constant.place)?,
                    });
                }
                &whole.capabilities
            }
        };
        for capability in &capabilities.0 {
            definition
                .capabilities
                .0
                .push(scope.capability(capability)?);
        }
        Ok(Definition::Trait(definition))
    }

    fn capability(&self, capability: &syntax::Capability) -> Result<runtime::Capability, Refusal> {
        let (receiver, word, signature) = match capability {
            syntax::Capability::Shared(one) => (Receiver::Shared, &one.word, &one.signature),
            syntax::Capability::Mutable(one) => (Receiver::Mutable, &one.word, &one.signature),
            syntax::Capability::Selfless(one) => (Receiver::Selfless, &one.word, &one.signature),
        };
        let (inputs, yielded) = match signature {
            Signature::Yielded(yielded) => (&[][..], yielded),
            Signature::Exchange(exchange) => {
                let Yield::Yielded(yielded) = &exchange.r#yield;
                (&exchange.inputs.0[..], yielded)
            }
        };
        Ok(runtime::Capability {
            word: word.clone(),
            receiver,
            inputs: runtime::Inputs(
                inputs
                    .iter()
                    .map(|input| self.passed(input))
                    .collect::<Result<_, _>>()?,
            ),
            passed_option: yielded
                .place_option
                .as_ref()
                .map(|one| self.passed(one))
                .transpose()?,
        })
    }

    fn reference(&self, place: &Place) -> Result<Reference, Refusal> {
        match place {
            Place::Name(name) => Ok(self.find(name)?.identity.bare()),
            Place::Definition(definition) => Ok(self.find(&definition.name)?.identity.bare()),
            Place::Applied(applied) => self.applied(applied),
            Place::VectorBody(vector) => Ok(Reference {
                library: self.prelude.library.clone(),
                name: self.prelude.vector.name.clone(),
                arguments_option: Some(runtime::Arguments(vec![
                    self.reference(&vector.element.0)?,
                ])),
            }),
        }
    }

    fn references(&self, places: &[Place]) -> Result<Vec<Reference>, Refusal> {
        places.iter().map(|place| self.reference(place)).collect()
    }

    fn applied(&self, applied: &syntax::Applied) -> Result<Reference, Refusal> {
        let Given::Places(places) = &applied.given;
        Ok(Reference {
            arguments_option: Some(runtime::Arguments(self.references(&places.0)?)),
            ..self.find(&applied.name)?.identity.bare()
        })
    }

    fn passed(&self, place: &Place) -> Result<Passed, Refusal> {
        let reference = self.reference(place)?;
        Ok(match place {
            Place::Name(name) if self.find(name)?.kind == Kind::Trait => {
                Passed::Bearing(runtime::Bearing(reference))
            }
            _ => Passed::Typed(runtime::Typed(reference)),
        })
    }

    /// A name alone that is no type's carries nothing.
    fn variant(&self, variant: &syntax::Variant) -> Result<runtime::Variant, Refusal> {
        let (name, found) = match variant {
            syntax::Variant::Name(name) => (name, self.names.get(name)),
            syntax::Variant::Definition(definition) => {
                (&definition.name, self.names.get(&definition.name))
            }
        };
        Ok(runtime::Variant {
            name: name.clone(),
            reference_option: found
                .filter(|found| found.kind == Kind::Type)
                .map(|found| found.identity.bare()),
        })
    }

    fn shaped(&self, variant: &syntax::ShapedVariant) -> Result<runtime::ShapedVariant, Refusal> {
        let (shape, reference) = match variant {
            syntax::ShapedVariant::Name(name) => {
                (self.shape(name)?, self.find(name)?.identity.bare())
            }
            syntax::ShapedVariant::Shaped(shaped) => {
                let shape = match &shaped.shape {
                    syntax::Shape::Name(name) => self.shape(name)?,
                    syntax::Shape::Sculpted(_) => runtime::Shape::Sculpted,
                    syntax::Shape::Serial(_) => runtime::Shape::Serial,
                    syntax::Shape::Pillared(_) => runtime::Shape::Pillared,
                    syntax::Shape::Molded(_) => runtime::Shape::Molded,
                    syntax::Shape::Supple(_) => runtime::Shape::Supple,
                    syntax::Shape::Rimmed(_) => runtime::Shape::Rimmed,
                    syntax::Shape::Chiseled(_) => runtime::Shape::Chiseled,
                    syntax::Shape::Fluted(_) => runtime::Shape::Fluted,
                    syntax::Shape::Discreet(_) => runtime::Shape::Discreet,
                    syntax::Shape::Shielded(_) => runtime::Shape::Shielded,
                    syntax::Shape::Directional(_) => runtime::Shape::Directional,
                };
                (shape, self.reference(&shaped.place)?)
            }
        };
        Ok(runtime::ShapedVariant {
            shape,
            name: reference.name.clone(),
            reference,
        })
    }

    fn shape(&self, name: &Name) -> Result<runtime::Shape, Refusal> {
        self.prelude
            .shape_words
            .0
            .get(name)
            .cloned()
            .ok_or_else(|| {
                Refusal::UnknownShape(UnknownShape {
                    module_name: self.module.clone(),
                    name: name.clone(),
                })
            })
    }
}

trait Baring {
    /// A reference to this, with nothing given to it.
    fn bare(&self) -> Reference;
}

impl Baring for Identity {
    fn bare(&self) -> Reference {
        Reference {
            library: self.library.clone(),
            name: self.name.clone(),
            arguments_option: None,
        }
    }
}

trait Declaring {
    /// Every type, at the root or in line.
    fn types(&self) -> Vec<(&Name, &Body)>;
    /// Every name another module can import.
    fn declared(&self) -> Vec<(Name, Kind)>;
}

impl Declaring for syntax::Library {
    fn types(&self) -> Vec<(&Name, &Body)> {
        let mut types: Vec<_> = self.types.0.iter().collect();
        let in_line = self.types.0.values().flat_map(InLine::definitions);
        let in_traits = self.traits.0.values().flat_map(InLine::definitions);
        types.extend(
            in_line
                .chain(in_traits)
                .map(|one| (&one.name, &*one.body_box)),
        );
        types.sort();
        types
    }

    fn declared(&self) -> Vec<(Name, Kind)> {
        let types = self
            .types()
            .into_iter()
            .map(|(name, _)| (name.clone(), Kind::Type));
        let traits = self.traits.0.keys().map(|name| (name.clone(), Kind::Trait));
        types.chain(traits).collect()
    }
}

/// The types defined where they are used, at any depth.
trait InLine {
    fn definitions(&self) -> Vec<&syntax::Definition>;
}

impl<T: InLine> InLine for [T] {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        self.iter().flat_map(InLine::definitions).collect()
    }
}

impl InLine for syntax::Definition {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        let mut definitions = vec![self];
        definitions.extend(self.body_box.definitions());
        definitions
    }
}

impl InLine for Body {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        match self {
            Self::StructBody(places) => places.0.definitions(),
            Self::EnumBody(variants) => variants.0.definitions(),
            Self::StructuralBody(variants) => variants.0.definitions(),
            Self::VectorBody(vector) => vector.element.0.definitions(),
            Self::MapBody(map) => {
                let mut definitions = map.key.0.definitions();
                definitions.extend(map.value.0.definitions());
                definitions
            }
            Self::Definition(definition) => definition.definitions(),
            Self::Applied(applied) => applied.definitions(),
            Self::Newtype(_) => Vec::new(),
        }
    }
}

impl InLine for Place {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        match self {
            Self::Name(_) => Vec::new(),
            Self::Definition(definition) => definition.definitions(),
            Self::Applied(applied) => applied.definitions(),
            Self::VectorBody(vector) => vector.element.0.definitions(),
        }
    }
}

impl InLine for syntax::Applied {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        let Given::Places(places) = &self.given;
        places.0.definitions()
    }
}

impl InLine for syntax::Variant {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        match self {
            Self::Name(_) => Vec::new(),
            Self::Definition(definition) => definition.definitions(),
        }
    }
}

impl InLine for syntax::ShapedVariant {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        match self {
            Self::Name(_) => Vec::new(),
            Self::Shaped(shaped) => shaped.place.definitions(),
        }
    }
}

impl InLine for TraitBody {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        let (constants, capabilities) = match self {
            Self::Capabilities(capabilities) => (&[][..], capabilities),
            Self::WholeTrait(whole) => (&whole.constants.0[..], &whole.capabilities),
        };
        let mut definitions = constants.definitions();
        definitions.extend(capabilities.0.definitions());
        definitions
    }
}

impl InLine for syntax::Constant {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        let Self::NamedConstant(constant) = self;
        constant.place.definitions()
    }
}

impl InLine for syntax::Capability {
    fn definitions(&self) -> Vec<&syntax::Definition> {
        let signature = match self {
            Self::Shared(one) => &one.signature,
            Self::Mutable(one) => &one.signature,
            Self::Selfless(one) => &one.signature,
        };
        let (inputs, yielded) = match signature {
            Signature::Yielded(yielded) => (&[][..], yielded),
            Signature::Exchange(exchange) => {
                let Yield::Yielded(yielded) = &exchange.r#yield;
                (&exchange.inputs.0[..], yielded)
            }
        };
        let mut definitions = inputs.definitions();
        definitions.extend(yielded.place_option.iter().flat_map(InLine::definitions));
        definitions
    }
}
