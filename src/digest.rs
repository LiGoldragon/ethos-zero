//! The digest of a type: the FNV-1a digest of its declaration as it prints,
//! composed with the digest of each type it names, in the order written. An
//! applied handwritten head bears one digest, including what it takes in
//! through its arguments. A head built in or below signal stands in the
//! print by its name, and the declaration takes in its arguments instead.
//! A type already entered on the way is named,
//! not entered again. A handwritten head cannot do that for its argument,
//! so a cycle through such a head is refused where the head is applied. Each type a
//! Library, Signal, Matrix or Emission generates bears its digest as
//! `::signal::Contracted::CONTRACT_DIGEST`; a type brought in bears its own,
//! made where it is declared, and a type written by hand bears its digest by
//! hand: one that bears none does not build. A type of a layer below signal,
//! Rust's standard and core libraries, Protos and the Datom Codec, bears none:
//! its name stands for it, as a built-in's does. Such a path cannot be given
//! to a handwritten head that takes in its arguments' digests. A Signal's
//! greeting is the digest of its `Input` composed with the digest of its
//! `Output`, the Signal's alone, borne apart as `::signal::Greeting::GREETING`.
//!
//! Walk the authored File, not the Rust projection: resolving a sibling may
//! rewrite an imported payload.
use std::collections::BTreeMap;
use std::hash::Hasher;
use std::rc::Rc;

use datom_codec::{Integer, Path};
use proc_macro2::TokenStream;
use quote::quote;

use crate::checking::{Identified, Spanning, Titled, Uniting};
use crate::generation::{Emitting, ModulePath, Parametrizing, Tokening};
use crate::nexus::{Importing, Providing};
use crate::sectioning::{Hoisting, Sectioning};
use crate::{
    Association, Capability, ConceptualErroring, Constraint, Entry, Error, File, Identity,
    Intrinsic, Library, Name, NamedReference, Position, Printable, Problem, Reference, Refusal,
    Resolution, Resolving, Scope, Signature, Source, Spelled, TraitBody, TraitDeclaration,
    TypeDeclaration, Variant,
};

/// Namespace edges, in first source order. Repeated imports and qualified
/// uses count once; Rust's standard and core namespaces bear no digest.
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

impl Namespaces for Entry {
    fn namespaces<'a>(&'a self, found: &mut Vec<Use<'a>>) {
        if let Self::Declared(declaration) = self {
            declaration.namespaces(found);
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

/// Where a file's declarations are visible. The namespace is a rooted local
/// namespace, e.g. `:crate` or `:crate:generated:delivery`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestBinding {
    /// Stem of the Ethos source supplied to this generation.
    pub stem: String,
    /// Namespace exposing the source declarations.
    pub namespace: Source,
}

/// A literal rooted local name no Ethos file of the generation declares: a
/// name written by hand, wherever the file uses it. One a declaration names
/// bears its digest by hand, so the generated code needs its
/// `::signal::Contracted` impl to build; one used only in a trait enters no
/// digest and needs none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handwritten {
    /// Authored namespace, e.g. `:crate:placement`.
    pub namespace: String,
    /// Original name in the source namespace, before any alias.
    pub name: String,
}

/// The roots whose types bear a digest: every root but a Process, whose
/// enums the Nexus holds rather than speaks.
trait Digested {
    fn digested(&self) -> bool;
}

impl Digested for File {
    fn digested(&self) -> bool {
        !matches!(self, File::Process(_))
    }
}

trait AuthoredEdges {
    fn uses(&self) -> Vec<Use<'_>>;
}

impl AuthoredEdges for File {
    fn uses(&self) -> Vec<Use<'_>> {
        let mut found = Vec::new();
        if !self.digested() {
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
            Self::Matrix(memory) => {
                memory.records.namespaces(&mut found);
                memory.changes.namespaces(&mut found);
                memory.answers.namespaces(&mut found);
                memory.types.namespaces(&mut found);
            }
            Self::Emission(emission) => {
                emission.emissions.namespaces(&mut found);
                emission.outcomes.namespaces(&mut found);
                emission.types.namespaces(&mut found);
            }
            Self::Process(_) => {}
        }
        found
    }
}

