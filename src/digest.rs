//! A Signal or Library names its wire by its own canonical declaration and
//! the wire of every namespace it names. Walk the authored File, not the
//! Rust projection: resolving a sibling may rewrite an imported payload.
use std::hash::Hasher;

use proc_macro2::TokenStream;
use quote::quote;

use crate::generation::Tokening;
use crate::nexus::Importing;
use crate::sectioning::Sectioning;
use crate::{
    Association, Capability, Constraint, File, Identity, Position, Printable, Reference, Signature,
    Source, Spelled, TraitBody, TraitDeclaration, TypeDeclaration, Variant,
};

/// Namespace edges, in first source order. Repeated imports and qualified
/// uses count once; Rust's standard and core namespaces are not wire.
trait Namespaces {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>);
}

impl Namespaces for Source {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        if self.rooted()
            && self
                .segments()
                .first()
                .is_some_and(|s| matches!(s.0.as_str(), "std" | "core"))
        {
            return;
        }
        if !found.iter().any(|s| s.as_ref() == self.as_ref()) {
            found.push(self);
        }
    }
}

impl<T: Namespaces> Namespaces for [T] {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        for item in self {
            item.namespaces(found);
        }
    }
}

impl Namespaces for Reference {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        match self {
            Self::Named(named) => {
                if let Some(source) = &named.source {
                    source.namespaces(found);
                }
                named.arguments.namespaces(found);
            }
            Self::Inline(inline) => inline.declaration.namespaces(found),
            Self::Map(entry) => entry.namespaces(found),
            Self::Vector(element) => element.namespaces(found),
        }
    }
}

impl Namespaces for Identity {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        for constraint in &self.constraints {
            match constraint {
                Constraint::One(r) => r.namespaces(found),
                Constraint::Many(rs) => rs.namespaces(found),
            }
        }
    }
}

impl Namespaces for TypeDeclaration {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        use crate::checking::Identified;
        self.identity().namespaces(found);
        match self {
            Self::Alias(_, r) => r.namespaces(found),
            Self::Struct(_, ps) => ps.namespaces(found),
            Self::Enum(_, vs) => vs.namespaces(found),
            Self::OpenEnum(_, e) => {
                if let Some(r) = &e.carried {
                    r.namespaces(found);
                }
            }
        }
    }
}

impl Namespaces for Position {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        match self {
            Self::Referenced(r) => r.namespaces(found),
            Self::Declared(d) => d.namespaces(found),
        }
    }
}

impl Namespaces for Variant {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        match self {
            Self::Bare(_) => {}
            Self::Typed(_, r) => r.namespaces(found),
            Self::Struct(_, ps) => ps.namespaces(found),
            Self::Enum(_, vs) => vs.namespaces(found),
        }
    }
}

impl Namespaces for TraitDeclaration {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        self.identity.namespaces(found);
        match &self.body {
            TraitBody::Simple(cs) => cs.namespaces(found),
            TraitBody::Complex {
                supertraits,
                types,
                constants,
                capabilities,
            } => {
                supertraits.namespaces(found);
                for ty in types {
                    ty.bounds.namespaces(found);
                }
                for constant in constants {
                    constant.ty.namespaces(found);
                }
                capabilities.namespaces(found);
            }
        }
    }
}

impl Namespaces for Capability {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        let output = match &self.signature {
            Signature::Yielding(output) => output,
            Signature::Taking(inputs, output) => {
                inputs.namespaces(found);
                output
            }
        };
        if let Some(r) = output {
            r.namespaces(found);
        }
    }
}

impl Namespaces for Association {
    fn namespaces<'a>(&'a self, found: &mut Vec<&'a Source>) {
        self.identity.namespaces(found);
        self.traits.namespaces(found);
    }
}

trait DigestPath {
    fn digest_path(&self) -> TokenStream;
}

impl DigestPath for Source {
    fn digest_path(&self) -> TokenStream {
        let path = self.tokens();
        if self.rooted()
            && !self
                .segments()
                .first()
                .is_some_and(|s| matches!(s.0.as_str(), "self" | "super" | "crate"))
        {
            quote! { ::#path::DIGEST }
        } else {
            quote! { #path::DIGEST }
        }
    }
}

pub(crate) trait Digesting {
    fn digest_items(&self) -> Vec<TokenStream>;
}

impl Digesting for File {
    fn digest_items(&self) -> Vec<TokenStream> {
        if !matches!(self, Self::Library(_) | Self::Signal(_)) {
            return Vec::new();
        }
        let mut found = Vec::new();
        for entry in self.imports() {
            entry.source().namespaces(&mut found);
        }
        let input = match self {
            Self::Library(library) => {
                library.types.namespaces(&mut found);
                library.traits.namespaces(&mut found);
                library.associations.namespaces(&mut found);
                false
            }
            Self::Signal(signal) => {
                signal.inputs.namespaces(&mut found);
                signal.outputs.namespaces(&mut found);
                signal.types.namespaces(&mut found);
                !signal.inputs.is_empty()
            }
            _ => unreachable!(),
        };
        // Signal 14's Handshake::of_source is FNV-1a over the exact UTF-8
        // bytes. Hash at generation time; only the signed literal is emitted.
        let mut hash = fnv::FnvHasher::default();
        hash.write(self.print().as_bytes());
        let own = hash.finish() as i64;
        let imports = found.iter().map(|s| s.digest_path());
        let mut items = vec![quote! {
            #[rustfmt::skip]
            pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
                ::signal::ContractDigest(#own), &[#(#imports),*]
            );
        }];
        if input {
            items.push(quote! {
                #[rustfmt::skip]
                impl ::signal::Contracted for Input {
                    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
                }
            });
        }
        items
    }
}
