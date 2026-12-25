//! A Signal or Library names its wire by its own canonical declaration and
//! the wire of every namespace it names. Walk the authored File, not the
//! Rust projection: resolving a sibling may rewrite an imported payload.
use std::collections::BTreeMap;
use std::hash::Hasher;

use proc_macro2::TokenStream;
use quote::quote;

use crate::generation::Tokening;
use crate::nexus::{Importing, Providing};
use crate::sectioning::Sectioning;
use crate::{
    Association, Capability, ConceptualErroring, Constraint, Error, File, Identity, Name, Position,
    Printable, Problem, Reference, Refusal, Signature, Source, Spelled, TraitBody,
    TraitDeclaration, TypeDeclaration, Variant,
};

/// Namespace edges, in first source order. Repeated imports and qualified
/// uses count once; Rust's standard and core namespaces are not wire.
trait Namespaces {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>);
}

type Use<'a> = (&'a Source, Option<&'a Name>);

impl<T: Namespaces> Namespaces for [T] {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        for item in self {
            item.namespaces(found);
        }
    }
}

impl Namespaces for Reference {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        match self {
            Self::Named(named) => {
                if let Some(source) = &named.source {
                    found.push((source, Some(&named.name)));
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
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        for constraint in &self.constraints {
            match constraint {
                Constraint::One(r) => r.namespaces(found),
                Constraint::Many(rs) => rs.namespaces(found),
            }
        }
    }
}

impl Namespaces for TypeDeclaration {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        use crate::checking::Identified;
        self.identity().namespaces(found);
        match self {
            Self::Alias(_, r) => r.namespaces(found),
            Self::Struct(_, ps) => ps.namespaces(found),
            Self::Enum(_, vs) => vs.namespaces(found),
            Self::OpenEnum(_, e) => {
                if let Some(first) = e.variants.first() {
                    first.namespaces(found);
                }
            }
        }
    }
}

impl Namespaces for Position {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        match self {
            Self::Referenced(r) => r.namespaces(found),
            Self::Declared(d) => d.namespaces(found),
        }
    }
}

impl Namespaces for Variant {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        match self {
            Self::Bare(_) => {}
            Self::Typed(_, r) => r.namespaces(found),
            Self::Struct(_, ps) => ps.namespaces(found),
            Self::Enum(_, vs) => vs.namespaces(found),
        }
    }
}

impl Namespaces for TraitDeclaration {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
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
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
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
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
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

/// Where a file's declarations are visible and where its own DIGEST is exported.
/// Both paths are rooted local namespaces, e.g. `:crate` and `:crate:generated:delivery`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestBinding {
    /// Stem of the Ethos source supplied to this generation.
    pub stem: String,
    /// Namespace exposing the source declarations.
    pub namespace: Source,
    /// Namespace exporting exactly this source's DIGEST (not an aggregate).
    pub digest: Source,
}

/// A literal rooted local name without a Signal or Library digest provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OmittedImport {
    /// Authored namespace, e.g. `:crate:placement`.
    pub namespace: String,
    /// Original name in the source namespace, before any alias.
    pub name: String,
}

trait AuthoredEdges {
    fn uses(&self) -> Vec<Use<'_>>;
}

impl AuthoredEdges for File {
    fn uses(&self) -> Vec<Use<'_>> {
        let mut found = Vec::new();
        if !matches!(self, Self::Library(_) | Self::Signal(_)) {
            return found;
        }
        for entry in self.imports() {
            let names = entry.imported();
            if names.is_empty() {
                found.push((entry.source(), None));
            }
            for name in names {
                found.push((entry.source(), Some(&name.emitted)));
            }
        }
        match self {
            Self::Library(library) => {
                library.types.namespaces(&mut found);
                library.traits.namespaces(&mut found);
                library.associations.namespaces(&mut found);
            }
            Self::Signal(signal) => {
                signal.inputs.namespaces(&mut found);
                signal.outputs.namespaces(&mut found);
                signal.types.namespaces(&mut found);
            }
            _ => unreachable!(),
        }
        found
    }
}

