//! Ethos-zero: the ethos schema language, version zero.
//!
//! Ethos specifies the types, datom fills them with data, and ethos
//! generates the Rust. This crate reads an ethos file and generates
//! its Rust module. The layers, top to bottom, and the trait that
//! carries a value from one to the next:
//!
//! | layer | type | trait borne | yields |
//! |---|---|---|---|
//! | Text, as written (the sweet form) | `String` | [`Canonicalizable`] | [`Canonical`] |
//! | Text, canonical (the braced form) | [`Canonical`] | `protos::Protosizable` | `protos::Protos` |
//! | Structure | `protos::Protos` | [`Ethosizable`]<[`File`]> | [`File`], not yet checked |
//! | Concept | [`File`] | [`Generating`] | Rust text, or a whole-file error |
//!
//! [`Potential<File>`](Potential) bears [`Actualizing`]<[`File`]>: the
//! whole descent in one call, its error situated by path and extent in
//! the source text. The concept goes back up too: [`File`] bears
//! `protos::Protosizable` and `protos::Textualizable`, which cannot
//! err.
//!
//! Every error the reader raises is an [`Error`] carrying the path of
//! the structure in error, in Protos's path convention: a headed structure's
//! head is child 0 and its body is child 1; a qualified head's arguments are
//! children of that head; an enclosure's children are
//! numbered from 0, and each container prepends its child's index on
//! the way up ([`Pathed::within`]).
//!
//! Declared structs and enums of every root archive with rkyv. Their
//! datom-codec structural derives are gated by `datom`, so a Nexus can
//! compile its whole contract without a text codec.

// A walk over the variants of an enum is written as the loop it is, not
// as an iterator adaptor with an inlined closure: no closure beyond what
// std forces, and no free function, is the crate's own rule.
#![allow(clippy::manual_find, clippy::manual_map)]

use datom_codec::Integer;
use protos::Extent;
use std::marker::PhantomData;
use std::sync::LazyLock;

// ---------------------------------------------------------------------------
// The reader errors: declared in error.ethos, generated into error.rs
// ---------------------------------------------------------------------------

#[rustfmt::skip]
mod error;

pub use error::{
    Arity_Data, Column, Conceptual_Data, Error, Form, Line, Location, Problem, Structural_Error,
    UnknownName_Data, Wrapper_Data,
};

// ---------------------------------------------------------------------------
// The concept: the File and its declarations
// ---------------------------------------------------------------------------

/// A validated identifier: the name of a type, trait, variant, capability or constant.
///
/// Construct it with [`TryFrom<&str>`]; `AsRef<str>` reads its validated text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name(String);

/// The source of an import: the namespace segments before the imported name.
///
/// Rooted, opening with a colon, `:flow_ethos:message` before `:Type`, it is a
/// crate path, which the generated Rust writes as it is, `flow_ethos::message`.
/// Opening with a word, `signal` before `:Type` or heading the rest,
/// `signal:[ Input Output ]`, it is a sibling: the stem of a file in the
/// importing file's own directory, which the generated Rust writes as the
/// module beside the importing one, `super::signal`. A sibling has one
/// segment; more are refused when the file is checked, as
/// `UnknownNamespace.<segments>`.
///
/// Construct it with [`TryFrom<&str>`] from either spelling; `AsRef<str>`
/// reads the Rust path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    text: String,
    segments: Vec<protos::Symbol>,
    rooted: bool,
}

impl TryFrom<&str> for Name {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        if !text.starts_with("r#")
            && (text == "Self" || syn::parse_str::<syn::Ident>(text).is_ok())
            && !text.is_empty()
        {
            Ok(Self(text.to_owned()))
        } else {
            Err(text.to_owned())
        }
    }
}

impl TryFrom<String> for Name {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_from(text.as_str()).map(|_| Self(text))
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Source {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let (rooted, written) = match text.strip_prefix(':') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let mut segments = Vec::new();
        for segment in written.split(':') {
            // A namespace segment is uncapitalized; the capital marks the type.
            if segment.is_empty() || segment.starts_with(|glyph: char| glyph.is_uppercase()) {
                return Err(text.to_owned());
            }
            segments.push(protos::Symbol(segment.to_owned()));
        }
        let path = written.replace(':', "::");
        let Ok(parsed) = syn::parse_str::<syn::Path>(&path) else {
            return Err(text.to_owned());
        };
        if parsed.leading_colon.is_some() || parsed.segments.len() != segments.len() {
            return Err(text.to_owned());
        }
        for segment in &parsed.segments {
            if segment.ident == "Self" || !segment.arguments.is_none() {
                return Err(text.to_owned());
            }
        }
        // A sibling is the module beside the importing one.
        let text = if rooted {
            path
        } else {
            format!("super::{path}")
        };
        Ok(Self {
            text,
            segments,
            rooted,
        })
    }
}

/// The trait whose capabilities read how a [`Source`] is written: its
/// namespace segments, whether it is rooted by a leading colon, and the
/// sibling it names.
pub trait Spelled {
    /// The namespace segments, outermost first.
    fn segments(&self) -> &[protos::Symbol];
    /// Whether the source is written rooted, `:namespace:sub`: a crate path.
    fn rooted(&self) -> bool;
    /// The stem of the sibling file a source opening with a word names, when
    /// it is one segment: `signal` in `signal:[ Total ]`.
    fn sibling(&self) -> Option<&str>;
}

impl Spelled for Source {
    fn segments(&self) -> &[protos::Symbol] {
        &self.segments
    }

    fn rooted(&self) -> bool {
        self.rooted
    }

    fn sibling(&self) -> Option<&str> {
        match self.segments.as_slice() {
            [stem] if !self.rooted => Some(stem.0.as_str()),
            _ => None,
        }
    }
}

impl TryFrom<String> for Source {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_from(text.as_str())
    }
}

impl AsRef<str> for Source {
    fn as_ref(&self) -> &str {
        &self.text
    }
}

/// The unit of declaration: one file, one Rust module; an enum of its five roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum File {
    /// Library: imports, types, traits and associations in that order.
    Library(Library),
    /// Signal: imports, the input variants, the output variants, the types carried.
    Signal(Signal),
    /// Matrix: imports, records, changes and answers, and the types they carry.
    Matrix(Matrix),
    /// Emission: imports, the emission variants, the outcome variants, the types they carry.
    Emission(Emission),
    /// Process: imports, the processes, the types their outcomes carry.
    Process(Process),
}

/// The head of a file: which variant of [`File`] it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Root {
    /// The library root: what the others share.
    Library,
    /// The signal root: what a Nexus says.
    Signal,
    /// The Matrix root: what a Nexus remembers.
    Matrix,
    /// The emission root: what a Nexus sends into the world.
    Emission,
    /// The process root: what a Nexus is doing, each thing being done one
    /// object from its birth to its end.
    Process,
}