/// What a digested type is declared as: a declaration, a unit of an
/// Emission, or an enum its root implies over a section.
enum Body<'a> {
    Declared(&'a TypeDeclaration),
    Unit,
    Implied(Vec<Variant>, Vec<Vec<Integer>>),
}

/// One type that bears a digest, in the file that declares it.
struct Node<'a> {
    file: usize,
    /// Where it is declared in its file: the path of its name.
    path: Vec<Integer>,
    name: Name,
    body: Body<'a>,
    /// The digest of its declaration as it prints.
    own: i64,
    /// The types it names, in the order written, each with where it is
    /// named from.
    children: Vec<(Child, Site)>,
    /// Whether it is a Signal's `Input`, which bears the Signal's greeting
    /// apart from its own digest.
    input: bool,
}

/// Where a type is named from in its file: the path of the name that names
/// it, and that name.
#[derive(Clone)]
struct Site {
    path: Vec<Integer>,
    name: Name,
}

/// A handwritten head enters an argument even when the namer's digest
/// does not also take that argument in as a child.
struct HandLink {
    namer: usize,
    argument: usize,
    head: Rc<Site>,
}

/// A type a declaration names: one of the generation, reached by the module
/// path of the file that declares it where that file is not the namer's, and
/// by the arguments it is given where it is the head of an applied type; or
/// one of another crate, by its path and the arguments it is given.
#[derive(Clone)]
enum Child {
    Node(usize, Option<TokenStream>, Option<TokenStream>),
    External {
        tokens: TokenStream,
        handwritten: bool,
    },
}

pub(crate) struct DigestPlan {
    items: Vec<TokenStream>,
    pub(crate) handwritten: Vec<Handwritten>,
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

/// The trait whose capability yields the digest of a text: FNV-1a.
trait Hashing {
    fn digest(&self) -> i64;
}

impl Hashing for str {
    fn digest(&self) -> i64 {
        let mut hash = fnv::FnvHasher::default();
        hash.write(self.as_bytes());
        hash.finish() as i64
    }
}

/// The trait whose capability prints one declaration canonically, as the
/// only type of a Library.
trait DeclarationPrinting {
    fn printed(&self) -> String;
}

impl DeclarationPrinting for TypeDeclaration {
    fn printed(&self) -> String {
        File::Library(Library {
            imports: vec![],
            types: vec![self.clone()],
            traits: vec![],
            associations: vec![],
        })
        .print()
    }
}

/// An authored use. The angle enclosure is beside the node, not in it.
enum Named<'a> {
    Bare(&'a Name),
    Reference(&'a NamedReference, Path, Path),
}

/// The trait whose capability collects the names a declaration names, in the
/// order written. A type declared in place is named; a variant's payload
/// declared in place is walked, as the type it is part of.
trait Naming {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        beside: &[Integer],
        found: &mut Vec<Named<'a>>,
    );
}

impl<T: Naming + Spanning> Naming for [T] {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        _: &[Integer],
        found: &mut Vec<Named<'a>>,
    ) {
        let mut at = 0;
        for item in self {
            item.named(
                scope,
                &[node, &[at]].concat(),
                &[node, &[at + 1]].concat(),
                found,
            );
            at += item.span();
        }
    }
}

impl Naming for Reference {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        beside: &[Integer],
        found: &mut Vec<Named<'a>>,
    ) {
        match self {
            Self::Named(named) => {
                found.push(Named::Reference(named, node.to_vec(), beside.to_vec()));
            }
            Self::Inline(inline) => {
                found.push(Named::Bare(&inline.declaration.identity().name));
            }
            Self::Map(entry) => entry.named(scope, node, &[], found),
            Self::Vector(element) => {
                std::slice::from_ref(element.as_ref()).named(scope, node, &[], found)
            }
        }
    }
}