/// A local edge has a graph target as well as the Rust path to its digest.
/// External namespaces retain their literal paths.
#[derive(Clone)]
struct Edge {
    target: Option<usize>,
    path: Source,
}

#[derive(Default)]
struct Node {
    outgoing: Vec<Edge>,
    omitted: Vec<OmittedImport>,
}

pub(crate) struct DigestPlan {
    own: i64,
    imports: Vec<Source>,
    pub(crate) omitted: Vec<OmittedImport>,
}

pub(crate) trait Planning {
    fn plan(&self, bindings: &[DigestBinding]) -> Result<Vec<DigestPlan>, Refusal>;
}

trait Spelling {
    fn spelling(&self) -> String;
}

impl Spelling for Source {
    fn spelling(&self) -> String {
        format!(":{}", self.as_ref().replace("::", ":"))
    }
}

impl Planning for [(&str, &File)] {
    fn plan(&self, bindings: &[DigestBinding]) -> Result<Vec<DigestPlan>, Refusal> {
        let mut exports: BTreeMap<String, Vec<(usize, Source)>> = BTreeMap::new();
        let mut siblings = BTreeMap::new();
        for (i, &(stem, file)) in self.iter().enumerate() {
            if !matches!(file, File::Library(_) | File::Signal(_)) {
                continue;
            }
            siblings.insert(stem, i);
            if !bindings.iter().any(|b| b.stem == stem)
                && let Ok(path) = Source::try_from(format!(":crate:{}", stem.replace('-', "_")))
            {
                exports
                    .entry(path.as_ref().into())
                    .or_default()
                    .push((i, path));
            }
        }
        for b in bindings {
            let index = siblings
                .get(b.stem.as_str())
                .copied()
                .ok_or_else(|| Refusal {
                    module: 0,
                    error: Error::conceptual(vec![], Problem::UnknownNamespace(b.stem.clone())),
                })?;
            for path in [&b.namespace, &b.digest] {
                if !path.local() {
                    return Err(Refusal {
                        module: index,
                        error: Error::conceptual(vec![], Problem::Name(path.as_ref().into())),
                    });
                }
            }
            exports
                .entry(b.namespace.as_ref().into())
                .or_default()
                .push((index, b.digest.clone()));
        }

        let mut nodes = Vec::with_capacity(self.len());
        for (index, &(_, file)) in self.iter().enumerate() {
            let mut node = Node::default();
            for (source, name) in file.uses() {
                if source.rooted()
                    && source
                        .segments()
                        .first()
                        .is_some_and(|s| matches!(s.0.as_str(), "std" | "core"))
                {
                    continue;
                }
                let (target, path) = if source.local() {
                    let Some(name) = name else { continue };
                    let mut matches = exports
                        .get(source.as_ref())
                        .into_iter()
                        .flatten()
                        .filter(|(i, _)| self[*i].1.provides(name));
                    let Some((i, path)) = matches.next() else {
                        let omitted = OmittedImport {
                            namespace: source.spelling(),
                            name: name.as_ref().into(),
                        };
                        if !node.omitted.contains(&omitted) {
                            node.omitted.push(omitted);
                        }
                        continue;
                    };
                    if matches.any(|other| other.0 != *i || &other.1 != path) {
                        return Err(Refusal {
                            module: index,
                            error: Error::conceptual(
                                vec![],
                                Problem::Collision(format!(
                                    "{}:{}",
                                    source.spelling(),
                                    name.as_ref()
                                )),
                            ),
                        });
                    }
                    (Some(*i), path)
                } else {
                    (
                        source.sibling().and_then(|s| siblings.get(s).copied()),
                        source,
                    )
                };
                if !node.outgoing.iter().any(|e| {
                    (target.is_some() && e.target == target)
                        || (e.target == target && &e.path == path)
                }) {
                    node.outgoing.push(Edge {
                        target,
                        path: path.clone(),
                    });
                }
            }
            nodes.push(node);
        }

        let (group, mut members) = nodes.components();
        let mut composed = Vec::new();
        for (component, files) in members.iter_mut().enumerate() {
            files.sort_by_key(|i| self[*i].0);
            let mut hash = fnv::FnvHasher::default();
            let mut imports = Vec::new();
            let mut targets = std::collections::BTreeSet::new();
            for &i in files.iter() {
                let (stem, file) = self[i];
                if !matches!(file, File::Library(_) | File::Signal(_)) {
                    continue;
                }
                let text = file.print();
                if files.len() > 1 {
                    hash.write(&(stem.len() as u64).to_le_bytes());
                    hash.write(stem.as_bytes());
                    hash.write(&(text.len() as u64).to_le_bytes());
                }
                hash.write(text.as_bytes());
                for edge in &nodes[i].outgoing {
                    if let Some(target) = edge.target {
                        let g = group[target];
                        if g == component || !targets.insert(g) {
                            continue;
                        }
                    }
                    if !imports.contains(&edge.path) {
                        imports.push(edge.path.clone());
                    }
                }
            }
            composed.push((hash.finish() as i64, imports));
        }
        Ok(nodes
            .into_iter()
            .enumerate()
            .map(|(i, node)| {
                let (own, imports) = &composed[group[i]];
                DigestPlan {
                    own: *own,
                    imports: imports.clone(),
                    omitted: node.omitted,
                }
            })
            .collect())
    }
}