/// A library's complete declaration surface.  Types and traits share one
/// namespace and associations bind those declared types to declared traits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    /// Where imported names come from.
    pub imports: Vec<Import>,
    /// The declared data types.
    pub types: Vec<TypeDeclaration>,
    /// The declared capability traits.
    pub traits: Vec<TraitDeclaration>,
    /// The type-to-trait assertions.
    pub associations: Vec<Association>,
}

/// The signal variant of a file: a wire contract whose input type is `Input` and whose output type is `Output`.
///
/// The n-th output answers the n-th input; an output past the last input
/// answers none. The file generates `Answering`, a capability per input,
/// borrowing what the input carries, and `Answerable`, whose `answer` the
/// input implements: it borrows the bearer of `Answering` and dispatches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    /// Where imported names come from.
    pub imports: Vec<Import>,
    /// The variants of the input type `Input`.
    pub inputs: Vec<Variant>,
    /// The variants of the output type `Output`.
    pub outputs: Vec<Variant>,
    /// The types the inputs and outputs carry.
    pub types: Vec<TypeDeclaration>,
}

/// The Matrix variant of a file: what a Nexus remembers, in five sections.
///
/// The records it keeps; the changes it makes, each answered by the n-th
/// answer, as an Emission's n-th outcome is its n-th emission's; and the
/// types they carry. What returns for a record kept is the standard
/// `Answer`; what returns for a change is the `Result` of its answer or
/// `Unremembered`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    /// Where imported names come from.
    pub imports: Vec<Import>,
    /// The records kept.
    pub records: Vec<Entry>,
    /// The changes made, each a type of its own.
    pub changes: Vec<Entry>,
    /// The answers, in the order of the changes.
    pub answers: Vec<Entry>,
    /// The types the records, changes and answers carry.
    pub types: Vec<TypeDeclaration>,
}

/// An entry of a Matrix section that holds types by name: a type declared in
/// place, or a name the file imports or declares elsewhere, such as a record
/// of an imported type, or the standard `Answer` for a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A type declared where it is listed: `Watch.{ FlowId FilePath }`.
    Declared(TypeDeclaration),
    /// A name the file imports or declares in its types: `Observed`.
    Named(Name),
}

/// The emission variant of a file: what a Nexus sends into the world, each
/// emission one external call, whose type is `Emission`, and what the
/// translator observed of each, whose type is `Outcome`. The n-th outcome is
/// the n-th emission's; an outcome past the last emission pairs with none.
/// A bare emission naming no type of the file carries a unit of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emission {
    /// Where imported names come from.
    pub imports: Vec<Import>,
    /// The variants of the emission type `Emission`.
    pub emissions: Vec<Variant>,
    /// The variants of the outcome type `Outcome`.
    pub outcomes: Vec<Variant>,
    /// The types the emissions and outcomes carry.
    pub types: Vec<TypeDeclaration>,
}

/// The process variant of a file: each process a Nexus holds, and the types
/// its outcomes carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process {
    /// Where imported names come from.
    pub imports: Vec<Import>,
    /// The processes, each named for what it is born of.
    pub processes: Vec<ProcessDeclaration>,
    /// The types the outcomes carry.
    pub types: Vec<TypeDeclaration>,
}

/// One process: what it is born of, a call or a record or a process given,
/// whose name it bears; the configured values moved into it at its birth;
/// what it gives; and what it ends in. A process that ends one way declares
/// no outcome: `Report.{ [] [ Reported Watch ] Reporting }`,
/// `Subscribe.{ [] [ Recall Subscribed ] }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessDeclaration {
    /// What the process is born of.
    pub name: Name,
    /// The configured values moved into it at its birth.
    pub configured: Vec<Reference>,
    /// What it gives.
    pub gifts: Vec<Reference>,
    /// What it ends in, when it ends more than one way.
    pub outcome: Option<Reference>,
}

/// An import: a source and the names taken from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Import {
    /// One name from a source: `:flow_ethos:message:Type` from a crate, or `signal:Total` from a sibling.
    One(Source, Imported),
    /// Several names from a source: `:protos:[ Text Integer ]` from a crate, or `signal:[ Input Output ]` from a sibling.
    Many(Source, Vec<Imported>),
}

/// An imported name: the ethos name and the source's own name for it, the same unless written `Ethos.Source`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The name as ethos writes it.
    pub name: Name,
    /// The name the source gives it, which the generated Rust writes.
    pub emitted: Name,
}

/// A named type or trait, or a vector or a map written with its own enclosure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reference {
    /// A reference with an optional source and angled arguments.
    Named(NamedReference),
    /// A vector, with exactly one element type.
    Vector(Box<Reference>),
    /// A map, with exactly two types: its key, then its value.
    Map(Box<[Reference; 2]>),
    /// A vector element, or a map key or value, declared in place: downstream type operations see its name.
    Inline(Box<InlineDeclaration>),
}

/// The declaration of a vector's element or a map's key or value, and the local name by which it is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineDeclaration {
    reference: NamedReference,
    declaration: TypeDeclaration,
}

/// The capabilities for inspecting a type or trait reference.
pub trait ReferenceAccess {
    /// The named reference, when the type is written with a name.
    fn named(&self) -> Option<&NamedReference>;
    /// The types supplied to this reference, including a vector's element type
    /// and a map's key and value types.
    fn arguments(&self) -> &[Reference];
    /// The reference name, or the name of the vector or map constructor.
    fn title(&self) -> &str;
}

impl ReferenceAccess for Reference {
    fn named(&self) -> Option<&NamedReference> {
        match self {
            Self::Named(reference) => Some(reference),
            Self::Inline(inline) => Some(&inline.reference),
            Self::Vector(_) | Self::Map(_) => None,
        }
    }

    fn arguments(&self) -> &[Reference] {
        match self {
            Self::Named(reference) => &reference.arguments,
            Self::Inline(_) => &[],
            Self::Vector(element) => std::slice::from_ref(element.as_ref()),
            Self::Map(entry) => entry.as_slice(),
        }
    }

    fn title(&self) -> &str {
        match self {
            Self::Named(reference) => reference.name.as_ref(),
            Self::Inline(inline) => inline.reference.name.as_ref(),
            Self::Vector(_) => Intrinsic::Vector.name(),
            Self::Map(_) => Intrinsic::Map.name(),
        }
    }
}

/// A type or trait written by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedReference {
    /// An inline source qualifying the name: a crate, `:protos:Error`, or a sibling, `custom:Name`.
    pub source: Option<Source>,
    /// The name referred to.
    pub name: Name,
    /// The arguments in angle brackets: `Result<Integer SinkError>`.
    pub arguments: Vec<Reference>,
}