impl Naming for Position {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        beside: &[Integer],
        found: &mut Vec<Named<'a>>,
    ) {
        match self {
            Self::Referenced(r) => r.named(scope, node, beside, found),
            Self::Declared(d) => found.push(Named::Bare(&d.identity().name)),
        }
    }
}

impl Naming for Variant {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        beside: &[Integer],
        found: &mut Vec<Named<'a>>,
    ) {
        use crate::checking::Carrying;
        let body = &[node, &[1]].concat();
        match self {
            Self::Bare(name) if scope.carries(name) => found.push(Named::Bare(name)),
            Self::Bare(_) => {}
            Self::Typed(_, r) => r.named(scope, body, beside, found),
            Self::Struct(_, ps) => ps.named(scope, body, &[], found),
            Self::Enum(_, vs) => vs.named(scope, body, &[], found),
        }
    }
}

impl Naming for TypeDeclaration {
    fn named<'a>(
        &'a self,
        scope: &Scope,
        node: &[Integer],
        beside: &[Integer],
        found: &mut Vec<Named<'a>>,
    ) {
        let body = &[node, &[1]].concat();
        match self {
            Self::Alias(_, r) => r.named(scope, body, beside, found),
            Self::Struct(_, ps) => ps.named(scope, body, &[], found),
            Self::Enum(_, vs) => vs.named(scope, body, &[], found),
            Self::OpenEnum(_, e) => {
                if let Some(first) = e.variants.first() {
                    std::slice::from_ref(first).named(scope, body, &[], found);
                }
            }
        }
    }
}

