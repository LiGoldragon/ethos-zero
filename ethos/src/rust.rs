//! The runtime, fully specified, becomes Rust. Nothing is decided here that
//! the module and the prelude do not say.

use std::collections::BTreeSet;

use protos::Datomizable;

use crate::prelude::Prelude;
use crate::runtime::{
    Capability, Definition, Identity, Module, Passed, Receiver, Reference, Trait,
};

pub trait Generating {
    fn rust(&self, prelude: &Prelude) -> String;
}

impl Generating for Module {
    fn rust(&self, prelude: &Prelude) -> String {
        let rust = Rust {
            module: self,
            prelude,
        };
        let library = &self.library.0.0;
        let mut text =
            format!("//! The module `{library}`, generated from Ethos. Not written by hand.\n");
        for definition in &self.definitions.0 {
            text.push('\n');
            text.push_str(&rust.definition(definition));
        }
        for implementation in &self.implementations.0 {
            let bearer = rust.path(&Reference {
                library: implementation.bearer.0.library.clone(),
                name: implementation.bearer.0.name.clone(),
                arguments_option: None,
            });
            let borne = rust.path(&implementation.reference);
            text.push_str(&format!(
                "\nconst _: () = {{\n    fn bears<T: {borne}>() {{}}\n    let _ = bears::<{bearer}>;\n}};\n"
            ));
        }
        text
    }
}

struct Rust<'a> {
    module: &'a Module,
    prelude: &'a Prelude,
}

trait Rusting {
    fn definition(&self, definition: &Definition) -> String;
    fn attributes(&self, definition: &Definition) -> String;
    /// A field, or what a variant carries.
    fn field(&self, holder: &Identity, reference: &Reference, written: &str) -> String;
    /// This type leads back to that one: it holds it, at any depth.
    fn leads(&self, reference: &Reference, back: &Identity) -> bool;
    fn hold(&self, reference: &Reference, held: &mut BTreeSet<Identity>);
    fn trait_definition(&self, definition: &Trait) -> String;
    fn capability(&self, capability: &Capability) -> String;
    fn passed(&self, passed: &Passed) -> String;
    fn path(&self, reference: &Reference) -> String;
    /// A field for each type, named by it. A name that comes back is counted.
    fn fields(&self, references: &[&Reference]) -> Vec<String>;
}