/// The identity of a type or a trait: its name and its constraints, written as one head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The name.
    pub name: Name,
    /// The constraints, one per parameter the Rust needs.
    pub constraints: Vec<Constraint>,
}

/// A constraint: a trait, or a bracket of traits, bounding one parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Constraint {
    /// One trait: `Serializable`.
    One(Reference),
    /// A bracket of traits: `[Clonable Sendable]`.
    Many(Vec<Reference>),
}

/// A position of a struct: a reference to a type, or a type declared in
/// place, `Brief.String`, which the position then holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position {
    /// A type named: `Voice`, `⟦ Event ⟧`.
    Referenced(Reference),
    /// A type declared where it is used: `State.[ Running Ended ]`.
    Declared(TypeDeclaration),
}

/// A type declaration: a struct of positions, an enum of variants, or an alias.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeDeclaration {
    /// A headed brace: the positions in order.
    Struct(Identity, Vec<Position>),
    /// A headed bracket: the variants.
    Enum(Identity, Vec<Variant>),
    /// A headed bare: the aliased type.
    Alias(Identity, Reference),
    /// A headed parenthesis: an enum a datom adds variants to while the
    /// Nexus runs, `Role.( Direction.Domain Design.Domain )`.
    OpenEnum(Identity, OpenEnumeration),
}

/// The variants an open enum holds from the start, and what every
/// variant carries, the added ones too: one type, or nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenEnumeration {
    /// The variants held from the start, in their order.
    pub names: Vec<Name>,
    /// The one type every variant carries, if they carry one.
    pub carried: Option<Reference>,
}

/// The trait whose capability lists an open enum's variants as written.
pub trait VariantListing {
    /// Each name, carrying the type if one is carried.
    fn variants(&self) -> Vec<Variant>;
}

impl VariantListing for OpenEnumeration {
    fn variants(&self) -> Vec<Variant> {
        self.names
            .iter()
            .map(|name| match &self.carried {
                Some(carried) => Variant::Typed(name.clone(), carried.clone()),
                None => Variant::Bare(name.clone()),
            })
            .collect()
    }
}

/// A variant of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Carrying nothing: `Closed`.
    Bare(Name),
    /// Carrying one type: `Acquire.LockRequest`.
    Typed(Name, Reference),
    /// Carrying an inline struct, a tuple variant: `Node.{ Tree Tree }`.
    Struct(Name, Vec<Position>),
    /// Carrying an inline enum, a nested enum type: `Trait.[ A B ]`.
    Enum(Name, Vec<Variant>),
}

/// A trait declaration: capabilities emitted as one Rust trait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitDeclaration {
    /// Its identity: the name and the constraints.
    pub identity: Identity,
    /// Its definition.
    pub body: TraitBody,
}

/// The definition of a trait: simple, a bracket of capabilities; or complex, a brace of four brackets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraitBody {
    /// `Name.[ capabilities ]`.
    Simple(Vec<Capability>),
    /// `Name.{ [ supertraits ] [ associated types ] [ associated constants ] [ capabilities ] }`.
    Complex {
        /// The traits it extends.
        supertraits: Vec<Reference>,
        /// Its associated types.
        types: Vec<AssociatedType>,
        /// Its associated constants.
        constants: Vec<AssociatedConstant>,
        /// Its capabilities.
        capabilities: Vec<Capability>,
    },
}

/// An associated type of a trait, with the traits bounding it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociatedType {
    /// The name.
    pub name: Name,
    /// The bounds: `Item<Serializable>`.
    pub bounds: Vec<Reference>,
}

/// An associated constant of a trait: its name and its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociatedConstant {
    /// The upper-case name.
    pub name: Name,
    /// The type.
    pub ty: Reference,
}

/// A capability: a function a trait has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capability {
    /// The name.
    pub name: Name,
    /// Who is called.
    pub receiver: Receiver,
    /// What it takes and what it yields.
    pub signature: Signature,
}

/// A capability's signature: a yield bracket alone, or a brace of inputs and yield.
///
/// The yield bracket holds one type or none; an empty one, `name.[]` or
/// `name.{ [ inputs ] [] }`, yields nothing, and the method returns unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signature {
    /// `name.[ Yield ]`, or `name.[]`.
    Yielding(Option<Reference>),
    /// `name.{ [ inputs ] [ Yield ] }`, or `name.{ [ inputs ] [] }`.
    Taking(Vec<Reference>, Option<Reference>),
}

/// Who a capability is called on, said by its separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receiver {
    /// `.` takes self.
    Shared,
    /// `!` takes mutable self.
    Mutable,
    /// `:` takes no self.
    Static,
}

/// An association: a type, by its identity, bears traits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Association {
    /// The type's identity.
    pub identity: Identity,
    /// The traits it bears.
    pub traits: Vec<Reference>,
}

// ---------------------------------------------------------------------------
// The text layer: the canonical form
// ---------------------------------------------------------------------------

/// The canonical text of a file, and the seam where the sweet form was opened into braces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canonical {
    /// The braced form the reader sees.
    pub text: String,
    /// The bytes inserted after the head, empty when the text was already canonical.
    pub seam: Extent,
}

/// Text awaiting the one conversion to an Ethos value.
pub struct Potential<T>(pub String, PhantomData<fn() -> T>);

impl<T> From<&str> for Potential<T> {
    fn from(text: &str) -> Self {
        Self(text.to_owned(), PhantomData)
    }
}

impl<T> From<String> for Potential<T> {
    fn from(text: String) -> Self {
        Self(text, PhantomData)
    }
}

// ---------------------------------------------------------------------------
// Resolution: what a name names
// ---------------------------------------------------------------------------

/// The names known without import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intrinsic {
    /// Rust's owned string.
    String,
    /// `protos::Integer`.
    Integer,
    /// `protos::Decimal`.
    Decimal,
    /// `protos::Boolean`.
    Boolean,
    /// `Vec`.
    Vector,
    /// `BTreeMap`.
    Map,
    /// `Option`.
    Option,
    /// `Result`.
    Result,
    /// `signal::Stream`: the state a stream opens with, then each change.
    Stream,
    /// `Self`.
    Itself,
    /// `Sized`, the bound every corporate type bears.
    Sized,
}

/// What a name resolves to in a scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// An intrinsic, written fully qualified.
    Intrinsic(Intrinsic),
    /// An imported name, written as the source's path and the source's name.
    Imported(Source, Name),
    /// A type declared in this file, written bare.
    Type(Name),
    /// A trait declared in this file, written bare.
    Trait(Name),
    /// The parameter bounded by the enclosing identity's constraint at this index.
    Parameter(Integer),
    /// More than one enclosing parameter has this name among its bounds.
    ///
    /// A body reference cannot say which parameter it means, even when the
    /// constraints differ as whole groups.
    Ambiguous(Name),
    /// An associated type of the enclosing trait, written `Self::Name`.
    Associated(Name),
    /// A name nothing declares.
    Undeclared,
}