/// Two iterative depth-first walks (Kosaraju). Import depth never consumes
/// the compiler's call stack; each local edge is visited in both directions.
trait Components {
    fn components(&self) -> (Vec<usize>, Vec<Vec<usize>>);
}

impl Components for [Node] {
    fn components(&self) -> (Vec<usize>, Vec<Vec<usize>>) {
        let mut reverse = vec![Vec::new(); self.len()];
        for (i, node) in self.iter().enumerate() {
            for target in node.outgoing.iter().filter_map(|e| e.target) {
                reverse[target].push(i);
            }
        }
        let mut visited = vec![false; self.len()];
        let mut finish = Vec::new();
        for start in 0..self.len() {
            if std::mem::replace(&mut visited[start], true) {
                continue;
            }
            let mut stack = vec![(start, 0)];
            while let Some((i, next)) = stack.last_mut() {
                if let Some(edge) = self[*i].outgoing.get(*next) {
                    *next += 1;
                    if let Some(j) = edge.target
                        && !std::mem::replace(&mut visited[j], true)
                    {
                        stack.push((j, 0));
                    }
                } else {
                    finish.push(*i);
                    stack.pop();
                }
            }
        }
        let mut group = vec![usize::MAX; self.len()];
        let mut members = Vec::new();
        for start in finish.into_iter().rev() {
            if group[start] != usize::MAX {
                continue;
            }
            let id = members.len();
            let mut current = Vec::new();
            let mut stack = vec![start];
            group[start] = id;
            while let Some(i) = stack.pop() {
                current.push(i);
                for &j in &reverse[i] {
                    if group[j] == usize::MAX {
                        group[j] = id;
                        stack.push(j);
                    }
                }
            }
            members.push(current);
        }
        (group, members)
    }
}

pub(crate) trait DigestItems {
    fn items(&self, file: &File) -> Vec<TokenStream>;
}

impl DigestItems for DigestPlan {
    fn items(&self, file: &File) -> Vec<TokenStream> {
        if !matches!(file, File::Library(_) | File::Signal(_)) {
            return vec![];
        }
        let own = self.own;
        let imports = self.imports.iter().map(|s| s.digest_path());
        let mut items = vec![quote! {
            #[rustfmt::skip]
            pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
                ::signal::ContractDigest(#own), &[#(#imports),*]
            );
        }];
        if matches!(file, File::Signal(signal) if !signal.inputs.is_empty()) {
            items.push(quote! {
                #[rustfmt::skip]
                impl ::signal::Contracted for Input {
                    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
                }
                #[rustfmt::skip]
                impl ::signal::Greeting for Input {
                    const GREETING: ::signal::ContractDigest = DIGEST;
                }
            });
        }
        items
    }
}