impl Rusting for Rust<'_> {
    fn definition(&self, definition: &Definition) -> String {
        let identity = definition.identity();
        let name = &identity.name.0;
        let body = match definition {
            Definition::Trait(definition) => return self.trait_definition(definition),
            Definition::Newtype(one) => {
                let wrapped = format!("pub {}", self.path(&one.reference));
                let wrapped = self.field(identity, &one.reference, &wrapped);
                format!("pub struct {name}({wrapped});\nprotos::wrapped!({name});\n")
            }
            Definition::Vector(one) => {
                let vector = &self.prelude.vector.rust_path.0;
                let vector = format!("{vector}<{}>", self.path(&one.reference));
                let held = self.field(identity, &one.reference, &format!("pub {vector}"));
                format!("pub struct {name}({held});\nprotos::held!({name} {vector});\n")
            }
            Definition::Map(one) => {
                let map = &self.prelude.map_path.0.0;
                let map = format!(
                    "{map}<{}, {}>",
                    self.path(&one.key.0),
                    self.path(&one.value.0)
                );
                let held = self.field(identity, &one.value.0, &format!("pub {map}"));
                format!(
                    "pub struct {name}({held});\nprotos::molded!({name} Archived{name} {map});\n"
                )
            }
            Definition::Struct(one) => {
                let references: Vec<_> = one.fields.0.iter().chain(&one.optional.0).collect();
                let names = self.fields(&references);
                let mut fields = String::new();
                for (name, reference) in names.iter().zip(&references) {
                    let field = format!("pub {name}: {}", self.path(reference));
                    let field = self.field(identity, reference, &field);
                    fields.push_str(&format!("    {field},\n"));
                }
                let (always, optional) = names.split_at(one.fields.0.len());
                format!(
                    "pub struct {name} {{\n{fields}}}\nprotos::sculpted!({name} {} {});\n",
                    always.braced(),
                    optional.braced()
                )
            }
            Definition::Enum(one) => {
                let mut variants = String::new();
                let (mut bare, mut carrying) = (Vec::new(), Vec::new());
                for variant in &one.variants.0 {
                    let name = variant.name.0.as_str();
                    match &variant.reference_option {
                        None => {
                            bare.push(name);
                            variants.push_str(&format!("    {name},\n"));
                        }
                        Some(reference) => {
                            carrying.push(name);
                            let carried = self.field(identity, reference, &self.path(reference));
                            variants.push_str(&format!("    {name}({carried}),\n"));
                        }
                    }
                }
                format!(
                    "pub enum {name} {{\n{variants}}}\nprotos::variants!({name} {} {});\n",
                    bare.braced(),
                    carrying.braced()
                )
            }
            Definition::Structural(one) => {
                let (mut variants, mut shapes) = (String::new(), Vec::new());
                for variant in &one.shaped_variants.0 {
                    let (name, reference) = (&variant.name.0, &variant.reference);
                    let carried = self.field(identity, reference, &self.path(reference));
                    variants.push_str(&format!("    {name}({carried}),\n"));
                    shapes.push(format!("{} {name}", variant.shape.datom()));
                }
                format!(
                    "pub enum {name} {{\n{variants}}}\nprotos::structural!({name} {});\n",
                    shapes.braced()
                )
            }
        };
        self.attributes(definition) + &body
    }

    fn attributes(&self, definition: &Definition) -> String {
        let mut attributes: Vec<_> = match definition {
            Definition::Map(_) => self.prelude.map_attributes.0.iter().collect(),
            _ => self.prelude.attributes.0.iter().collect(),
        };
        let identity = definition.identity();
        if definition
            .references()
            .into_iter()
            .any(|one| self.leads(one, identity))
        {
            attributes.extend(&self.prelude.recursive_attributes.0);
        }
        attributes
            .into_iter()
            .map(|one| format!("{}\n", one.0))
            .collect()
    }

    fn field(&self, holder: &Identity, reference: &Reference, written: &str) -> String {
        let mut field = String::new();
        if self.leads(reference, holder) {
            for attribute in &self.prelude.recursive_field_attributes.0 {
                field.push_str(&attribute.0);
                field.push(' ');
            }
        }
        field + written
    }

    fn leads(&self, reference: &Reference, back: &Identity) -> bool {
        let mut held = BTreeSet::new();
        self.hold(reference, &mut held);
        held.contains(back)
    }

    fn hold(&self, reference: &Reference, held: &mut BTreeSet<Identity>) {
        for one in reference.nested() {
            let identity = Identity {
                library: one.library.clone(),
                name: one.name.clone(),
            };
            if held.insert(identity.clone()) {
                let of_it = self
                    .module
                    .definitions
                    .0
                    .iter()
                    .find(|one| *one.identity() == identity);
                for one in of_it.into_iter().flat_map(Holding::references) {
                    self.hold(one, held);
                }
            }
        }
    }

    fn trait_definition(&self, definition: &Trait) -> String {
        let bounded = |bounds: &[Reference]| match bounds {
            [] => String::new(),
            _ => {
                let paths: Vec<_> = bounds.iter().map(|bound| self.path(bound)).collect();
                format!(": {}", paths.join(" + "))
            }
        };
        let name = &definition.identity.name.0;
        let mut text = format!(
            "pub trait {name}{} {{\n",
            bounded(&definition.supertraits.0)
        );
        for one in &definition.associated_types.0 {
            text.push_str(&format!(
                "    type {}{};\n",
                one.name.0,
                bounded(&one.bounds.0)
            ));
        }
        for one in &definition.constants.0 {
            text.push_str(&format!(
                "    const {}: {};\n",
                one.name.0,
                self.path(&one.reference)
            ));
        }
        for one in &definition.capabilities.0 {
            text.push_str(&self.capability(one));
        }
        text + "}\n"
    }

    fn capability(&self, capability: &Capability) -> String {
        let mut inputs: Vec<String> = match capability.receiver {
            Receiver::Shared => vec!["&self".to_owned()],
            Receiver::Mutable => vec!["&mut self".to_owned()],
            Receiver::Selfless => Vec::new(),
        };
        let passed: Vec<_> = capability
            .inputs
            .0
            .iter()
            .map(Referring::reference)
            .collect();
        let names = self.fields(&passed);
        inputs.extend(
            names
                .iter()
                .zip(&capability.inputs.0)
                .map(|(name, input)| format!("{name}: {}", self.passed(input))),
        );
        let yielded = match &capability.passed_option {
            Some(yielded) => format!(" -> {}", self.passed(yielded)),
            None => String::new(),
        };
        let signature = format!("{}({}){yielded}", capability.word.0, inputs.join(", "));
        // A trait does not know the size of `Self`, unless it is said.
        let all = passed
            .into_iter()
            .chain(capability.passed_option.as_ref().map(Referring::reference));
        let sized = all
            .flat_map(Referencing::nested)
            .any(|one| self.path(one) == "Self");
        let bound = if sized { " where Self: Sized" } else { "" };
        format!("    fn {signature}{bound};\n")
    }

    fn passed(&self, passed: &Passed) -> String {
        match passed {
            Passed::Typed(one) => self.path(&one.0),
            Passed::Bearing(one) => format!("impl {}", self.path(&one.0)),
        }
    }

    fn path(&self, reference: &Reference) -> String {
        let name = &reference.name.0;
        let path = if reference.library == self.prelude.library {
            match reference.name == self.prelude.vector.name {
                true => self.prelude.vector.rust_path.0.clone(),
                false => self.prelude.scope.0[&reference.name].0.clone(),
            }
        } else if reference.library == self.prelude.own_library.0 {
            format!("Self::{name}")
        } else if reference.library == self.module.library {
            name.clone()
        } else {
            format!("super::{}::{name}", reference.library.0.0)
        };
        match &reference.arguments_option {
            None => path,
            Some(given) => {
                let given: Vec<_> = given.0.iter().map(|one| self.path(one)).collect();
                format!("{path}<{}>", given.join(", "))
            }
        }
    }

    fn fields(&self, references: &[&Reference]) -> Vec<String> {
        let names: Vec<_> = references
            .iter()
            .map(|reference| reference.field())
            .collect();
        let mut fields = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let before = names[..index].iter().filter(|one| *one == name).count();
            let repeated = names.iter().filter(|one| *one == name).count() > 1;
            let keyword = self
                .prelude
                .keywords
                .0
                .iter()
                .any(|keyword| keyword.0.0 == *name);
            fields.push(match (repeated, keyword) {
                (true, _) => format!("{name}_{}", before + 1),
                (_, true) => format!("r#{name}"),
                _ => name.clone(),
            });
        }
        fields
    }
}