/// What a reference is asked to be: a type in a type position, a trait in a bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A type: a position, an alias, an input, a yield, an argument.
    Type,
    /// A trait: a constraint, a supertrait, a bound, an association.
    Trait,
}

/// The scope a reference resolves in: the file, the identity and associated
/// types of the enclosing declaration, and the files beside it.
#[derive(Clone, Copy, Debug)]
pub struct Scope<'a> {
    /// The file whose imports and declarations are in scope.
    pub file: &'a File,
    /// The enclosing identity, whose single-trait constraints name parameters.
    pub identity: Option<&'a Identity>,
    /// The enclosing trait's associated types.
    pub associated: &'a [AssociatedType],
    /// The files beside the file, where a name imported from a sibling is
    /// resolved; none where the file was read from text alone, and its
    /// sibling names are left unresolved.
    pub siblings: Option<&'a Nexus>,
}

// ---------------------------------------------------------------------------
// Traits
// ---------------------------------------------------------------------------

/// The trait whose capability prints an ethos file in the sweet form, each section in protos' canonical vertical print.
pub trait Printable {
    /// The canonical print.
    fn print(&self) -> String;
}

/// The trait whose capability yields the canonical form of an ethos text.
pub trait Canonicalizable {
    /// Open the sweet form into the braced form; the text is delineated to find its head.
    fn canonicalize(&self) -> Result<Canonical, protos::Error>;
}

/// The trait whose capability maps an extent of the canonical text back onto the source text.
pub trait Resituating {
    /// Map an extent across the seam.
    fn resituate(&self, extent: Extent) -> Extent;
}

/// The trait whose capability yields the ethos name of a value.
pub trait Named {
    /// The name as ethos writes it.
    fn name(&self) -> &'static str;
}

/// The trait whose static capability identifies a variant from its ethos name, walking the variants.
pub trait Identifiable: Sized {
    /// Identify the variant named.
    fn identify(name: &str) -> Option<Self>;
}

/// The trait whose static capability names the variant that replaced a retired name.
pub trait Succeeding: Sized {
    /// The successor of the retired name, if it is one.
    fn successor(name: &str) -> Option<Self>;
}

/// The trait whose capability yields which variant of [`File`] a value is.
pub trait Rooted {
    /// The head the file is written under.
    fn root(&self) -> Root;
}

/// The trait whose capability resolves a name to what it names.
pub trait Resolving {
    /// Resolve a name.
    fn resolve(&self, name: &Name) -> Resolution;
}

/// The trait whose capability checks a whole file and generates its Rust module.
pub trait Generating {
    /// The formatted Rust text, or the whole-file error that prevents generation.
    fn generate(&self) -> Result<String, Error>;
}

/// The trait whose capability checks a whole file without generating it.
///
/// A file read from text alone has no directory: the names it imports from a
/// sibling are left unresolved until it is checked among its siblings.
pub trait Validating {
    /// The whole-file error that would prevent generation, if any.
    fn validate(&self) -> Result<(), Error>;
}

/// The trait whose capability checks a whole file among the files beside it,
/// resolving every name it imports from a sibling.
pub trait Neighbouring {
    /// The whole-file error that would prevent generation, an unknown
    /// sibling or a name it does not have among them, if any.
    fn validate_among(&self, siblings: &Nexus) -> Result<(), Error>;
}

/// The trait whose capability situates an error in the source text it was raised from.
pub trait Locating {
    /// The line and column, counted from one, where the error lies: a
    /// structural error at its extent, a conceptual one at the start of the
    /// structure its path names.
    fn locate(&self, error: &Error) -> Location;
}

/// The trait whose capability actualizes Ethos text into its conceptual value.
pub trait Actualizing<T> {
    type Error;
    fn actualize(&self) -> Result<T, Self::Error>;
}

/// The conversion from Protos structure to an Ethos concept.
pub trait Ethosizable<T> {
    type Error;
    fn ethosize(&self) -> Result<T, Self::Error>;
}

/// The trait whose capability yields a conceptual error's path and places it below a child.
pub trait Pathed {
    /// The path from the root form to this error.
    fn path(&self) -> &[Integer];
    /// Prepend a child position to the path.
    fn within(self, index: Integer) -> Self;
}

/// The trait whose capability places a result's error under a child index.
pub trait Placing {
    /// Prepend the index to the error's path.
    fn place(self, index: Integer) -> Self;
}

/// The trait whose capability constructs a situated conceptual error.
pub trait ConceptualErroring {
    /// Construct the error from its path and problem.
    fn conceptual(integer_vector: Vec<Integer>, problem: Problem) -> Self;
}

/// The trait whose capability constructs an arity problem.
pub trait ArityProblem {
    /// Construct the problem from expected and actual arity.
    fn arity(first_integer: Integer, second_integer: Integer) -> Self;
}

// ---------------------------------------------------------------------------
// Error interactions
// ---------------------------------------------------------------------------

impl crate::Pathed for Error {
    fn path(&self) -> &[Integer] {
        match self {
            Error::Structural(_) => &[],
            Error::Conceptual(data) => &data.integer_vector,
        }
    }

    fn within(self, index: Integer) -> Self {
        match self {
            Error::Structural(error) => Error::Structural(error),
            Error::Conceptual(mut data) => {
                data.integer_vector.insert(0, index);
                Error::Conceptual(data)
            }
        }
    }
}

impl ConceptualErroring for Error {
    fn conceptual(integer_vector: Vec<Integer>, problem: Problem) -> Self {
        Self::Conceptual(Conceptual_Data {
            integer_vector,
            problem,
        })
    }
}

impl ArityProblem for Problem {
    fn arity(first_integer: Integer, second_integer: Integer) -> Self {
        Self::Arity(Arity_Data {
            first_integer,
            second_integer,
        })
    }
}

impl From<protos::Error> for Error {
    fn from(error: protos::Error) -> Self {
        Error::Structural(Structural_Error {
            extent: error.extent,
            problem: error.problem,
        })
    }
}

impl<T> Placing for Result<T, Error> {
    fn place(self, index: Integer) -> Self {
        match self {
            Ok(value) => Ok(value),
            Err(error) => Err(error.within(index)),
        }
    }
}

// ---------------------------------------------------------------------------
// Root and Intrinsic: named, identified by walking the variants
// ---------------------------------------------------------------------------