impl Planning for [(&str, &File)] {
    fn plan(&self, bindings: &[DigestBinding]) -> Result<Vec<DigestPlan>, Refusal> {
        let mut exports: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut siblings = BTreeMap::new();
        for (i, &(stem, file)) in self.iter().enumerate() {
            siblings.insert(stem, i);
            if !file.digested() {
                continue;
            }
            if !bindings.iter().any(|b| b.stem == stem)
                && let Ok(path) = Source::try_from(format!(":crate:{}", stem.replace('-', "_")))
            {
                exports.entry(path.as_ref().into()).or_default().push(i);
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
            if !b.namespace.local() {
                return Err(Refusal {
                    module: index,
                    error: Error::conceptual(vec![], Problem::Name(b.namespace.as_ref().into())),
                });
            }
            exports
                .entry(b.namespace.as_ref().into())
                .or_default()
                .push(index);
        }

        // Every type each digested file declares, implies or holds as a unit.
        let mut nodes: Vec<Node> = Vec::new();
        let mut index: BTreeMap<(usize, String), usize> = BTreeMap::new();
        for (i, &(_, file)) in self.iter().enumerate() {
            if !file.digested() {
                continue;
            }
            let mut declared: Vec<(Name, Body, Vec<Integer>)> = Vec::new();
            for placed in file.declarations() {
                let mut path = placed.path;
                path.push(0);
                declared.push((
                    placed.declaration.identity().name.clone(),
                    Body::Declared(placed.declaration),
                    path,
                ));
            }
            for unit in file.units() {
                declared.push((unit.name, Body::Unit, unit.path));
            }
            for implied in file.implied_enums() {
                if !implied.variants.is_empty() {
                    declared.push((
                        implied.name,
                        Body::Implied(implied.variants, implied.sites),
                        vec![],
                    ));
                }
            }
            for (name, body, path) in declared {
                let printed = match &body {
                    Body::Declared(declaration) => declaration.printed(),
                    Body::Unit => {
                        TypeDeclaration::Struct(Identity::unparametrized(&name), vec![]).printed()
                    }
                    Body::Implied(variants, _) => {
                        TypeDeclaration::Enum(Identity::unparametrized(&name), variants.clone())
                            .printed()
                    }
                };
                let input = matches!(file, File::Signal(_))
                    && matches!(body, Body::Implied(..))
                    && name.0 == "Input";
                index.insert((i, name.0.clone()), nodes.len());
                nodes.push(Node {
                    file: i,
                    path,
                    name,
                    body,
                    own: printed.digest(),
                    children: vec![],
                    input,
                });
            }
        }

        // What each type names, and the local names no file declares.
        let mut handwritten: Vec<Vec<Handwritten>> = vec![Vec::new(); self.len()];
        for (i, &(_, file)) in self.iter().enumerate() {
            for (source, name) in file.uses() {
                let Some(name) = name else { continue };
                if !source.local() {
                    continue;
                }
                let provided = exports
                    .get(source.as_ref())
                    .into_iter()
                    .flatten()
                    .any(|j| self[*j].1.provides(name));
                let missing = Handwritten {
                    namespace: source.spelling(),
                    name: name.as_ref().into(),
                };
                if !provided && !handwritten[i].contains(&missing) {
                    handwritten[i].push(missing);
                }
            }
        }
        let mut hand_links = Vec::new();
        let reference_paths = |path: &[Integer], headed: bool| {
            let mut node = path.to_vec();
            if headed {
                node.pop();
            }
            let mut beside = node.clone();
            if let Some(index) = beside.last_mut() {
                *index += 1;
            }
            (node, beside)
        };
        for n in 0..nodes.len() {
            let file = self[nodes[n].file].1;
            let identity = match &nodes[n].body {
                Body::Declared(declaration) => Some(declaration.identity()),
                Body::Unit | Body::Implied(..) => None,
            };
            let scope = Scope {
                file,
                identity,
                associated: &[],
                siblings: None,
            };
            // Where each name is named from: a declaration, from its own
            // name; an implied enum, from the variant that names it.
            let own = Site {
                path: nodes[n].path.clone(),
                name: nodes[n].name.clone(),
            };
            let mut named = Vec::new();
            match &nodes[n].body {
                Body::Declared(declaration) => {
                    let mut names = Vec::new();
                    let (node, beside) = reference_paths(&own.path, true);
                    declaration.named(&scope, &node, &beside, &mut names);
                    named.extend(names.into_iter().map(|name| (own.clone(), name)));
                }
                Body::Unit => {}
                Body::Implied(variants, sites) => {
                    for (variant, path) in variants.iter().zip(sites) {
                        let mut names = Vec::new();
                        let (node, beside) =
                            reference_paths(path, !matches!(variant, Variant::Bare(_)));
                        variant.named(&scope, &node, &beside, &mut names);
                        let site = Site {
                            path: path.clone(),
                            name: variant.title().clone(),
                        };
                        named.extend(names.into_iter().map(|name| (site.clone(), name)));
                    }
                }
            }
            let resolve = |source: Option<&Source>,
                           name: &Name,
                           arguments: &[Reference],
                           hand_argument: Option<&Path>|
             -> Result<Option<Child>, Refusal> {
                // The arguments an applied head is given, as the namer's
                // fields write them. Written only for a digest-bearing head.
                let give = || {
                    (!arguments.is_empty()).then(|| {
                        let arguments = arguments
                            .iter()
                            .map(|argument| argument.emit(&scope))
                            .collect::<Vec<_>>();
                        quote! { < #( #arguments ),* > }
                    })
                };
                let (source, emitted) = match source {
                    Some(source) => (source.clone(), name.clone()),
                    None => match scope.resolve(name) {
                        Resolution::Type(_) => {
                            return Ok(index
                                .get(&(nodes[n].file, name.0.clone()))
                                .map(|&m| Child::Node(m, None, give())));
                        }
                        Resolution::Imported(source, emitted) => (source, emitted),
                        _ => return Ok(None),
                    },
                };
                // A layer below signal bears no digest: the type's name, in
                // its namer's print, stands for it.
                if source.rooted()
                    && source.segments().first().is_some_and(|s| {
                        matches!(s.0.as_str(), "std" | "core" | "protos" | "datom_codec")
                    })
                {
                    if let Some(node) = hand_argument {
                        let mut path = vec![1];
                        path.extend_from_slice(node);
                        return Err(Refusal {
                            module: nodes[n].file,
                            error: Error::conceptual(path, Problem::Placement(name.0.clone())),
                        });
                    }
                    return Ok(None);
                }
                let given = give();
                let module = source.module();
                let ident = emitted.tokens();
                if source.local() {
                    let mut providers = exports
                        .get(source.as_ref())
                        .into_iter()
                        .flatten()
                        .filter_map(|j| index.get(&(*j, emitted.0.clone())).copied());
                    // A name no file provides is written by hand, and bears
                    // its digest by hand: reached as any type of another
                    // crate is, it does not build where it bears none.
                    let Some(m) = providers.next() else {
                        return Ok(Some(Child::External {
                            tokens: quote! { #module::#ident #given },
                            handwritten: true,
                        }));
                    };
                    if providers.any(|other| other != m) {
                        return Err(Refusal {
                            module: nodes[n].file,
                            error: Error::conceptual(
                                vec![],
                                Problem::Collision(format!(
                                    "{}:{}",
                                    source.spelling(),
                                    emitted.as_ref()
                                )),
                            ),
                        });
                    }
                    Ok(Some(Child::Node(m, Some(module), given)))
                } else if let Some(&j) = source.sibling().and_then(|s| siblings.get(s)) {
                    Ok(index
                        .get(&(j, emitted.0.clone()))
                        .map(|&m| Child::Node(m, Some(module), given)))
                } else {
                    Ok(Some(Child::External {
                        tokens: quote! { #module::#ident #given },
                        // A named sibling not supplied here may yet be generated.
                        handwritten: source.rooted(),
                    }))
                }
            };
            let mut children = Vec::new();
            let mut pending: Vec<_> = named
                .into_iter()
                .rev()
                .map(|(site, name)| (site, name, None::<Rc<Site>>))
                .collect();
            while let Some((site, named, mut hand)) = pending.pop() {
                let in_hand_argument = hand.is_some();
                let (source, name, arguments, paths) = match named {
                    Named::Bare(name) => (None, name, &[][..], None),
                    Named::Reference(reference, node, beside) => (
                        reference.source.as_ref(),
                        &reference.name,
                        reference.arguments.as_slice(),
                        Some((node, beside)),
                    ),
                };
                let hand_argument = paths
                    .as_ref()
                    .filter(|_| in_hand_argument)
                    .map(|(node, _)| node);
                let child = resolve(source, name, arguments, hand_argument)?;
                // A handwritten head takes in its arguments itself, but
                // the cycle check still needs to see those links.
                if let Some(hand) = &hand {
                    let argument = match &child {
                        Some(Child::Node(target, _, _)) => Some(*target),
                        _ if source.is_none()
                            && scope.resolve(name) == Resolution::Intrinsic(Intrinsic::Itself) =>
                        {
                            Some(n)
                        }
                        _ => None,
                    };
                    if let Some(argument) = argument {
                        hand_links.push(HandLink {
                            namer: n,
                            argument,
                            head: Rc::clone(hand),
                        });
                    }
                }
                if let Some((node, beside)) = paths
                    && !arguments.is_empty()
                {
                    if hand.is_none()
                        && matches!(
                            child,
                            Some(Child::External {
                                handwritten: true,
                                ..
                            })
                        )
                    {
                        hand = Some(Rc::new(Site {
                            path: node,
                            name: name.clone(),
                        }));
                    }
                    let mut nested = Vec::new();
                    arguments.named(&scope, &beside, &[], &mut nested);
                    pending.extend(
                        nested
                            .into_iter()
                            .rev()
                            .map(|name| (site.clone(), name, hand.clone())),
                    );
                }
                if let Some(child) = child
                    && !in_hand_argument
                {
                    children.push((child, site));
                }
            }
            nodes[n].children = children;
        }

        let digest_links: Vec<Vec<usize>> = nodes
            .iter()
            .map(|node| {
                node.children
                    .iter()
                    .filter_map(|(child, _)| match child {
                        Child::Node(target, _, _) => Some(*target),
                        Child::External { .. } => None,
                    })
                    .collect()
            })
            .collect();
        let group = digest_links.components();
        if !hand_links.is_empty() {
            // These links test what handwritten heads enter; they don't
            // participate in how the generator composes a digest.
            let mut validation_links = digest_links;
            for link in &hand_links {
                validation_links[link.namer].push(link.argument);
            }
            let validation_group = validation_links.components();
            for HandLink {
                namer,
                argument,
                head,
            } in hand_links
            {
                if validation_group[namer] == validation_group[argument] {
                    let mut path = vec![1];
                    path.extend_from_slice(&head.path);
                    return Err(Refusal {
                        module: nodes[namer].file,
                        error: Error::conceptual(path, Problem::Cycle(head.name.0.clone())),
                    });
                }
            }
        }
        // Types that reach each other stand in one file, where the cycle is
        // seen whole and closed: a group across two files is refused, at the
        // first type that names across, or at the variant of an implied enum
        // that does.
        for (n, node) in nodes.iter().enumerate() {
            for (child, site) in &node.children {
                if let Child::Node(m, _, _) = child
                    && nodes[*m].file != node.file
                    && group[*m] == group[n]
                {
                    // A site's path runs from the sections; a refusal's,
                    // as every refusal's, from the file's body.
                    let mut path = vec![1];
                    path.extend(site.path.iter().copied());
                    return Err(Refusal {
                        module: node.file,
                        error: Error::conceptual(path, Problem::Cycle(site.name.0.clone())),
                    });
                }
            }
        }
        let mut items: Vec<Vec<TokenStream>> = vec![Vec::new(); self.len()];
        for (n, node) in nodes.iter().enumerate() {
            let file = self[node.file].1;
            let mut path = vec![n];
            let digest = nodes.expression(n, &None, &mut path, &group);
            let name = node.name.tokens();
            let (parameters, arguments) = match &node.body {
                Body::Declared(declaration) => {
                    let identity = declaration.identity();
                    let scope = Scope {
                        file,
                        identity: Some(identity),
                        associated: &[],
                        siblings: None,
                    };
                    (identity.parameters(&scope), identity.arguments(&scope))
                }
                Body::Unit | Body::Implied(..) => (TokenStream::new(), TokenStream::new()),
            };
            items[node.file].push(quote! {
                #[rustfmt::skip]
                impl #parameters ::signal::Contracted for #name #arguments {
                    const CONTRACT_DIGEST: ::signal::ContractDigest = #digest;
                }
            });
            // The greeting is the Signal's alone, borne apart by its `Input`:
            // Input's own digest composed with Output's.
            if node.input {
                let input = nodes.reference(n, &None, &None);
                let output = index
                    .get(&(node.file, "Output".to_owned()))
                    .map(|&output| nodes.reference(output, &None, &None))
                    .into_iter()
                    .collect::<Vec<_>>();
                items[node.file].push(quote! {
                    #[rustfmt::skip]
                    impl ::signal::Greeting for #name {
                        const GREETING: ::signal::ContractDigest =
                            ::signal::Handshake::composed(#input, &[#(#output),*]);
                    }
                });
            }
        }
        Ok(items
            .into_iter()
            .zip(handwritten)
            .map(|(items, handwritten)| DigestPlan { items, handwritten })
            .collect())
    }
}

/// The trait whose capability names an identity of no parameters.
trait Unparametrized {
    fn unparametrized(name: &Name) -> Self;
}

impl Unparametrized for Identity {
    fn unparametrized(name: &Name) -> Self {
        Identity {
            name: name.clone(),
            constraints: vec![],
        }
    }
}

/// The trait whose capabilities write a type's digest as a constant
/// expression: its own digest composed with each type it names. A type of the
/// strongly connected group of the type entering it is entered in place; a
/// type already entered on the current path is named; every other type, a
/// Signal's `Input` among them, is reached by the digest it bears, the same
/// wherever it is named.
trait Expressing {
    fn expression(
        &self,
        n: usize,
        module: &Option<TokenStream>,
        path: &mut Vec<usize>,
        group: &[usize],
    ) -> TokenStream;
    fn reference(
        &self,
        n: usize,
        module: &Option<TokenStream>,
        given: &Option<TokenStream>,
    ) -> TokenStream;
}

impl Expressing for [Node<'_>] {
    fn expression(
        &self,
        n: usize,
        module: &Option<TokenStream>,
        path: &mut Vec<usize>,
        group: &[usize],
    ) -> TokenStream {
        let own = self[n].own;
        let root = group[n];
        let mut children = Vec::with_capacity(self[n].children.len());
        for (child, _) in &self[n].children {
            children.push(match child {
                Child::External { tokens, .. } => {
                    quote! { <#tokens as ::signal::Contracted>::CONTRACT_DIGEST }
                }
                Child::Node(m, reached, given) => {
                    let module = match reached {
                        Some(reached) => &Some(reached.clone()),
                        None => module,
                    };
                    if path.contains(m) {
                        let named = self[*m].name.0.digest();
                        quote! { ::signal::ContractDigest(#named) }
                    } else if group[*m] == root {
                        path.push(*m);
                        let entered = self.expression(*m, module, path, group);
                        path.pop();
                        entered
                    } else {
                        self.reference(*m, module, given)
                    }
                }
            });
        }
        quote! {
            ::signal::Handshake::composed(::signal::ContractDigest(#own), &[#(#children),*])
        }
    }

    fn reference(
        &self,
        n: usize,
        module: &Option<TokenStream>,
        given: &Option<TokenStream>,
    ) -> TokenStream {
        let name = self[n].name.tokens();
        match module {
            Some(module) => {
                quote! { <#module::#name #given as ::signal::Contracted>::CONTRACT_DIGEST }
            }
            None => quote! { <#name #given as ::signal::Contracted>::CONTRACT_DIGEST },
        }
    }
}

/// Two iterative depth-first walks (Kosaraju): the strongly connected group
/// of each type. Depth never consumes the compiler's call stack.
trait Components {
    fn components(&self) -> Vec<usize>;
}

impl Components for [Vec<usize>] {
    fn components(&self) -> Vec<usize> {
        let mut reverse = vec![Vec::new(); self.len()];
        for (i, targets) in self.iter().enumerate() {
            for &target in targets {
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
                if let Some(&j) = self[*i].get(*next) {
                    *next += 1;
                    if !std::mem::replace(&mut visited[j], true) {
                        stack.push((j, 0));
                    }
                } else {
                    finish.push(*i);
                    stack.pop();
                }
            }
        }
        let mut group = vec![usize::MAX; self.len()];
        let mut id = 0;
        for start in finish.into_iter().rev() {
            if group[start] != usize::MAX {
                continue;
            }
            let mut stack = vec![start];
            group[start] = id;
            while let Some(i) = stack.pop() {
                for &j in &reverse[i] {
                    if group[j] == usize::MAX {
                        group[j] = id;
                        stack.push(j);
                    }
                }
            }
            id += 1;
        }
        group
    }
}

pub(crate) trait DigestItems {
    fn items(&self, file: &File) -> Vec<TokenStream>;
}

impl DigestItems for DigestPlan {
    fn items(&self, _file: &File) -> Vec<TokenStream> {
        self.items.clone()
    }
}