trait Bracing {
    fn braced(&self) -> String;
}

impl<T: AsRef<str>> Bracing for [T] {
    fn braced(&self) -> String {
        match self {
            [] => "{}".to_owned(),
            _ => {
                let words: Vec<_> = self.iter().map(AsRef::as_ref).collect();
                format!("{{ {} }}", words.join(" "))
            }
        }
    }
}

trait Referring {
    fn reference(&self) -> &Reference;
}

impl Referring for Passed {
    fn reference(&self) -> &Reference {
        match self {
            Self::Typed(one) => &one.0,
            Self::Bearing(one) => &one.0,
        }
    }
}

trait Referencing {
    /// Itself, and all that is given to it, at any depth.
    fn nested(&self) -> Vec<&Reference>;
    /// `Option<LockId>` is `lock_id_option`.
    fn field(&self) -> String;
}

impl Referencing for Reference {
    fn nested(&self) -> Vec<&Reference> {
        let given = self.arguments_option.iter().flat_map(|given| &given.0);
        let mut nested = vec![self];
        nested.extend(given.flat_map(Referencing::nested));
        nested
    }

    fn field(&self) -> String {
        let mut field = String::new();
        for given in self.arguments_option.iter().flat_map(|given| &given.0) {
            field.push_str(&given.field());
            field.push('_');
        }
        let mut parts = false;
        for glyph in self.name.0.chars() {
            if glyph.is_uppercase() && parts {
                field.push('_');
            }
            parts = !glyph.is_uppercase();
            field.extend(glyph.to_lowercase());
        }
        field
    }
}

trait Holding {
    fn identity(&self) -> &Identity;
    /// The types it is made of.
    fn references(&self) -> Vec<&Reference>;
}

impl Holding for Definition {
    fn identity(&self) -> &Identity {
        match self {
            Self::Newtype(one) => &one.identity,
            Self::Struct(one) => &one.identity,
            Self::Enum(one) => &one.identity,
            Self::Structural(one) => &one.identity,
            Self::Vector(one) => &one.identity,
            Self::Map(one) => &one.identity,
            Self::Trait(one) => &one.identity,
        }
    }

    fn references(&self) -> Vec<&Reference> {
        match self {
            Self::Newtype(one) => vec![&one.reference],
            Self::Vector(one) => vec![&one.reference],
            Self::Map(one) => vec![&one.key.0, &one.value.0],
            Self::Struct(one) => one.fields.0.iter().chain(&one.optional.0).collect(),
            Self::Enum(one) => one
                .variants
                .0
                .iter()
                .filter_map(|one| one.reference_option.as_ref())
                .collect(),
            Self::Structural(one) => one
                .shaped_variants
                .0
                .iter()
                .map(|one| &one.reference)
                .collect(),
            Self::Trait(_) => Vec::new(),
        }
    }
}