impl Named for Root {
    fn name(&self) -> &'static str {
        match self {
            Root::Library => "Library",
            Root::Signal => "Signal",
            Root::Matrix => "Matrix",
            Root::Emission => "Emission",
            Root::Process => "Process",
        }
    }
}

impl Identifiable for Root {
    fn identify(name: &str) -> Option<Self> {
        for root in [
            Root::Library,
            Root::Signal,
            Root::Matrix,
            Root::Emission,
            Root::Process,
        ] {
            if root.name() == name {
                return Some(root);
            }
        }
        None
    }
}

impl Succeeding for Root {
    /// Both former heads are retired; neither is read as a Matrix file.
    fn successor(name: &str) -> Option<Self> {
        if matches!(name, "Memory" | "Sema") {
            Some(Root::Matrix)
        } else {
            None
        }
    }
}

impl Rooted for File {
    fn root(&self) -> Root {
        match self {
            File::Library(_) => Root::Library,
            File::Signal(_) => Root::Signal,
            File::Matrix(_) => Root::Matrix,
            File::Emission(_) => Root::Emission,
            File::Process(_) => Root::Process,
        }
    }
}

impl Named for Intrinsic {
    fn name(&self) -> &'static str {
        match self {
            Intrinsic::String => "String",
            Intrinsic::Integer => "Integer",
            Intrinsic::Decimal => "Decimal",
            Intrinsic::Boolean => "Boolean",
            Intrinsic::Vector => "Vector",
            Intrinsic::Map => "Map",
            Intrinsic::Option => "Option",
            Intrinsic::Result => "Result",
            Intrinsic::Stream => "Stream",
            Intrinsic::Itself => "Self",
            Intrinsic::Sized => "Sized",
        }
    }
}

impl Identifiable for Intrinsic {
    fn identify(name: &str) -> Option<Self> {
        for declared in BUILTIN_NAMES.iter() {
            if declared.0 != name {
                continue;
            }
            for intrinsic in [
                Intrinsic::String,
                Intrinsic::Integer,
                Intrinsic::Decimal,
                Intrinsic::Boolean,
                Intrinsic::Vector,
                Intrinsic::Map,
                Intrinsic::Option,
                Intrinsic::Result,
                Intrinsic::Stream,
                Intrinsic::Itself,
                Intrinsic::Sized,
            ] {
                if intrinsic.name() == name {
                    return Some(intrinsic);
                }
            }
        }
        None
    }
}

/// The names `builtins.ethos` declares, read once.
static BUILTIN_NAMES: LazyLock<Vec<Name>> = LazyLock::new(<Vec<Name> as Declaring>::declared);

/// The trait whose static capability reads the built-in names from the file that declares them.
///
/// The file is read through the reader into a [`File`] and conceived, not
/// checked: in it the built-ins are not in scope, its names are only variant
/// names carrying nothing, and checking would refuse `Self` as a variant. It
/// panics only on a file the `builtins_file_declares_the_builtins` test refuses.
trait Declaring: Sized {
    /// The variant names of the one enum the file declares, whatever its name.
    fn declared() -> Self;
}

impl Declaring for Vec<Name> {
    fn declared() -> Self {
        let file = match Potential::<File>::from(include_str!("../builtins.ethos")).actualize() {
            Ok(file) => file,
            Err(_) => panic!("builtins.ethos does not read"),
        };
        let File::Library(library) = file else {
            panic!("builtins.ethos is not a Library");
        };
        let Ok([TypeDeclaration::Enum(_, variants)]) =
            <[TypeDeclaration; 1]>::try_from(library.types)
        else {
            panic!("builtins.ethos declares other than one enum");
        };
        let mut names = Vec::new();
        for variant in variants {
            match variant {
                Variant::Bare(name) => names.push(name),
                _ => panic!("a built-in carries something"),
            }
        }
        names
    }
}

pub use nexus::{Assembled, Assembling, Module, Nexus, Refusal, Verifying};

// ---------------------------------------------------------------------------
// Passes: implementation below, each module named for its pass
// ---------------------------------------------------------------------------

mod actualization;
mod canonicalization;
mod checking;
mod conception;
mod generation;
mod location;
mod nexus;
mod printing;
mod protosization;
mod sectioning;
mod signature;

#[cfg(test)]
mod behavior {
    use super::{
        Actualizing, Canonicalizable, Error, File, Generating, Identifiable, Identity, Intrinsic,
        Library, Name, Named, Potential, Problem, Reference, TypeDeclaration, Variant,
    };
    use protos::{Extent, ExtentAccess, PositionAccess, Protosizable, Textualizable};

    #[test]
    fn builtins_file_declares_the_builtins() {
        let file = match Potential::<File>::from(include_str!("../builtins.ethos")).actualize() {
            Ok(file) => file,
            Err(_) => panic!("builtins.ethos reads"),
        };
        let File::Library(library) = file else {
            panic!("builtins.ethos is a Library");
        };
        assert!(library.imports.is_empty());
        assert!(library.traits.is_empty());
        assert!(library.associations.is_empty());
        assert_eq!(library.types.len(), 1);
        let TypeDeclaration::Enum(identity, variants) = &library.types[0] else {
            panic!("builtins.ethos declares an enum");
        };
        assert_eq!(identity.name.as_ref(), "Builtin");
        assert!(identity.constraints.is_empty());
        let mut declared = Vec::new();
        for variant in variants {
            let Variant::Bare(name) = variant else {
                panic!("every built-in is a unit variant");
            };
            declared.push(name.clone());
        }
        assert_eq!(declared, *super::BUILTIN_NAMES);
        assert_eq!(declared.len(), 9);
    }

    #[test]
    fn every_declared_builtin_has_its_intrinsic_and_vector_and_map_are_not_one() {
        for name in super::BUILTIN_NAMES.iter() {
            let Some(intrinsic) = Intrinsic::identify(name.as_ref()) else {
                panic!("{} has no intrinsic", name.as_ref());
            };
            assert_eq!(intrinsic.name(), name.as_ref());
        }
        assert_eq!(Intrinsic::identify("Self"), Some(Intrinsic::Itself));
        assert_eq!(Intrinsic::identify("Vector"), None);
        assert_eq!(Intrinsic::identify("Map"), None);
    }

    #[test]
    fn library_record_generates_named_datom_fields() {
        let file = match Potential::<File>::from("Library [] [ Record.{ String Integer } ] [] []")
            .actualize()
        {
            Ok(file) => file,
            Err(_) => panic!("approved Library record reads"),
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(_) => panic!("approved Library record generates"),
        };
        // The emitted derive list wraps across lines once it is long enough,
        // so the assertion is on the set it names, not on where it breaks.
        let derives: String = rust.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(derives.contains(
            "#[derive(rkyv::Archive,rkyv::Serialize,rkyv::Deserialize,Clone,Debug,PartialEq,Eq,Hash)]#[cfg_attr(feature=\"datom\",derive(datom_codec::Datomizable,datom_codec::Compositional))]"
        ));
        assert!(rust.contains("pub string: alloc::string::String"));
        assert!(rust.contains("pub integer: i64"));
    }

    /// Every root carries its types alike: rkyv always, the datom derives
    /// behind the `datom` feature, so any type can cross the wire and a
    /// Nexus compiles its whole contract without datom-codec.
    #[test]
    fn every_root_archives_and_gates_its_datom_derives() {
        let carried = "#[derive(rkyv::Archive,rkyv::Serialize,rkyv::Deserialize,Clone,Debug,PartialEq,Eq,Hash)]#[cfg_attr(feature=\"datom\",derive(datom_codec::Datomizable,datom_codec::Compositional))]";
        for source in [
            "Library [] [ Record.{ String Integer } ] [] []",
            "Signal [] [ Ask.{ String Integer } ] [ Told ] []",
            "Matrix [] [ Record.{ String Integer } ] [] [] []",
            "Emission [] [ Do.{ String Integer } ] [ Done ] []",
        ] {
            let file = match Potential::<File>::from(source).actualize() {
                Ok(file) => file,
                Err(_) => panic!("{source} reads"),
            };
            let rust = match file.generate() {
                Ok(rust) => rust,
                Err(_) => panic!("{source} generates"),
            };
            let derives: String = rust.chars().filter(|c| !c.is_whitespace()).collect();
            let declared =
                derives.matches("pubstruct").count() + derives.matches("pubenum").count();
            assert!(declared > 0, "{source} declares a type");
            assert_eq!(
                derives.matches(carried).count(),
                declared,
                "{source}: {rust}"
            );
        }
    }

    #[test]
    fn approved_declared_and_inline_payloads_generate_named_fields() {
        let source = "Library [] [ Generation.{ String String } FilePath.String SyntaxError.⟦ FilePath ⟧ GenerationFailure.[ SyntaxError Unwritable ] Lock.{ String } LockRejection.[ DuplicateName.Lock PathOverlap.{ Lock Lock } ] ] [] []";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => {
                let canonical = source.to_owned().canonicalize().unwrap();
                panic!(
                    "approved payload examples read: {:?}",
                    canonical.text.protosize()
                )
            }
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(_) => panic!("approved payload examples generate"),
        };
        assert!(rust.contains("pub first_string: alloc::string::String"));
        assert!(rust.contains("pub second_string: alloc::string::String"));
        assert!(rust.contains("SyntaxError(SyntaxError)"));
        assert!(rust.contains("PathOverlap(PathOverlap_Data)"));
        assert!(rust.contains("pub first_lock: Lock"));
        assert!(rust.contains("pub second_lock: Lock"));
    }

    #[test]
    fn library_traits_generate_trait_surfaces() {
        let source = "Library [ :std:[ Clonable Sendable Serializable ] ] [ SinkError.[ Closed Full ] Sink.{ String } ] [ Fillable.[ push!{ [ Serializable ] [ Result<Integer SinkError> ] } drain![ ⟦ String ⟧ ] create:[ Self ] ] Streamable.{ [ Fillable ] [ Item<Serializable> ] [ CAPACITY.Integer ] [ next![ Option<Item> ] ] } Processable<[Clonable Sendable] Serializable>.[ process.[ String ] ] ] [ Sink.[ Fillable ] ]";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => {
                let canonical = source.to_owned().canonicalize().unwrap();
                panic!("approved traits read: {:?}", canonical.text.protosize())
            }
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(_) => panic!("approved traits generate"),
        };
        assert!(rust.contains("pub trait Fillable"));
        assert!(rust.contains("fn push<N: std::Serializable>("));
        assert!(rust.contains("fn create() -> Self"));
        assert!(rust.contains("pub trait Streamable"));
        assert!(rust.contains("type Item"));
        assert!(rust.contains("const CAPACITY"));
        assert!(rust.contains("pub trait Processable"));
    }

    #[test]
    fn regenerate_cli_contract() {
        let source = include_str!("../ethos-zero.ethos");
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(Error::Conceptual(_)) => panic!("CLI conceptual generation failure"),
            Err(_) => panic!("CLI structural error"),
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(_) => panic!("CLI contract generates"),
        };
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/src/ethos-zero.rs"),
            rust,
        )
        .expect("generated contract writes");

        let source = include_str!("../error.ethos");
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("error schema reads"),
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(Error::Conceptual(_)) => panic!("error schema conceptual generation failure"),
            Err(Error::Structural(_)) => panic!("error schema structural generation failure"),
        };
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/error.rs"), rust)
            .expect("generated error module writes");
    }

    #[test]
    fn regenerate_library_fixtures() {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut paths = Vec::new();
        for directory in ["fixtures", "fixtures/print"] {
            for entry in
                std::fs::read_dir(format!("{root}/{directory}")).expect("fixture directory")
            {
                paths.push(entry.expect("fixture entry").path());
            }
        }
        for path in paths {
            if path.extension().and_then(|open_enum| open_enum.to_str()) != Some("ethos") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("fixture source");
            let file = match Potential::<File>::from(source).actualize() {
                Ok(file) => file,
                Err(Error::Conceptual(_)) => panic!("{} does not read", path.display()),
                Err(Error::Structural(_)) => panic!("{} is structurally invalid", path.display()),
            };
            let rust = file
                .generate()
                .unwrap_or_else(|_| panic!("{} generates", path.display()));
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("fixture stem");
            std::fs::write(format!("{root}/tests/generated/{stem}.rs"), rust)
                .expect("generated fixture writes");
        }
    }

    #[test]
    fn regenerate_nexus_fixtures() {
        use crate::{Assembling, Module, Nexus};

        let root = env!("CARGO_MANIFEST_DIR");
        for name in ["tally", "claude-harness"] {
            let directory = format!("{root}/fixtures/nexus/{name}");
            let mut paths = Vec::new();
            for entry in std::fs::read_dir(&directory).expect("fixture directory") {
                paths.push(entry.expect("fixture entry").path());
            }
            paths.sort();
            let mut modules = Vec::new();
            for path in paths {
                let source = std::fs::read_to_string(&path).expect("fixture source");
                let file = match Potential::<File>::from(source).actualize() {
                    Ok(file) => file,
                    Err(_) => panic!("{} does not read", path.display()),
                };
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .expect("fixture stem")
                    .to_owned();
                modules.push(Module { stem, file });
            }
            let nexus = Nexus {
                modules,
                beside: Vec::new(),
            };
            let assembled = match nexus.assemble() {
                Ok(assembled) => assembled,
                Err(refusal) => panic!("{name} generates: {refusal:?}"),
            };
            for module in assembled {
                std::fs::write(
                    format!("{root}/tests/generated/nexus/{name}/{}.rs", module.stem),
                    module.rust,
                )
                .expect("generated nexus module writes");
            }
        }
    }

    #[test]
    fn canonical_ascent_round_trips_nonempty_library_and_signal() {
        let library = "Library [ :crate:[ Capability ] :external:[ Vector ] ] [ FilePath.String SyntaxError.⟦ FilePath ⟧ External.:external:Vector<FilePath> Record.{ ⟦ Option<String> ⟧ Result<String Integer> } State.[ Idle Busy ] ] [ Fillable.[ fill!{ [ Capability ] [ Result<String Integer> ] } ] Processable<[Clonable Sendable] Serializable>.[ process.[ String ] ] ] [ Record.[ Fillable ] ]";
        let signal = "Signal [ :datom_codec:[ Error Path ] ] [ Generate.Generation ] [ Generated.String Malformed.Error ] [ Generation.{ String String } ]";
        for source in [library, signal] {
            let file = match Potential::<File>::from(source).actualize() {
                Ok(file) => file,
                Err(_) => panic!("approved source reads"),
            };
            let canonical = file.protosize().textualize();
            let repeated = match Potential::<File>::from(canonical).actualize() {
                Ok(file) => file,
                Err(_) => panic!("ascent reads"),
            };
            assert_eq!(file, repeated);
        }
    }

    #[test]
    fn matrix_has_imports_records_changes_answers_and_types() {
        let source = "Matrix [ :crate:[ Handle ] ] [ Record.{ Handle String } ] [] [] []";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("approved Matrix reads"),
        };
        assert!(matches!(file, File::Matrix(_)));
        let repeated = match Potential::<File>::from(file.protosize().textualize()).actualize() {
            Ok(file) => file,
            Err(_) => panic!("Matrix ascent reads"),
        };
        assert_eq!(file, repeated);
    }

    #[test]
    fn emission_reads_its_four_sections_and_ascends() {
        let source = "Emission [ :signal_herdr:signal:[ Input Output ] ] [ Command.{ Verb ⟦ Argument ⟧ } ] [ Outcome.[ Done Refused.Integer ] ] [ Verb.[ List Show ] Argument.[ Name.String Quiet ] ]";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("approved Emission reads"),
        };
        assert!(matches!(file, File::Emission(_)));
        let repeated = match Potential::<File>::from(file.protosize().textualize()).actualize() {
            Ok(file) => file,
            Err(_) => panic!("Emission ascent reads"),
        };
        assert_eq!(file, repeated);
    }

    #[test]
    fn retired_matrix_heads_are_refused_with_the_successor() {
        for source in ["Memory [] [] [] [] []", "Sema [] [ Record.{ String } ]"] {
            match Potential::<File>::from(source).actualize() {
                Err(Error::Conceptual(data)) => {
                    assert_eq!(data.integer_vector, vec![0]);
                    assert_eq!(data.problem, Problem::Renamed("Matrix".to_owned()));
                }
                _ => panic!("{source} is refused at its head"),
            }
        }
    }

    #[test]
    fn operation_and_fragment_heads_are_not_roots() {
        for source in [
            "Operation [] [ Do ] [ Done ] []",
            "Types [ Topic.String ]",
            "Traits [ Knows.[] ]",
            "SelfContainedLibrary [ Topic.String ] [] []",
        ] {
            match Potential::<File>::from(source).actualize() {
                Err(Error::Conceptual(data)) => {
                    assert_eq!(data.integer_vector, vec![0]);
                    assert_eq!(data.problem, Problem::Root);
                }
                _ => panic!("{source} is refused at its head"),
            }
        }
    }

    #[test]
    fn constrained_data_declarations_are_rejected() {
        let source = "Library [] [ Box<Sized>.{ String } ] [] []";
        assert!(matches!(
            Potential::<File>::from(source).actualize(),
            Err(Error::Conceptual(_))
        ));
    }

    #[test]
    fn actualization_retains_legacy_shape_but_validation_refuses_it() {
        use crate::Validating;

        let source = "Library [] [ Alias.Vector<Vector<String>> ] [] []";
        let file = Potential::<File>::from(source).actualize().unwrap();
        let File::Library(library) = &file else {
            panic!("library expected");
        };
        assert!(matches!(
            library.types[0],
            TypeDeclaration::Alias(_, Reference::Named(_))
        ));
        let error = file.validate().unwrap_err();
        assert_eq!(file.generate().unwrap_err(), error);
        let Error::Conceptual(error) = error else {
            panic!("undeclared vector refused during validation: {source}");
        };
        assert_eq!(error.integer_vector, [1, 1, 0, 1]);
        assert_eq!(error.problem, Problem::Undeclared("Vector".to_owned()));

        let file = Potential::<File>::from("Library [] [ Alias.⟦ ⟦ String ⟧ ⟧ ] [] []")
            .actualize()
            .unwrap();
        file.validate().unwrap();
        let File::Library(white) = file else {
            panic!("library expected");
        };
        assert!(matches!(
            &white.types[0],
            TypeDeclaration::Alias(_, Reference::Vector(element))
                if matches!(element.as_ref(), Reference::Vector(_))
        ));

        let file = Potential::<File>::from(
            "Library [ :external:Vector ] [ Alias.Vector<⟦ String ⟧> ] [] []",
        )
        .actualize()
        .unwrap();
        file.validate().unwrap();
        let File::Library(shadowed) = file else {
            panic!("library expected");
        };
        assert!(matches!(
            &shadowed.types[0],
            TypeDeclaration::Alias(_, Reference::Named(reference))
                if reference.name.as_ref() == "Vector"
                && matches!(reference.arguments.as_slice(), [Reference::Vector(_)])
        ));
    }

    #[test]
    fn manually_constructed_constrained_data_is_rejected_before_generation() {
        use crate::{Constraint, NamedReference, Reference, Scope, checking::Checkable};

        let file = File::Library(Library {
            imports: vec![],
            types: vec![TypeDeclaration::Struct(
                Identity {
                    name: Name("Box".into()),
                    constraints: vec![Constraint::One(Reference::Named(NamedReference {
                        source: None,
                        name: Name("Sized".into()),
                        arguments: vec![],
                    }))],
                },
                vec![],
            )],
            traits: vec![],
            associations: vec![],
        });
        let scope = Scope {
            file: &file,
            identity: None,
            associated: &[],
            siblings: None,
        };
        assert!(matches!(file.check(&scope), Err(Error::Conceptual(_))));
    }

    #[test]
    fn nested_inline_data_names_include_ancestry_after_the_first_level() {
        let source = "Library [] [ Outer.[ A.[ X.{ String } Y ] B.[ X.{ Integer } Y ] ] Rejection.[ DuplicateName PathOverlap.{ String String } ] ] [] []";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("nested collision source reads"),
        };
        let rust = match file.generate() {
            Ok(rust) => rust,
            Err(_) => panic!("nested collision source generates"),
        };
        assert!(rust.contains("struct A_Data_X_Data"));
        assert!(rust.contains("struct B_Data_X_Data"));
        assert!(rust.contains("struct PathOverlap_Data"));
        syn::parse_file(&rust).expect("generated nested data is Rust");
    }

    #[test]
    fn conceptual_errors_preserve_the_bad_declaration_path() {
        let source = "Library.{ [] [ Bad ] [] [] }";
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => assert_eq!(data.integer_vector, vec![1, 1, 0]),
            _ => panic!("bad declaration must retain its section and child path"),
        }
    }

    #[test]
    fn sweet_structural_errors_resituate_to_the_authored_source() {
        let source = "Library\n[]\n[ Record.{ String ]\n[]\n[]";
        match Potential::<File>::from(source).actualize() {
            Err(Error::Structural(data)) => {
                assert_eq!(data.extent, Extent::from_offsets(29, 29));
                assert_eq!(source.as_bytes()[data.extent.start().get()], b']');
            }
            _ => panic!("expected structural error"),
        }
    }

    #[test]
    fn public_file_protosization_has_the_shared_exact_canonical_extents() {
        let source = "Library [] [ Alias.⟦ Option<String> ⟧ Record.{ ⟦ Option<String> ⟧ Result<String Integer> } ] [ Processable<[Clonable Sendable] Serializable>.[ process.[ String ] ] ] []";
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("generic source reads"),
        };
        let projected = file.protosize();
        let canonical = projected.textualize();
        let reparsed = canonical.protosize().expect("canonical ascent reads");
        assert_eq!(projected, reparsed);
        let protos::Protos::Headed { extent, .. } = projected else {
            panic!("a File ascends as a headed Protos form")
        };
        assert_eq!(extent, Extent::from_offsets(0, canonical.len()));
    }

    #[test]
    fn wide_manual_file_ascent_never_uses_a_reader_budget() {
        let mut types = Vec::new();
        for index in 0..5_000 {
            types.push(TypeDeclaration::Struct(
                Identity {
                    name: Name(format!("Entry{index}")),
                    constraints: vec![],
                },
                vec![],
            ));
        }
        let file = File::Library(Library {
            imports: vec![],
            types,
            traits: vec![],
            associations: vec![],
        });
        let protos = file.protosize();
        let protos::Protos::Headed { extent, .. } = &protos else {
            panic!("a File ascends as a headed Protos form")
        };
        assert_eq!(extent.start().get(), 0);
        assert_eq!(extent.end().get(), protos.textualize().len());
    }

    #[test]
    fn signal_matrix_import_and_attached_generic_errors_keep_root_paths() {
        let cases = [
            ("Signal [ 1 ] [] [] []", vec![1, 0, 0]),
            ("Matrix [] [ 1 ] [] [] []", vec![1, 1, 0]),
            ("Emission [ 1 ] [] [] []", vec![1, 0, 0]),
            ("Library [] [ Alias.Option<1> ] [] []", vec![1, 1, 1, 0]),
        ];
        for (source, expected) in cases {
            match Potential::<File>::from(source).actualize() {
                Err(Error::Conceptual(data)) => assert_eq!(data.integer_vector, expected),
                _ => panic!("{source} must retain its conceptual path"),
            }
        }
    }

    #[test]
    fn trait_capability_and_association_errors_keep_all_structural_parents() {
        let cases = [
            ("Library [] [] [ K.[ 1 ] ] []", vec![1, 2, 0, 1, 0]),
            (
                "Library [] [] [ K.{ [ 1 ] [] [] [] } ] []",
                vec![1, 2, 0, 1, 0, 0],
            ),
            (
                "Library [] [ T.String ] [ K.[] ] [ T.[ 1 ] ]",
                vec![1, 3, 0, 1, 0],
            ),
        ];
        for (source, expected) in cases {
            match Potential::<File>::from(source).actualize() {
                Err(Error::Conceptual(data)) => assert_eq!(data.integer_vector, expected),
                _ => panic!("{source} must retain every structural parent"),
            }
        }
    }

    #[test]
    fn every_path_located_names_the_offending_token() {
        use crate::Locating;
        // Each source holds exactly one `1` or `Bogus`, which is the error.
        let cases = [
            "Library.{ [] [ 1 ] [] [] }",
            "Signal [ 1 ] [] [] []",
            "Matrix [] [ 1 ] [] [] []",
            "Emission [] [ Go.⟦ Bogus ⟧ ] [ Gone ] []",
            "Library [] [ Alias.Option<1> ] [] []",
            "Library [] [] [ K.[ 1 ] ] []",
            "Library [] [] [ K.{ [ 1 ] [] [] [] } ] []",
            "Library [] [ T.String ] [ K.[] ] [ T.[ 1 ] ]",
            "Library [] [ Rec.{ String Bogus } ] [] []",
            "Library [] [ Rec.{ ⟦ String ⟧ Option<Bogus> } ] [] []",
            "Library [] [ Rec.{ ⟦ Option<Bogus> ⟧ } ] [] []",
            "Library [] [ Alias.Result<String Bogus> ] [] []",
            "Library [] [ E.[ A.⟦ String ⟧ B.Option<Bogus> ] ] [] []",
            "Library [ :x:[ T ] ] [ Rec.{ :x:T<Bogus> } ] [] []",
            "Library [] [] [ K.[ run.{ [ Self Bogus ] [ String ] } ] ] []",
            "Library [] [] [ K.[ run.{ [ Self ] [ ⟦ Bogus ⟧ ] } ] ] []",
            "Library [] [] [ K.{ [] [ Item<Bogus> ] [] [] } ] []",
            "Signal [] [ Ask.⟦ Bogus ⟧ ] [] []",
        ];
        for source in cases {
            let potential = Potential::<File>::from(source);
            let error = match potential.actualize() {
                Ok(file) => match file.generate() {
                    Err(error) => error,
                    Ok(_) => panic!("{source} must be refused"),
                },
                Err(error) => error,
            };
            let location = potential.locate(&error);
            let offending = source
                .find("Bogus")
                .or_else(|| source.find(" 1 ").map(|at| at + 1))
                .or_else(|| source.find("<1>").map(|at| at + 1))
                .expect("one offending token");
            assert_eq!(
                (location.line.0, location.column.0),
                (1, source[..offending].chars().count() as i64 + 1),
                "{source}: {error:?}"
            );
        }
    }
}
