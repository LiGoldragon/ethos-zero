//! Checking: the file validated whole (may err).
//!
//! Resolution is borne by the declarations: an import resolves the
//! names it carries, a declaration its own name, an identity its
//! parameters, a trait its associated types, and the file walks its
//! variant's sections in turn, then the intrinsics. Checking walks the
//! concept as the structure was laid out, so every error is at the
//! path of the structure in error, relative to the checked value.

use datom_codec::{Integer, Path};

use crate::generation::{FieldNaming, Identifying, SnakeCasing};
use crate::nexus::{Importing, Providing, Siblings};
use crate::sectioning::{Hoisting, Referencing, ReferencingEach, Sectioning};
use crate::signature::{Place, Stance, Standing};
use crate::{
    ArityProblem, AssociatedConstant, AssociatedType, Association, Capability, ConceptualErroring,
    Constraint, Emission, Entry, Error, File, Identifiable, Identity, Import, Intrinsic, Matrix,
    Name, NamedReference, Neighbouring, Placing, Position, Problem, Process, ProcessDeclaration,
    Reference, ReferenceAccess, Resolution, Resolving, Role, Scope, Signal, Signature, Spelled,
    TraitBody, TraitDeclaration, TypeDeclaration, UnknownName_Data, Validating, Variant,
    Wrapper_Data,
};

/// A schema must remain small enough for complete whole-file checking to have
/// a caller-visible, finite cost. Deep structure has a separate reader bound;
/// this bounds the flat `Types` declaration graph. Other file roots have their
/// own bounded structural readers and do not share this declaration budget.
const TYPE_DECLARATION_LIMIT: usize = 512;

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

impl Resolving for Import {
    fn resolve(&self, name: &Name) -> Resolution {
        match self {
            Import::One(source, imported) if &imported.name == name => {
                Resolution::Imported(source.clone(), imported.emitted.clone())
            }
            Import::One(_, _) => Resolution::Undeclared,
            Import::Many(source, imports) => {
                for imported in imports {
                    if &imported.name == name {
                        return Resolution::Imported(source.clone(), imported.emitted.clone());
                    }
                }
                Resolution::Undeclared
            }
        }
    }
}

impl Resolving for [Import] {
    fn resolve(&self, name: &Name) -> Resolution {
        for import in self {
            let resolution = import.resolve(name);
            if resolution != Resolution::Undeclared {
                return resolution;
            }
        }
        Resolution::Undeclared
    }
}

impl Resolving for TypeDeclaration {
    fn resolve(&self, name: &Name) -> Resolution {
        let declared = match self {
            TypeDeclaration::Struct(identity, _)
            | TypeDeclaration::Enum(identity, _)
            | TypeDeclaration::Alias(identity, _)
            | TypeDeclaration::OpenEnum(identity, _) => &identity.name,
        };
        if declared == name {
            Resolution::Type(name.clone())
        } else {
            Resolution::Undeclared
        }
    }
}

impl Resolving for [TypeDeclaration] {
    fn resolve(&self, name: &Name) -> Resolution {
        for declaration in self {
            let resolution = declaration.resolve(name);
            if resolution != Resolution::Undeclared {
                return resolution;
            }
        }
        Resolution::Undeclared
    }
}

impl Resolving for TraitDeclaration {
    fn resolve(&self, name: &Name) -> Resolution {
        if &self.identity.name == name {
            Resolution::Trait(name.clone())
        } else {
            Resolution::Undeclared
        }
    }
}

impl Declared for Process {
    fn declared(&self) -> Vec<DeclarationSite> {
        // The enums a Process generates over its processes, held for them.
        let mut names = Vec::new();
        for implied in ["Process", "Gift", "Taken", "Outcome"] {
            names.push(DeclarationSite {
                name: Name::try_from(implied).expect("static identifier"),
                path: vec![1],
            });
        }
        names.extend(self.imports.names_in(0));
        names.extend(self.types.names_in(2));
        names
    }
}

impl Resolving for [TraitDeclaration] {
    fn resolve(&self, name: &Name) -> Resolution {
        for declaration in self {
            let resolution = declaration.resolve(name);
            if resolution != Resolution::Undeclared {
                return resolution;
            }
        }
        Resolution::Undeclared
    }
}

/// The trait whose capability yields the names a file variant implies: a
/// Signal's input and output types, an Emission's emission and outcome
/// enums and the units its bare emissions are ([`Uniting`]).
pub(crate) trait Implying {
    /// The implied type names.
    fn implied(&self) -> Vec<Name>;
}

impl Implying for File {
    fn implied(&self) -> Vec<Name> {
        let mut names = Vec::new();
        for implied in self.implied_enums() {
            names.push(implied.name);
        }
        for unit in self.units() {
            names.push(unit.name);
        }
        names
    }
}

/// The trait whose capability lists the units of an Emission: each emission
/// is a type of its own name, so one named bare with no type of that name in
/// scope is a struct of no fields named as it is, generated beside the file's
/// own types, at its entry's path. One naming a type the file declares is
/// that type; one naming a type brought in is refused as `Import`. An outcome
/// is a variant and no type, and no other root implies a unit.
pub(crate) trait Uniting {
    fn units(&self) -> Vec<DeclarationSite>;
}

impl Uniting for File {
    fn units(&self) -> Vec<DeclarationSite> {
        let File::Emission(emission) = self else {
            return vec![];
        };
        let mut units = Vec::new();
        let mut at = 0;
        for entry in &emission.emissions {
            if let Entry::Named(name) = entry
                && self.declaration(name).is_none()
                && self.imports().resolve(name) == Resolution::Undeclared
                && !Intrinsic::identify(&name.0)
                    .is_some_and(|intrinsic| intrinsic.role() == Role::Type)
            {
                units.push(DeclarationSite {
                    name: name.clone(),
                    path: vec![1, at],
                });
            }
            at += entry.span();
        }
        units
    }
}

impl Resolving for File {
    fn resolve(&self, name: &Name) -> Resolution {
        let mut resolution = Resolution::Undeclared;
        for placed in self.declarations() {
            resolution = placed.declaration.resolve(name);
            if resolution != Resolution::Undeclared {
                break;
            }
        }
        if let File::Library(library) = self {
            resolution = resolution.or(library.traits.resolve(name));
        }
        let resolution = resolution.or(self.imports().resolve(name));
        if resolution != Resolution::Undeclared {
            return resolution;
        }
        if self.implied().contains(name) {
            return Resolution::Type(name.clone());
        }
        match Intrinsic::identify(&name.0) {
            Some(intrinsic) => Resolution::Intrinsic(intrinsic),
            None => Resolution::Undeclared,
        }
    }
}

/// The trait whose capability yields the first resolution that is not undeclared.
trait Falling {
    fn or(self, other: Resolution) -> Resolution;
}

impl Falling for Resolution {
    fn or(self, other: Resolution) -> Resolution {
        if self == Resolution::Undeclared {
            other
        } else {
            self
        }
    }
}

impl Resolving for Identity {
    fn resolve(&self, name: &Name) -> Resolution {
        let mut parameter = None;
        for (index, constraint) in self.constraints.iter().enumerate() {
            let references = match constraint {
                Constraint::One(reference) => std::slice::from_ref(reference),
                Constraint::Many(references) => references,
            };
            if references
                .iter()
                .filter_map(Reference::named)
                .any(|reference| {
                    reference.source.is_none()
                        && reference.arguments.is_empty()
                        && &reference.name == name
                })
            {
                if parameter.is_some() {
                    return Resolution::Ambiguous(name.clone());
                }
                parameter = Some(index as Integer);
            }
        }
        match parameter {
            Some(index) => Resolution::Parameter(index),
            None => Resolution::Undeclared,
        }
    }
}

impl Resolving for [AssociatedType] {
    fn resolve(&self, name: &Name) -> Resolution {
        for associated in self {
            if &associated.name == name {
                return Resolution::Associated(name.clone());
            }
        }
        Resolution::Undeclared
    }
}

impl Resolving for Scope<'_> {
    fn resolve(&self, name: &Name) -> Resolution {
        let parameter = match self.identity {
            Some(identity) => identity.resolve(name),
            None => Resolution::Undeclared,
        };
        parameter
            .or(self.associated.resolve(name))
            .or(self.file.resolve(name))
    }
}

// ---------------------------------------------------------------------------
// Intrinsic arity
// ---------------------------------------------------------------------------

/// The trait whose capability yields how many arguments an intrinsic takes.
pub(crate) trait Taking {
    /// The argument count.
    fn arity(&self) -> usize;
}

impl Taking for Intrinsic {
    fn arity(&self) -> usize {
        match self {
            Intrinsic::Vector | Intrinsic::Option => 1,
            Intrinsic::Map | Intrinsic::Result | Intrinsic::Stream => 2,
            Intrinsic::String
            | Intrinsic::Integer
            | Intrinsic::Decimal
            | Intrinsic::Boolean
            | Intrinsic::Itself
            | Intrinsic::Sized => 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Naming: every name a value declares, with the path it was declared at
// ---------------------------------------------------------------------------

/// The trait whose capability lists the names a value declares, each at its path relative to the value.
trait Naming {
    /// The declared names and their paths.
    fn names(&self) -> Vec<DeclarationSite>;
}

/// A declared name and its structural path.
pub(crate) struct DeclarationSite {
    pub(crate) name: Name,
    pub(crate) path: Path,
}

/// A chained import holds its names below its segments, at child one of each,
/// `custom:sub:Name`; a rooted one is its names, `:custom:Name`, or holds them
/// in the bracket beside it, `:custom:[ Name ]`.
trait Holding {
    fn held(&self) -> Path;
}
impl Holding for Import {
    fn held(&self) -> Path {
        match self {
            Import::One(source, _) if source.rooted() => vec![],
            Import::Many(source, _) if source.rooted() => vec![BESIDE],
            Import::One(source, _) | Import::Many(source, _) => vec![1; source.segments().len()],
        }
    }
}

impl Naming for Import {
    fn names(&self) -> Vec<DeclarationSite> {
        match self {
            Import::One(_, imported) => vec![DeclarationSite {
                name: imported.name.clone(),
                path: self.held(),
            }],
            Import::Many(_, imports) => {
                let mut names = Vec::with_capacity(imports.len());
                for (index, imported) in imports.iter().enumerate() {
                    let mut path = self.held();
                    path.push(index as Integer);
                    names.push(DeclarationSite {
                        name: imported.name.clone(),
                        path,
                    });
                }
                names
            }
        }
    }
}

impl Naming for TypeDeclaration {
    fn names(&self) -> Vec<DeclarationSite> {
        match self {
            TypeDeclaration::Struct(identity, _)
            | TypeDeclaration::Enum(identity, _)
            | TypeDeclaration::Alias(identity, _)
            | TypeDeclaration::OpenEnum(identity, _) => vec![DeclarationSite {
                name: identity.name.clone(),
                path: vec![0],
            }],
        }
    }
}

impl Naming for Entry {
    fn names(&self) -> Vec<DeclarationSite> {
        match self {
            Entry::Declared(declaration) => declaration.names(),
            Entry::Named(_) => vec![],
        }
    }
}

impl Naming for TraitDeclaration {
    fn names(&self) -> Vec<DeclarationSite> {
        vec![DeclarationSite {
            name: self.identity.name.clone(),
            path: vec![0],
        }]
    }
}

impl Naming for ProcessDeclaration {
    fn names(&self) -> Vec<DeclarationSite> {
        vec![DeclarationSite {
            name: self.name.clone(),
            path: vec![0],
        }]
    }
}

impl Naming for Variant {
    fn names(&self) -> Vec<DeclarationSite> {
        match self {
            Variant::Bare(name) => vec![DeclarationSite {
                name: name.clone(),
                path: vec![],
            }],
            Variant::Typed(name, _) | Variant::Struct(name, _) | Variant::Enum(name, _) => {
                vec![DeclarationSite {
                    name: name.clone(),
                    path: vec![0],
                }]
            }
        }
    }
}

impl Naming for AssociatedType {
    fn names(&self) -> Vec<DeclarationSite> {
        vec![DeclarationSite {
            name: self.name.clone(),
            path: vec![],
        }]
    }
}

impl Naming for AssociatedConstant {
    fn names(&self) -> Vec<DeclarationSite> {
        vec![DeclarationSite {
            name: self.name.clone(),
            path: vec![0],
        }]
    }
}

impl Naming for Capability {
    fn names(&self) -> Vec<DeclarationSite> {
        vec![DeclarationSite {
            name: self.name.clone(),
            path: vec![0],
        }]
    }
}

// ---------------------------------------------------------------------------
// Placement: every path is the Protos path of the structure in error
// ---------------------------------------------------------------------------

/// The path step naming the angled enclosure beside a node. `Option<Integer>`
/// in a list is two Protos siblings, the name and the enclosure after it, so
/// a reference's arguments are not below its node but beside it. The
/// reference writes this step; the list, which knows where the node sits,
/// resolves it to the index after the node's.
const BESIDE: Integer = -1;

/// The trait whose capability yields how many Protos siblings an element of
/// a list occupies: two when its arguments stand in the enclosure beside it.
pub(crate) trait Spanning {
    fn span(&self) -> Integer {
        1
    }
}

impl Spanning for Reference {
    fn span(&self) -> Integer {
        match self {
            Self::Inline(inline) => inline.declaration.span(),
            Self::Named(reference) if !reference.arguments.is_empty() => 2,
            _ => 1,
        }
    }
}

impl Spanning for TypeDeclaration {
    fn span(&self) -> Integer {
        match self {
            TypeDeclaration::Alias(_, aliased) => aliased.span(),
            TypeDeclaration::Struct(_, _)
            | TypeDeclaration::Enum(_, _)
            | TypeDeclaration::OpenEnum(_, _) => 1,
        }
    }
}

impl Spanning for Entry {
    fn span(&self) -> Integer {
        match self {
            Entry::Declared(declaration) => declaration.span(),
            Entry::Named(_) => 1,
        }
    }
}

impl Spanning for Variant {
    fn span(&self) -> Integer {
        match self {
            Variant::Typed(_, reference) => reference.span(),
            Variant::Bare(_) | Variant::Struct(_, _) | Variant::Enum(_, _) => 1,
        }
    }
}

impl Spanning for Position {
    fn span(&self) -> Integer {
        match self {
            Position::Referenced(reference) => reference.span(),
            Position::Declared(declaration) => declaration.span(),
        }
    }
}

impl Spanning for AssociatedType {
    fn span(&self) -> Integer {
        if self.bounds.is_empty() { 1 } else { 2 }
    }
}

impl Spanning for Import {
    fn span(&self) -> Integer {
        match self {
            Import::Many(source, _) if source.rooted() => 2,
            Import::One(_, _) | Import::Many(_, _) => 1,
        }
    }
}
impl Spanning for crate::Imported {}
impl Spanning for TraitDeclaration {}
impl Spanning for AssociatedConstant {}
impl Spanning for Capability {}
impl Spanning for ProcessDeclaration {}
impl Spanning for Association {}

/// The trait whose capabilities place an element's error in its list, and
/// carry a beside step through the node it names.
trait Siting {
    /// Place the error under the element at Protos index `at`, resolving a
    /// leading beside step to the enclosure after it.
    fn beside(self, at: Integer) -> Self;
    /// Place the error under child `index`, unless it lies beside this node,
    /// in which case it passes up to the list that holds the node.
    fn lifted(self, index: Integer) -> Self;
}

impl<T> Siting for Result<T, Error> {
    fn beside(self, at: Integer) -> Self {
        match self {
            Err(Error::Conceptual(mut data)) if data.integer_vector.first() == Some(&BESIDE) => {
                data.integer_vector[0] = at + 1;
                Err(Error::Conceptual(data))
            }
            other => other.place(at),
        }
    }

    fn lifted(self, index: Integer) -> Self {
        match self {
            Err(Error::Conceptual(data)) if data.integer_vector.first() == Some(&BESIDE) => {
                Err(Error::Conceptual(data))
            }
            other => other.place(index),
        }
    }
}

/// The trait whose capability lists the names of every element of a section, each under its Protos index.
trait Sectioned {
    fn names_in(&self, section: Integer) -> Vec<DeclarationSite>;
}

impl<N: Naming + Spanning> Sectioned for [N] {
    fn names_in(&self, section: Integer) -> Vec<DeclarationSite> {
        let mut names = Vec::new();
        let mut at = 0;
        for element in self {
            for declared in element.names() {
                let mut placed = vec![section, at];
                match declared.path.split_first() {
                    Some((&BESIDE, rest)) => {
                        placed[1] = at + 1;
                        placed.extend_from_slice(rest);
                    }
                    _ => placed.extend_from_slice(&declared.path),
                }
                names.push(DeclarationSite {
                    name: declared.name,
                    path: placed,
                });
            }
            at += element.span();
        }
        names
    }
}

/// The trait whose capability errs on the second occurrence of a name.
trait Distinct {
    fn distinct(&self) -> Result<(), Error>;
}

impl Distinct for [DeclarationSite] {
    fn distinct(&self) -> Result<(), Error> {
        for (later, declared) in self.iter().enumerate() {
            for earlier in &self[..later] {
                if earlier.name == declared.name {
                    return Err(Error::conceptual(
                        declared.path.clone(),
                        Problem::Collision(declared.name.0.clone()),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// The trait whose capability makes sure a name can occupy a Rust declaration
/// position. `Self` remains a valid unsourced type reference, but is never a
/// declaration or imported emitted name.
trait Defining {
    fn define(&self) -> Result<(), Error>;
}

impl Defining for Name {
    fn define(&self) -> Result<(), Error> {
        if self.0 == "Self" {
            return Err(Error::conceptual(vec![], Problem::Name(self.0.clone())));
        }
        Ok(())
    }
}

/// The trait whose capability makes sure a name can be declared as a type or a
/// trait: a name a Rust declaration may take, not an intrinsic's, which a
/// declaration would shadow for every later reference, and capitalized.
trait Typing {
    fn declare(&self) -> Result<(), Error>;
}

impl Typing for Name {
    fn declare(&self) -> Result<(), Error> {
        self.define()?;
        if Intrinsic::identify(&self.0).is_some() {
            return Err(Error::conceptual(
                vec![],
                Problem::Intrinsic(self.0.clone()),
            ));
        }
        if !self.0.starts_with(|glyph: char| glyph.is_uppercase()) {
            return Err(Error::conceptual(vec![], Problem::Case(self.0.clone())));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Inhabitation: every declared type has a finite value
// ---------------------------------------------------------------------------

/// Whether each declared type is known to have a finite value, as the file is walked to a fixpoint.
struct Inhabitation {
    inhabited: Vec<Name>,
}

/// The trait whose capability tells whether a value has a finite value, given the types known to.
trait Inhabiting {
    fn inhabited(&self, file: &File, owner: &Name, known: &Inhabitation) -> bool;
}

impl Inhabiting for Reference {
    fn inhabited(&self, file: &File, owner: &Name, known: &Inhabitation) -> bool {
        let Some(reference) = self.named() else {
            return true;
        };
        if reference.source.is_some() {
            return true;
        }
        match file.resolve(&reference.name) {
            Resolution::Intrinsic(Intrinsic::Itself) => known.inhabited.contains(owner),
            Resolution::Intrinsic(Intrinsic::Result) => {
                reference.arguments.is_empty()
                    || reference
                        .arguments
                        .iter()
                        .any(|argument| argument.inhabited(file, owner, known))
            }
            Resolution::Type(name) if file.declaration(&name).is_some() => {
                known.inhabited.contains(&name)
            }
            _ => true,
        }
    }
}

impl Inhabiting for Variant {
    fn inhabited(&self, file: &File, owner: &Name, known: &Inhabitation) -> bool {
        match self {
            Variant::Bare(name) => {
                file.declaration(name).is_none() || known.inhabited.contains(name)
            }
            Variant::Typed(_, reference) => reference.inhabited(file, owner, known),
            Variant::Struct(_, positions) => positions
                .iter()
                .all(|position| position.reference().inhabited(file, owner, known)),
            Variant::Enum(_, variants) => variants
                .iter()
                .any(|variant| variant.inhabited(file, owner, known)),
        }
    }
}

impl Inhabiting for TypeDeclaration {
    fn inhabited(&self, file: &File, owner: &Name, known: &Inhabitation) -> bool {
        match self {
            TypeDeclaration::Struct(_, positions) => positions
                .iter()
                .all(|position| position.reference().inhabited(file, owner, known)),
            TypeDeclaration::Enum(_, variants) => variants
                .iter()
                .any(|variant| variant.inhabited(file, owner, known)),
            TypeDeclaration::Alias(_, aliased) => aliased.inhabited(file, owner, known),
            // An added variant is a value whatever the fixed ones are, so
            // the enum is inhabited where what it carries is.
            TypeDeclaration::OpenEnum(_, open_enum) => open_enum
                .variants
                .first()
                .is_none_or(|variant| variant.inhabited(file, owner, known)),
        }
    }
}

/// The trait whose capability refuses a declared type that has no finite value,
/// such as `S.{ Self }`: it reaches itself with no `Vector`, `Option` or
/// variant to stop at.
trait Finite {
    fn finite(&self) -> Result<(), Error>;
}

impl Finite for File {
    fn finite(&self) -> Result<(), Error> {
        let declarations = self.declarations();
        let mut known = Inhabitation {
            inhabited: Vec::new(),
        };
        loop {
            let mut grown = false;
            for placed in &declarations {
                let name = placed.declaration.identity().name.clone();
                if !known.inhabited.contains(&name)
                    && placed.declaration.inhabited(self, &name, &known)
                {
                    known.inhabited.push(name);
                    grown = true;
                }
            }
            if !grown {
                break;
            }
        }
        for placed in declarations {
            let name = &placed.declaration.identity().name;
            if !known.inhabited.contains(name) {
                let mut path = placed.path;
                path.push(0);
                return Err(Error::conceptual(path, Problem::Cycle(name.0.clone())));
            }
        }
        Ok(())
    }
}

/// The trait whose capability yields a type declaration's identity.
pub(crate) trait Identified {
    fn identity(&self) -> &Identity;
}

impl Identified for TypeDeclaration {
    fn identity(&self) -> &Identity {
        match self {
            TypeDeclaration::Struct(identity, _)
            | TypeDeclaration::Enum(identity, _)
            | TypeDeclaration::Alias(identity, _)
            | TypeDeclaration::OpenEnum(identity, _) => identity,
        }
    }
}

/// The capability for checking the arity supplied to a type.
pub(crate) trait CheckingArity {
    fn check_arity(self, actual: usize) -> Result<(), Error>;
}

impl CheckingArity for usize {
    fn check_arity(self, actual: usize) -> Result<(), Error> {
        if self != actual {
            return Err(Error::conceptual(
                vec![],
                Problem::arity(self as Integer, actual as Integer),
            ));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Checking
// ---------------------------------------------------------------------------

/// The trait whose capability checks a value in a scope, erring at a path relative to the value.
pub(crate) trait Checkable {
    /// Check the value whole.
    fn check(&self, scope: &Scope) -> Result<(), Error>;
}

/// The trait whose capabilities check enclosed children, or a section that
/// contains enclosed children.
trait Checking {
    fn check_children(&self, scope: &Scope) -> Result<(), Error>;
    fn check_each(&self, scope: &Scope, section: Integer) -> Result<(), Error>;
}

impl<C: Checkable + Spanning> Checking for [C] {
    fn check_children(&self, scope: &Scope) -> Result<(), Error> {
        let mut at = 0;
        for element in self {
            element.check(scope).beside(at)?;
            at += element.span();
        }
        Ok(())
    }

    fn check_each(&self, scope: &Scope, section: Integer) -> Result<(), Error> {
        self.check_children(scope).place(section)
    }
}

impl Checkable for Import {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        let checked = match self {
            Import::One(_, imported) => imported.check(scope),
            Import::Many(_, imported) => imported.check_children(scope),
        };
        self.held()
            .into_iter()
            .rev()
            .fold(checked, |checked, index| checked.place(index))
    }
}

impl Checkable for crate::Imported {
    fn check(&self, _: &Scope) -> Result<(), Error> {
        self.name.define()?;
        self.emitted.define()?;
        Ok(())
    }
}

impl Checkable for File {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.imports().reach(scope).place(1)?;
        let checked = match self {
            File::Library(library) => library.check(scope),
            File::Signal(signal) => signal.check(scope),
            File::Matrix(memory) => memory.check(scope),
            File::Emission(emission) => emission.check(scope),
            File::Process(process) => process.check(scope),
        };
        checked.place(1)?;
        // The derived names come first, so an authored name that would
        // capture one is the occurrence refused.
        let mut names = self.inline_sites();
        names.extend(self.declared());
        names.distinct().place(1)?;
        self.fields_distinct().place(1)?;
        self.finite().place(1)
    }
}

// ---------------------------------------------------------------------------
// Fields: every struct's field names, as generation names them, distinct
// ---------------------------------------------------------------------------

/// The trait whose capability refuses a struct two of whose positions would
/// generate one field name. A field is named for its type alone, and a
/// repeated type is told apart as first and second; where a name still meets
/// another (`String String FirstString` gives `first_string` twice), the
/// later position is refused as `DuplicateField.<field>`, at its path.
trait FieldsDistinct {
    fn fields_distinct(&self) -> Result<(), Error>;
}

/// The trait whose capability refuses positions whose generated fields meet,
/// the positions held by a struct whose `Self` is `owner`.
trait PositionFielding {
    fn positions_distinct(&self, owner: &Name) -> Result<(), Error>;
}

/// The trait whose capability walks the payloads a list of variants declares
/// in place, refusing any struct among them whose fields meet.
trait VariantFielding {
    fn variants_distinct(&self, owner: &Name, path: &Path) -> Result<(), Error>;
}

/// The trait whose capability places an error under a whole path, its first
/// index outermost.
trait Underlying {
    fn under(self, path: &Path) -> Self;
}

impl<T> Underlying for Result<T, Error> {
    fn under(self, path: &Path) -> Self {
        let mut placed = self;
        for index in path.iter().rev() {
            placed = placed.place(*index);
        }
        placed
    }
}

impl PositionFielding for [Position] {
    fn positions_distinct(&self, owner: &Name) -> Result<(), Error> {
        let fields = self.references().field_names(owner);
        let mut at = 0;
        for (index, position) in self.iter().enumerate() {
            if fields[..index].contains(&fields[index]) {
                return Err(Error::conceptual(
                    vec![at],
                    Problem::DuplicateField(fields[index].to_string()),
                ));
            }
            at += position.span();
        }
        Ok(())
    }
}

impl VariantFielding for [Variant] {
    fn variants_distinct(&self, owner: &Name, path: &Path) -> Result<(), Error> {
        let mut at = 0;
        for variant in self {
            let mut body = path.clone();
            body.extend([at, 1]);
            match variant {
                Variant::Struct(_, positions) => {
                    positions.positions_distinct(owner).under(&body)?
                }
                Variant::Enum(_, variants) => variants.variants_distinct(owner, &body)?,
                Variant::Bare(_) | Variant::Typed(_, _) => {}
            }
            at += variant.span();
        }
        Ok(())
    }
}

impl FieldsDistinct for File {
    fn fields_distinct(&self) -> Result<(), Error> {
        for placed in self.declarations() {
            if let TypeDeclaration::Struct(identity, positions) = placed.declaration {
                let mut body = placed.path.clone();
                body.push(1);
                positions.positions_distinct(&identity.name).under(&body)?;
            }
        }
        for root in self.inline_roots() {
            root.variants.variants_distinct(&root.owner, &root.path)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Inline payloads: the names derived for them, unique file-wide
// ---------------------------------------------------------------------------

/// An enum whose variants may declare inline payloads: a declared enum type,
/// or a Signal's implied `Input` or `Output`.
struct InlineRoot<'a> {
    owner: Name,
    variants: &'a [Variant],
    path: Path,
}

/// The trait whose capabilities name every inline payload of a file.
///
/// A payload a variant `X` declares in place is named `X_Data`. Where two
/// declared enums each declare an `X` in place, `X_Data` would be two
/// types, so each is named for its enum instead: `P_X_Data`, `Q_X_Data`.
/// A payload declared inside a derived enum carries that enum's name as
/// its stem: `A_Data_X_Data`.
pub(crate) trait Inlining {
    /// The name of the payload `variant` declares in the enum `enclosing`,
    /// which is the declared type `owner` itself or a payload derived under it.
    fn inline_name(&self, owner: &Name, enclosing: &Name, variant: &Name) -> Name;
    /// Every derived name, at the path of the variant that declares it.
    fn inline_sites(&self) -> Vec<DeclarationSite>;
}

/// The trait whose capability lists the enums of a file whose variants are named first-level.
trait Rooting {
    fn inline_roots(&self) -> Vec<InlineRoot<'_>>;
}

impl Rooting for File {
    fn inline_roots(&self) -> Vec<InlineRoot<'_>> {
        let mut roots = Vec::new();
        // A Signal's enums and an Emission's `Outcome` declare in place; an
        // Emission's `Emission` is bare, each emission a type of its own.
        let declaring: Vec<(&str, &[Variant], Integer)> = match self {
            File::Signal(signal) => {
                vec![("Input", &signal.inputs, 1), ("Output", &signal.outputs, 2)]
            }
            File::Emission(emission) => vec![("Outcome", &emission.outcomes, 2)],
            File::Library(_) | File::Matrix(_) | File::Process(_) => vec![],
        };
        for (owner, variants, section) in declaring {
            roots.push(InlineRoot {
                owner: Name::try_from(owner).expect("static identifier"),
                variants,
                path: vec![section],
            });
        }
        for placed in self.declarations() {
            if let TypeDeclaration::Enum(identity, variants) = placed.declaration {
                let mut path = placed.path;
                path.push(1);
                roots.push(InlineRoot {
                    owner: identity.name.clone(),
                    variants,
                    path,
                });
            }
        }
        roots
    }
}

/// The trait whose capability names a payload declared in place, if the variant declares one.
pub(crate) trait Payloading {
    fn payload(&self) -> Option<&Name>;
}

impl Payloading for Variant {
    fn payload(&self) -> Option<&Name> {
        match self {
            Variant::Struct(name, _) | Variant::Enum(name, _) => Some(name),
            Variant::Bare(_) | Variant::Typed(_, _) => None,
        }
    }
}

/// The trait whose capability walks the derived names below an enclosing enum.
trait InlineWalking {
    fn walk_inline(
        &self,
        file: &File,
        owner: &Name,
        enclosing: &Name,
        path: &Path,
        sites: &mut Vec<DeclarationSite>,
    );
}

impl InlineWalking for [Variant] {
    fn walk_inline(
        &self,
        file: &File,
        owner: &Name,
        enclosing: &Name,
        path: &Path,
        sites: &mut Vec<DeclarationSite>,
    ) {
        let mut at = 0;
        for variant in self {
            let index = at;
            at += variant.span();
            let Some(name) = variant.payload() else {
                continue;
            };
            let derived = file.inline_name(owner, enclosing, name);
            let mut placed = path.clone();
            placed.push(index);
            let mut named = placed.clone();
            named.push(0);
            sites.push(DeclarationSite {
                name: derived.clone(),
                path: named,
            });
            if let Variant::Enum(_, nested) = variant {
                placed.push(1);
                nested.walk_inline(file, owner, &derived, &placed, sites);
            }
        }
    }
}

impl Inlining for File {
    fn inline_name(&self, owner: &Name, enclosing: &Name, variant: &Name) -> Name {
        let name = if enclosing != owner {
            format!("{}_{}_Data", enclosing.0, variant.0)
        } else {
            let mut declaring = 0;
            for root in self.inline_roots() {
                for other in root.variants {
                    if other.payload() == Some(variant) {
                        declaring += 1;
                    }
                }
            }
            if declaring > 1 {
                format!("{}_{}_Data", owner.0, variant.0)
            } else {
                format!("{}_Data", variant.0)
            }
        };
        Name::try_from(name).expect("derived inline identifiers are identifiers")
    }

    fn inline_sites(&self) -> Vec<DeclarationSite> {
        let mut sites = Vec::new();
        for root in self.inline_roots() {
            root.variants
                .walk_inline(self, &root.owner, &root.owner, &root.path, &mut sites);
        }
        sites
    }
}

/// The trait whose capability lists every name a file root declares by
/// authorship: its imports, its types and traits, and the types it implies.
trait Declared {
    fn declared(&self) -> Vec<DeclarationSite>;
}

impl Declared for crate::Library {
    fn declared(&self) -> Vec<DeclarationSite> {
        let mut names = self.imports.names_in(0);
        names.extend(self.types.names_in(1));
        names.extend(self.traits.names_in(2));
        names
    }
}

impl Declared for Signal {
    fn declared(&self) -> Vec<DeclarationSite> {
        // The two implied enums, the two traits generated beside them, and
        // the answer a streaming Signal generates.
        let mut names = vec![
            DeclarationSite {
                name: Name::try_from("Input").expect("static identifier"),
                path: vec![1],
            },
            DeclarationSite {
                name: Name::try_from("Output").expect("static identifier"),
                path: vec![2],
            },
            DeclarationSite {
                name: Name::try_from("Answering").expect("static identifier"),
                path: vec![1],
            },
            DeclarationSite {
                name: Name::try_from("Answerable").expect("static identifier"),
                path: vec![1],
            },
            DeclarationSite {
                name: Name::try_from("Answer").expect("static identifier"),
                path: vec![1],
            },
        ];
        names.extend(self.imports.names_in(0));
        names.extend(self.types.names_in(3));
        names
    }
}

impl Declared for Emission {
    fn declared(&self) -> Vec<DeclarationSite> {
        // The two implied enums and their outcome binding.
        let mut names = Vec::new();
        for (implied, section) in [("Emission", 1), ("Outcome", 2), ("Emitted", 1)] {
            names.push(DeclarationSite {
                name: Name::try_from(implied).expect("static identifier"),
                path: vec![section],
            });
        }
        names.extend(self.imports.names_in(0));
        names.extend(self.emissions.names_in(1));
        names.extend(self.types.names_in(3));
        names
    }
}

impl Declared for Matrix {
    fn declared(&self) -> Vec<DeclarationSite> {
        let mut names = self.imports.names_in(0);
        names.extend(self.records.names_in(1));
        names.extend(self.changes.names_in(2));
        names.extend(self.answers.names_in(3));
        names.extend(self.types.names_in(4));
        names
    }
}

impl Declared for File {
    fn declared(&self) -> Vec<DeclarationSite> {
        let mut names = match self {
            File::Library(library) => library.declared(),
            File::Signal(signal) => signal.declared(),
            File::Matrix(memory) => memory.declared(),
            File::Emission(emission) => emission.declared(),
            File::Process(process) => process.declared(),
        };
        // A type declared in place is a declaration of the file, named at its head.
        for placed in self.inlined() {
            let mut path = placed.path;
            path.push(0);
            names.push(DeclarationSite {
                name: placed.declaration.identity().name.clone(),
                path,
            });
        }
        // A unit a bare emission carries, named at the emission.
        names.extend(self.units());
        names
    }
}

impl Checkable for crate::Library {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        if self.types.len() > TYPE_DECLARATION_LIMIT {
            return Err(Error::conceptual(vec![1], Problem::Depth));
        }
        self.declared().distinct()?;
        self.imports.check_each(scope, 0)?;
        self.types.check_each(scope, 1)?;
        self.types.refuse_wrapper(scope).place(1)?;
        self.traits.check_each(scope, 2)?;
        self.associations.check_each(scope, 3)
    }
}

impl Checkable for Signal {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.declared().distinct()?;
        self.imports.check_each(scope, 0)?;
        self.inputs.names_in(1).distinct()?;
        self.outputs.names_in(2).distinct()?;
        self.inputs.check_each(scope, 1)?;
        self.outputs.check_answers(scope).place(2)?;
        self.types.check_each(scope, 3)?;
        self.types.refuse_wrapper(scope).place(3)?;
        self.inputs.paired(&self.outputs).place(1)?;
        self.inputs.capabilities_distinct().place(1)?;
        self.outputs
            .streams_distinct(scope, self.inputs.len())
            .place(2)
    }
}

/// The trait whose capability checks a Signal's outputs: each as a variant
/// is checked, save that an output's whole payload may be a `Stream`.
trait Answered {
    fn check_answers(&self, scope: &Scope) -> Result<(), Error>;
}

impl Answered for [Variant] {
    fn check_answers(&self, scope: &Scope) -> Result<(), Error> {
        let mut at = 0;
        for output in self {
            match output {
                Variant::Typed(name, reference) => {
                    name.define().place(0).beside(at)?;
                    reference.admit(scope, Role::Type).lifted(1).beside(at)?
                }
                Variant::Bare(_) | Variant::Struct(_, _) | Variant::Enum(_, _) => {
                    output.check(scope).beside(at)?
                }
            }
            at += output.span();
        }
        Ok(())
    }
}

/// The trait whose capability refuses a stream output that answers an input
/// and is named `Once`: the generated `Answer` holds `Once(Output)` for every
/// answer given once, and a variant named for each stream output beside it,
/// so a stream output named `Once` is refused as `Collision.Once` at its name.
trait StreamNaming {
    fn streams_distinct(&self, scope: &Scope, answering: usize) -> Result<(), Error>;
}

impl StreamNaming for [Variant] {
    fn streams_distinct(&self, scope: &Scope, answering: usize) -> Result<(), Error> {
        let mut at = 0;
        for output in self.iter().take(answering) {
            if output.stream(scope).is_some() && output.title().0 == "Once" {
                return Err(Error::conceptual(
                    vec![at, 0],
                    Problem::Collision(output.title().0.clone()),
                ));
            }
            at += output.span();
        }
        Ok(())
    }
}

impl Checkable for Emission {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.declared().distinct()?;
        self.imports.check_each(scope, 0)?;
        // Each emission is a type of its own name: two of one name are
        // refused, as two types of one name are. An outcome is a variant of
        // `Outcome`, named once among the outcomes, and may share its name
        // with its emission.
        let mut entered = Vec::new();
        let mut at = 0;
        for entry in &self.emissions {
            entered.push(DeclarationSite {
                name: entry.title(),
                path: vec![1, at],
            });
            at += entry.span();
        }
        entered.distinct()?;
        self.outcomes.names_in(2).distinct()?;
        // A bare emission is a unit of its own or the type its own file
        // declares under that name; one named for a type that is not its
        // file's, brought in or built in, is refused: `Print.Output` and
        // `Count.Integer` carry it under a head of its own.
        let mut at = 0;
        for entry in &self.emissions {
            if let Entry::Named(name) = entry
                && scope.file.declaration(name).is_none()
                && (scope.file.imports().resolve(name) != Resolution::Undeclared
                    || Intrinsic::identify(&name.0)
                        .is_some_and(|intrinsic| intrinsic.role() == Role::Type))
            {
                return Err(Error::conceptual(
                    vec![1, at],
                    Problem::Import(name.0.clone()),
                ));
            }
            at += entry.span();
        }
        let units = scope.file.units();
        let mut at = 0;
        for entry in &self.emissions {
            if !units.iter().any(|unit| unit.path == [1, at]) {
                entry.check(scope).beside(at).place(1)?;
            }
            at += entry.span();
        }
        self.outcomes.check_each(scope, 2)?;
        self.types.check_each(scope, 3)?;
        // An emission wraps what its call carries, `Herdr.HerdrCommand`: a
        // type of its own name over a type of the file is its purpose, so
        // only the types section refuses a wrapper.
        self.types.refuse_wrapper(scope).place(3)?;
        // A unit is declared under its entry's name, which must be a name a
        // type may take.
        for unit in units {
            unit.name.declare().under(&unit.path)?;
        }
        self.emissions.paired_with(self.outcomes.len()).place(1)
    }
}

/// A Process: its processes named once each, each born of a name the file
/// imports or declares, and every reference in it resolved.
impl Checkable for Process {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.declared().distinct()?;
        self.imports.check_each(scope, 0)?;
        self.processes.names_in(1).distinct()?;
        self.processes.check_each(scope, 1)?;
        self.types.check_each(scope, 2)?;
        self.types.refuse_wrapper(scope).place(2)
    }
}

impl Checkable for ProcessDeclaration {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        Reference::Named(NamedReference {
            source: None,
            name: self.name.clone(),
            arguments: vec![],
        })
        .check(scope)
        .place(0)?;
        self.configured.check_children(scope).place(0).place(1)?;
        self.gifts.check_children(scope).place(1).place(1)?;
        if let Some(outcome) = &self.outcome {
            outcome.check(scope).place(2).place(1)?;
        }
        Ok(())
    }
}

/// A Matrix: its records, its changes and their answers, and its types. A
/// change is answered by the answer of its place, so a change left without
/// one is `Unpaired`; an answer past the last change pairs with none.
impl Checkable for Matrix {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.declared().distinct()?;
        self.imports.check_each(scope, 0)?;
        self.records.check_each(scope, 1)?;
        self.changes.check_each(scope, 2)?;
        self.answers.check_each(scope, 3)?;
        self.types.check_each(scope, 4)?;
        self.records.refuse_wrapper(scope).place(1)?;
        self.changes.refuse_wrapper(scope).place(2)?;
        self.answers.refuse_wrapper(scope).place(3)?;
        self.types.refuse_wrapper(scope).place(4)?;
        self.changes.paired_with(self.answers.len()).place(2)
    }
}

impl Checkable for Entry {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        match self {
            Entry::Declared(declaration) => declaration.check(scope),
            Entry::Named(name) => Reference::Named(NamedReference {
                source: None,
                name: name.clone(),
                arguments: vec![],
            })
            .check(scope),
        }
    }
}

/// The trait whose capability names the type an entry is: the one it
/// declares, or the one it names.
pub(crate) trait EntryTitling {
    fn title(&self) -> Name;
}

impl EntryTitling for Entry {
    fn title(&self) -> Name {
        match self {
            Entry::Declared(declaration) => declaration.identity().name.clone(),
            Entry::Named(name) => name.clone(),
        }
    }
}

/// The trait whose capability refuses a change left without an answer: the
/// n-th answer is the n-th change's, as an Emission's n-th outcome is its
/// n-th emission's.
trait EntryPairing {
    fn paired_with(&self, answers: usize) -> Result<(), Error>;
}

impl EntryPairing for [Entry] {
    fn paired_with(&self, answers: usize) -> Result<(), Error> {
        let mut at = 0;
        for (index, change) in self.iter().enumerate() {
            if index >= answers {
                return Err(Error::conceptual(
                    vec![at],
                    Problem::Unpaired(change.title().0),
                ));
            }
            at += change.span();
        }
        Ok(())
    }
}

impl Checkable for Identity {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.name.define()?;
        if self.constraints.len() > 26 {
            return Err(Error::conceptual(
                vec![],
                Problem::arity(26, self.constraints.len() as Integer),
            ));
        }
        let mut parameters: Vec<&Name> = Vec::new();
        for (index, constraint) in self.constraints.iter().enumerate() {
            if let Constraint::One(Reference::Named(reference)) = constraint
                && reference.source.is_none()
                && reference.arguments.is_empty()
            {
                if parameters.contains(&&reference.name) {
                    return Err(Error::conceptual(
                        vec![index as Integer],
                        Problem::Collision(reference.name.0.clone()),
                    ));
                }
                parameters.push(&reference.name);
            }
            constraint.check(scope).place(index as Integer)?;
        }
        Ok(())
    }
}

impl Checkable for Constraint {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        match self {
            Constraint::One(reference) => reference.refer(scope, Role::Trait),
            Constraint::Many(references) => {
                if references.is_empty() {
                    return Err(Error::conceptual(vec![], Problem::Empty));
                }
                for (index, reference) in references.iter().enumerate() {
                    reference
                        .refer(scope, Role::Trait)
                        .place(index as Integer)?;
                }
                Ok(())
            }
        }
    }
}

/// The trait whose capability yields whether an intrinsic is a type or a trait.
trait Roled {
    fn role(&self) -> Role;
}

impl Roled for Intrinsic {
    fn role(&self) -> Role {
        match self {
            Intrinsic::Sized => Role::Trait,
            Intrinsic::String
            | Intrinsic::Integer
            | Intrinsic::Decimal
            | Intrinsic::Boolean
            | Intrinsic::Vector
            | Intrinsic::Map
            | Intrinsic::Option
            | Intrinsic::Result
            | Intrinsic::Stream
            | Intrinsic::Itself => Role::Type,
        }
    }
}

/// What a map key ends in, followed through the newtypes the file declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyEnd {
    /// The intrinsic `String`: the key's datom form is one bare word.
    Word,
    /// A name this file cannot see through, an import or a parameter: left
    /// to the Rust bound on the key.
    Unseen,
    /// Anything else the file can see: it is no word.
    Refused,
}

/// A map key followed down to what it ends in: the newtypes the file declares
/// on the way, the key's own first, and the end.
pub(crate) struct KeyChain {
    pub(crate) newtypes: Vec<Name>,
    pub(crate) end: KeyEnd,
}

/// The trait whose capability follows a map's key through the newtypes of the
/// file, `LockName.String`, `Alias.LockName`.
pub(crate) trait Chaining {
    fn chain(&self, scope: &Scope) -> KeyChain;
}

impl Chaining for Reference {
    fn chain(&self, scope: &Scope) -> KeyChain {
        let mut chain = KeyChain {
            newtypes: vec![],
            end: KeyEnd::Refused,
        };
        let mut reference = self;
        // The chain ends at the file's declarations, so it is bounded by
        // their count.
        for _ in 0..=scope.file.declarations().len() {
            let Some(named) = reference.named() else {
                return chain;
            };
            if !named.arguments.is_empty() {
                return chain;
            }
            match named.resolve_reference(scope) {
                Resolution::Intrinsic(Intrinsic::String) => {
                    chain.end = KeyEnd::Word;
                    return chain;
                }
                Resolution::Imported(_, _)
                | Resolution::Parameter(_)
                | Resolution::Associated(_) => {
                    chain.end = KeyEnd::Unseen;
                    return chain;
                }
                Resolution::Type(name) => match scope.file.declaration(&name) {
                    Some(TypeDeclaration::Alias(identity, aliased))
                        if identity.constraints.is_empty() =>
                    {
                        chain.newtypes.push(name);
                        reference = aliased;
                    }
                    _ => return chain,
                },
                Resolution::Intrinsic(_)
                | Resolution::Trait(_)
                | Resolution::Ambiguous(_)
                | Resolution::Undeclared => return chain,
            }
        }
        chain
    }
}

/// The trait whose capability refuses a map key that the file can see is no
/// word, as `MapKey.<type>` at the key: a key is a type whose datom form is
/// one bare word, `String` or a newtype over it. A key the file cannot see
/// through is left to the Rust bound.
trait Keyed {
    fn keyed(&self, scope: &Scope) -> Result<(), Error>;
}

impl Keyed for Reference {
    fn keyed(&self, scope: &Scope) -> Result<(), Error> {
        match self.chain(scope).end {
            KeyEnd::Word | KeyEnd::Unseen => Ok(()),
            KeyEnd::Refused => Err(Error::conceptual(
                vec![],
                Problem::MapKey(self.title().to_owned()),
            )),
        }
    }
}

/// The trait whose capability checks a reference in the role its position gives it.
///
/// A `Stream` is refused wherever `refer` checks a reference, as
/// `Placement.Stream` at its path: in a field, an alias, a variant's
/// payload, and inside another type's arguments, its own among them.
pub(crate) trait Referring {
    /// Check the reference as a type or as a trait.
    fn refer(&self, scope: &Scope, role: Role) -> Result<(), Error>;
}

/// The trait whose capability checks a reference standing where a `Stream`
/// is admitted, the whole payload of a Signal's output or a capability's
/// yield: the reference itself may be a `Stream`, and its
/// arguments are checked as every other reference is, so a `Stream` inside
/// them is refused.
pub(crate) trait Admitting {
    fn admit(&self, scope: &Scope, role: Role) -> Result<(), Error>;
}

/// The trait whose capabilities check a reference's two parts: the node,
/// its role and its arity, and the arguments in the enclosure beside it.
trait ReferringParts {
    fn refer_node(&self, scope: &Scope, role: Role) -> Result<(), Error>;
    fn refer_arguments(&self, scope: &Scope) -> Result<(), Error>;
}

/// The trait whose capability yields the stream a value is, if it is one: a
/// reference naming the intrinsic `Stream`, or a variant whose whole payload
/// is such a reference.
pub(crate) trait Streaming {
    fn stream(&self, scope: &Scope) -> Option<&Reference>;
}

impl Streaming for Reference {
    fn stream(&self, scope: &Scope) -> Option<&Reference> {
        let reference = self.named()?;
        if reference.source.is_none()
            && scope.resolve(&reference.name) == Resolution::Intrinsic(Intrinsic::Stream)
        {
            Some(self)
        } else {
            None
        }
    }
}

impl Streaming for Variant {
    fn stream(&self, scope: &Scope) -> Option<&Reference> {
        match self {
            Variant::Typed(_, reference) => reference.stream(scope),
            Variant::Bare(_) | Variant::Struct(_, _) | Variant::Enum(_, _) => None,
        }
    }
}

impl Referring for Reference {
    fn refer(&self, scope: &Scope, role: Role) -> Result<(), Error> {
        if let Self::Inline(inline) = self {
            // Its own declaration, not a parameter or associated type of the enclosing scope.
            let outer = Scope {
                file: scope.file,
                identity: None,
                associated: &[],
                siblings: scope.siblings,
            };
            inline.declaration.check(&outer)?;
            return inline.declaration.refuse_wrapper(&outer);
        }
        self.refer_node(scope, role)?;
        if self.stream(scope).is_some() {
            return Err(Error::conceptual(
                vec![],
                Problem::Placement(self.title().to_owned()),
            ));
        }
        self.refer_arguments(scope)
    }
}

impl Admitting for Reference {
    fn admit(&self, scope: &Scope, role: Role) -> Result<(), Error> {
        self.refer_node(scope, role)?;
        self.refer_arguments(scope)
    }
}

/// Resolution for a reference, including names Protos explicitly supplies.
pub(crate) trait ResolvingReference {
    fn resolve_reference(&self, scope: &Scope) -> Resolution;
}

impl ResolvingReference for NamedReference {
    fn resolve_reference(&self, scope: &Scope) -> Resolution {
        if let Some(source) = &self.source {
            if source.as_ref() == "protos"
                && let Some(intrinsic) = Intrinsic::identify(self.name.as_ref())
            {
                return Resolution::Intrinsic(intrinsic);
            }
            return Resolution::Imported(source.clone(), self.name.clone());
        }
        match scope.resolve(&self.name) {
            Resolution::Imported(source, emitted)
                if source.as_ref() == "protos" && emitted == self.name =>
            {
                match Intrinsic::identify(self.name.as_ref()) {
                    Some(intrinsic) => Resolution::Intrinsic(intrinsic),
                    None => Resolution::Imported(source, emitted),
                }
            }
            resolution => resolution,
        }
    }
}

/// The role and optional argument count a resolved reference requires.
struct ReferenceRequirement {
    role: Role,
    arity: Option<usize>,
}

impl From<Intrinsic> for ReferenceRequirement {
    fn from(intrinsic: Intrinsic) -> Self {
        Self {
            role: intrinsic.role(),
            arity: Some(intrinsic.arity()),
        }
    }
}

/// The trait whose capability checks every reference of a section in one role.
trait ReferringEach {
    fn refer_each(&self, scope: &Scope, role: Role, section: Integer) -> Result<(), Error>;
}

impl ReferringEach for [Reference] {
    fn refer_each(&self, scope: &Scope, role: Role, section: Integer) -> Result<(), Error> {
        let mut at = 0;
        for reference in self {
            reference.refer(scope, role).beside(at).place(section)?;
            at += reference.span();
        }
        Ok(())
    }
}

impl ReferringParts for Reference {
    fn refer_node(&self, scope: &Scope, role: Role) -> Result<(), Error> {
        let Some(reference) = self.named() else {
            return match role {
                Role::Type => Ok(()),
                Role::Trait => Err(Error::conceptual(
                    vec![],
                    Problem::Role(self.title().to_owned()),
                )),
            };
        };
        if reference.source.is_some() && reference.name.0 == "Self" {
            return Err(Error::conceptual(
                vec![],
                Problem::Name(reference.name.0.clone()),
            ));
        }
        if let Some(source) = &reference.source {
            // The sibling heads the reference, the name below it.
            source.reached(scope).place(0)?;
            source.provides(scope, &reference.name).place(1)?;
        }
        let requirement = match reference.resolve_reference(scope) {
            Resolution::Ambiguous(name) => {
                return Err(Error::conceptual(vec![], Problem::Collision(name.0)));
            }
            Resolution::Undeclared => {
                return Err(Error::conceptual(
                    vec![],
                    Problem::Undeclared(reference.name.0.clone()),
                ));
            }
            Resolution::Intrinsic(intrinsic) => intrinsic.into(),
            Resolution::Parameter(_) | Resolution::Associated(_) => ReferenceRequirement {
                role: Role::Type,
                arity: Some(0),
            },
            Resolution::Type(name) => {
                let arity = scope
                    .file
                    .declaration(&name)
                    .map(|declaration| match declaration {
                        TypeDeclaration::Struct(identity, _)
                        | TypeDeclaration::Enum(identity, _)
                        | TypeDeclaration::Alias(identity, _)
                        | TypeDeclaration::OpenEnum(identity, _) => identity.constraints.len(),
                    });
                ReferenceRequirement {
                    role: Role::Type,
                    arity,
                }
            }
            Resolution::Trait(_) => ReferenceRequirement {
                role: Role::Trait,
                arity: None,
            },
            Resolution::Imported(_, _) => ReferenceRequirement { role, arity: None },
        };
        if requirement.role != role {
            return Err(Error::conceptual(
                vec![],
                Problem::Role(reference.name.0.clone()),
            ));
        }
        if let Some(expected) = requirement.arity {
            expected.check_arity(reference.arguments.len())?;
        }
        Ok(())
    }

    fn refer_arguments(&self, scope: &Scope) -> Result<(), Error> {
        // A vector's element, and a map's key and value, are inside the
        // enclosure itself. Named arguments stand in an angled enclosure
        // beside their reference.
        let reference = match self {
            Self::Vector(element) => return element.refer(scope, Role::Type).beside(0),
            Self::Map(entry) => {
                let [key, value] = &**entry;
                key.refer(scope, Role::Type).beside(0)?;
                key.keyed(scope).beside(0)?;
                return value.refer(scope, Role::Type).beside(key.span());
            }
            Self::Named(reference) => reference,
            Self::Inline(inline) => &inline.reference,
        };
        let mut at = 0;
        for argument in &reference.arguments {
            argument.refer(scope, Role::Type).beside(at).place(BESIDE)?;
            at += argument.span();
        }
        Ok(())
    }
}

/// The trait whose capability refuses a types-section declaration wrapped
/// around a named structural type.
trait WrapperRefusing {
    fn refuse_wrapper(&self, scope: &Scope) -> Result<(), Error>;
}

impl WrapperRefusing for TypeDeclaration {
    fn refuse_wrapper(&self, scope: &Scope) -> Result<(), Error> {
        let TypeDeclaration::Alias(identity, Reference::Named(wrapped)) = self else {
            return Ok(());
        };
        if wrapped.source.is_some() || !wrapped.arguments.is_empty() {
            return Ok(());
        }
        let structural = match scope.resolve(&wrapped.name) {
            Resolution::Type(name) => {
                scope.file.implied().contains(&name)
                    || matches!(
                        scope.file.declaration(&name),
                        Some(TypeDeclaration::Struct(_, _) | TypeDeclaration::Enum(_, _))
                    )
            }
            Resolution::Intrinsic(_)
            | Resolution::Imported(_, _)
            | Resolution::Trait(_)
            | Resolution::Parameter(_)
            | Resolution::Associated(_)
            | Resolution::Ambiguous(_)
            | Resolution::Undeclared => false,
        };
        if structural {
            return Err(Error::conceptual(
                vec![1],
                Problem::Wrapper(Wrapper_Data {
                    first_string: identity.name.0.clone(),
                    second_string: wrapped.name.0.clone(),
                }),
            ));
        }
        Ok(())
    }
}

impl WrapperRefusing for [Entry] {
    fn refuse_wrapper(&self, scope: &Scope) -> Result<(), Error> {
        let mut at = 0;
        for entry in self {
            if let Entry::Declared(declaration) = entry {
                declaration.refuse_wrapper(scope).beside(at)?;
            }
            at += entry.span();
        }
        Ok(())
    }
}

impl WrapperRefusing for [TypeDeclaration] {
    fn refuse_wrapper(&self, scope: &Scope) -> Result<(), Error> {
        let mut at = 0;
        for declaration in self {
            declaration.refuse_wrapper(scope).beside(at)?;
            at += declaration.span();
        }
        Ok(())
    }
}

impl Checkable for Reference {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.refer(scope, Role::Type)
    }
}

/// A type declared in place is checked as a declaration of the file: outside
/// the identity and trait that enclose it, which it does not take.
impl Checkable for Position {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        match self {
            Position::Referenced(reference) => reference.check(scope),
            Position::Declared(declaration) => declaration.check(&Scope {
                file: scope.file,
                identity: None,
                associated: &[],
                siblings: scope.siblings,
            }),
        }
    }
}

/// The trait whose capability tells whether an alias reaches a name through aliases and intrinsic containers alone.
trait Cycling {
    fn cycles(&self, target: &Name, file: &File, visited: &mut Vec<Name>) -> bool;
    fn cycles_substituting(
        &self,
        target: &Name,
        file: &File,
        visited: &mut Vec<Name>,
        application: AliasApplication<'_>,
    ) -> bool;
}

/// The identity and actual arguments of an alias while its body is followed.
/// Parameter references in that body are replaced before cycle detection.
#[derive(Clone, Copy)]
struct AliasApplication<'a> {
    identity: &'a Identity,
    arguments: &'a [Reference],
}

impl Cycling for Reference {
    fn cycles(&self, target: &Name, file: &File, visited: &mut Vec<Name>) -> bool {
        let reference = match self {
            Self::Vector(element) => return element.cycles(target, file, visited),
            Self::Map(entry) => {
                for part in entry.iter() {
                    if part.cycles(target, file, visited) {
                        return true;
                    }
                }
                return false;
            }
            Self::Named(reference) => reference,
            Self::Inline(inline) => &inline.reference,
        };
        if reference.source.is_some() {
            return reference
                .arguments
                .iter()
                .any(|argument| argument.cycles(target, file, visited));
        }
        if &reference.name == target {
            return true;
        }
        match file.resolve(&reference.name) {
            Resolution::Type(name) => {
                if visited.contains(&name) {
                    return false;
                }
                visited.push(name.clone());
                match file.declaration(&name) {
                    Some(TypeDeclaration::Alias(identity, aliased)) => aliased.cycles_substituting(
                        target,
                        file,
                        visited,
                        AliasApplication {
                            identity,
                            arguments: &reference.arguments,
                        },
                    ),
                    _ => false,
                }
            }
            Resolution::Intrinsic(_) | Resolution::Imported(_, _) => {
                for argument in &reference.arguments {
                    if argument.cycles(target, file, visited) {
                        return true;
                    }
                }
                false
            }
            Resolution::Trait(_)
            | Resolution::Parameter(_)
            | Resolution::Associated(_)
            | Resolution::Ambiguous(_)
            | Resolution::Undeclared => false,
        }
    }

    fn cycles_substituting(
        &self,
        target: &Name,
        file: &File,
        visited: &mut Vec<Name>,
        application: AliasApplication<'_>,
    ) -> bool {
        let reference = match self {
            Self::Vector(element) => {
                return element.cycles_substituting(target, file, visited, application);
            }
            Self::Map(entry) => {
                for part in entry.iter() {
                    if part.cycles_substituting(target, file, visited, application) {
                        return true;
                    }
                }
                return false;
            }
            Self::Named(reference) => reference,
            Self::Inline(inline) => &inline.reference,
        };
        if reference.source.is_none()
            && reference.arguments.is_empty()
            && let Resolution::Parameter(index) = application.identity.resolve(&reference.name)
        {
            return application.arguments[index as usize].cycles(target, file, visited);
        }
        if reference.source.is_some() {
            return reference
                .arguments
                .iter()
                .any(|argument| argument.cycles_substituting(target, file, visited, application));
        }
        if &reference.name == target {
            return true;
        }
        match file.resolve(&reference.name) {
            Resolution::Type(name) => {
                if visited.contains(&name) {
                    return false;
                }
                visited.push(name.clone());
                match file.declaration(&name) {
                    Some(TypeDeclaration::Alias(identity, aliased)) => aliased.cycles_substituting(
                        target,
                        file,
                        visited,
                        AliasApplication {
                            identity,
                            arguments: &reference.arguments,
                        },
                    ),
                    _ => false,
                }
            }
            Resolution::Intrinsic(_) | Resolution::Imported(_, _) => reference
                .arguments
                .iter()
                .any(|argument| argument.cycles_substituting(target, file, visited, application)),
            Resolution::Trait(_)
            | Resolution::Parameter(_)
            | Resolution::Associated(_)
            | Resolution::Ambiguous(_)
            | Resolution::Undeclared => false,
        }
    }
}

/// The trait whose capability finds the declaration of a name in a file.
pub(crate) trait Declaring {
    /// The type declaration named, if the file declares one.
    fn declaration(&self, name: &Name) -> Option<&TypeDeclaration>;
}

impl Declaring for File {
    fn declaration(&self, name: &Name) -> Option<&TypeDeclaration> {
        for placed in self.declarations() {
            if placed.declaration.resolve(name) != Resolution::Undeclared {
                return Some(placed.declaration);
            }
        }
        None
    }
}

/// The trait whose capability finds a trait declaration in a traits file.
trait TraitDeclaring {
    fn trait_declaration(&self, name: &Name) -> Option<&TraitDeclaration>;
}

impl TraitDeclaring for File {
    fn trait_declaration(&self, name: &Name) -> Option<&TraitDeclaration> {
        let File::Library(library) = self else {
            return None;
        };
        library
            .traits
            .iter()
            .find(|declaration| declaration.identity.name == *name)
    }
}

/// The trait whose capability finds an indirect supertrait cycle.
trait Supercycling {
    fn reaches_supertrait(&self, target: &Name, file: &File, visited: &mut Vec<Name>) -> bool;
}

impl Supercycling for Reference {
    fn reaches_supertrait(&self, target: &Name, file: &File, visited: &mut Vec<Name>) -> bool {
        let Some(reference) = self.named() else {
            return false;
        };
        if reference.source.is_some() {
            return false;
        }
        if &reference.name == target {
            return true;
        }
        if visited.contains(&reference.name) {
            return false;
        }
        let Some(declaration) = file.trait_declaration(&reference.name) else {
            return false;
        };
        let TraitBody::Complex { supertraits, .. } = &declaration.body else {
            return false;
        };
        visited.push(reference.name.clone());
        for supertrait in supertraits {
            if supertrait.reaches_supertrait(target, file, visited) {
                return true;
            }
        }
        false
    }
}

impl Checkable for TypeDeclaration {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        let identity = match self {
            TypeDeclaration::Struct(identity, _)
            | TypeDeclaration::Enum(identity, _)
            | TypeDeclaration::Alias(identity, _)
            | TypeDeclaration::OpenEnum(identity, _) => identity,
        };
        if !identity.constraints.is_empty() {
            return Err(Error::conceptual(
                vec![0],
                Problem::Expected(crate::Form::Declaration),
            ));
        }
        identity.name.declare().place(0)?;
        identity.check(scope).place(0)?;
        let inner = Scope {
            file: scope.file,
            identity: Some(identity),
            associated: scope.associated,
            siblings: scope.siblings,
        };
        match self {
            TypeDeclaration::Struct(_, positions) => positions.check_children(&inner).place(1),
            TypeDeclaration::Enum(_, variants) => {
                let mut names = variants.names_in(0);
                for declared in &mut names {
                    declared.path.remove(0);
                    declared.path.insert(0, 1);
                }
                names.distinct()?;
                variants.plural(&identity.name).place(1)?;
                variants.check_children(&inner).place(1)
            }
            TypeDeclaration::Alias(identity, aliased) => {
                aliased.check(&inner).lifted(1)?;
                if aliased.cycles(&identity.name, scope.file, &mut vec![]) {
                    return Err(Error::conceptual(
                        vec![0],
                        Problem::Cycle(identity.name.0.clone()),
                    ));
                }
                Ok(())
            }
            TypeDeclaration::OpenEnum(_, open_enum) => {
                let variants = &open_enum.variants;
                let mut names = variants.names_in(0);
                for declared in &mut names {
                    declared.path.remove(0);
                    declared.path.insert(0, 1);
                }
                names.distinct()?;
                let shared = variants
                    .first()
                    .and_then(|first| first.named_carried(&inner));
                let mut at = 0;
                for variant in variants {
                    let name = variant.title();
                    name.open_variant().place(at).place(1)?;
                    if variant.named_carried(&inner) != shared {
                        return Err(Error::conceptual(
                            vec![1, at],
                            Problem::Carrying(name.0.clone()),
                        ));
                    }
                    at += variant.span();
                }
                variants.check_children(&inner).place(1)
            }
        }
    }
}

/// The trait whose capability refuses a name an open enum cannot hold
/// as a variant. A fixed variant is an ASCII capital then ASCII letters and
/// digits, or it is refused as `Case` of the name; a word added while the
/// system runs is a Datom Codec `CamelId`, uncapitalized, so it never equals a
/// fixed one. `Added` names the generated arm every added variant is held in,
/// so a fixed `Added` is its `Collision`.
trait OpenEnumNaming {
    fn open_variant(&self) -> Result<(), Error>;
}

impl OpenEnumNaming for Name {
    fn open_variant(&self) -> Result<(), Error> {
        let mut glyphs = self.0.chars();
        let capitalized = glyphs
            .next()
            .is_some_and(|glyph| glyph.is_ascii_uppercase());
        if !capitalized || !glyphs.all(|glyph| glyph.is_ascii_alphanumeric()) {
            return Err(Error::conceptual(vec![], Problem::Case(self.0.clone())));
        }
        if self.0 == ADDED {
            return Err(Error::conceptual(
                vec![],
                Problem::Collision(self.0.clone()),
            ));
        }
        Ok(())
    }
}

/// The arm of an open enum that holds every variant added while the
/// system runs.
pub(crate) const ADDED: &str = "Added";

/// The trait whose capability says whether a bare variant of this name
/// carries the type of that name. A variant with a payload of its own
/// carries that payload whatever its name. A name a root implies (a
/// Signal's `Input`) is generated beside the file's own names, and is not
/// a type a bare variant can take.
pub(crate) trait Carrying {
    fn carries(&self, name: &Name) -> bool;
}

impl Carrying for Scope<'_> {
    fn carries(&self, name: &Name) -> bool {
        match self.resolve(name) {
            Resolution::Type(_) => self.file.declaration(name).is_some(),
            Resolution::Imported(_, _) => true,
            Resolution::Intrinsic(intrinsic) => intrinsic.role() == Role::Type,
            Resolution::Trait(_)
            | Resolution::Parameter(_)
            | Resolution::Associated(_)
            | Resolution::Ambiguous(_)
            | Resolution::Undeclared => false,
        }
    }
}

/// The trait whose capability yields the name a variant is written under.
pub(crate) trait Titled {
    fn title(&self) -> &Name;
}

impl Titled for Variant {
    fn title(&self) -> &Name {
        match self {
            Variant::Bare(name)
            | Variant::Typed(name, _)
            | Variant::Struct(name, _)
            | Variant::Enum(name, _) => name,
        }
    }
}

/// The trait whose capability refuses a section of requests that outnumbers
/// the section of replies pairing with it by position: the n-th reply is the
/// n-th request's, so every request has one, and a reply past the last
/// request pairs with none. The first request left without a reply is
/// refused as `Unpaired`, at its path.
trait Pairing {
    fn paired(&self, replies: &[Variant]) -> Result<(), Error>;
}

impl Pairing for [Variant] {
    fn paired(&self, replies: &[Variant]) -> Result<(), Error> {
        let mut at = 0;
        for (index, request) in self.iter().enumerate() {
            if index >= replies.len() {
                return Err(Error::conceptual(
                    vec![at],
                    Problem::Unpaired(request.title().0.clone()),
                ));
            }
            at += request.span();
        }
        Ok(())
    }
}

/// The trait whose capability refuses two inputs whose capabilities in the
/// generated `Answering` would share a name, the input's variant in snake
/// case: the later is a `Collision` of the name, at its path.
trait CapabilityNaming {
    fn capabilities_distinct(&self) -> Result<(), Error>;
}

impl CapabilityNaming for [Variant] {
    fn capabilities_distinct(&self) -> Result<(), Error> {
        let mut names: Vec<String> = Vec::with_capacity(self.len());
        let mut at = 0;
        for input in self {
            let name = input.title().0.snake_case().identifier().to_string();
            if names.contains(&name) {
                return Err(Error::conceptual(vec![at], Problem::Collision(name)));
            }
            names.push(name);
            at += input.span();
        }
        Ok(())
    }
}

/// The trait whose capability yields the type a variant carries by name: the
/// type it is typed with, or the declared or imported type it is named for.
/// A payload declared in place is a type of its own and yields none.
pub(crate) trait NamingCarried {
    fn named_carried(&self, scope: &Scope) -> Option<Reference>;
}

impl NamingCarried for Variant {
    fn named_carried(&self, scope: &Scope) -> Option<Reference> {
        match self {
            Variant::Bare(name) if scope.carries(name) => Some(Reference::Named(NamedReference {
                source: None,
                name: name.clone(),
                arguments: vec![],
            })),
            Variant::Typed(_, reference) => Some(reference.clone()),
            Variant::Bare(_) | Variant::Struct(_, _) | Variant::Enum(_, _) => None,
        }
    }
}

impl Checkable for Variant {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        match self {
            Variant::Bare(name) => {
                name.define()?;
                if let Some(carried) = self.named_carried(scope) {
                    carried.check(scope)?;
                }
                Ok(())
            }
            Variant::Typed(name, reference) => {
                name.define().place(0)?;
                reference.check(scope).lifted(1)
            }
            Variant::Struct(name, positions) => {
                name.define().place(0)?;
                positions.check_children(scope).place(1)
            }
            Variant::Enum(name, variants) => {
                name.define().place(0)?;
                let mut names = variants.names_in(0);
                for declared in &mut names {
                    declared.path.remove(0);
                    declared.path.insert(0, 1);
                }
                names.distinct()?;
                variants.plural(name).place(1)?;
                variants.check_children(scope).place(1)
            }
        }
    }
}

/// The trait whose capability refuses an enum of fewer than two variants,
/// one or none, as `LoneVariant.<enum>` at its variants: an enum has two
/// variants or more. A declared enum is named by its declaration, an enum a
/// variant declares in place by that variant. A Signal's inputs and outputs,
/// an Emission's emissions and
/// outcomes are sections, not enums the file declares, and may hold one or
/// none.
trait Plural {
    fn plural(&self, enumeration: &Name) -> Result<(), Error>;
}

impl Plural for [Variant] {
    fn plural(&self, enumeration: &Name) -> Result<(), Error> {
        if self.len() < 2 {
            return Err(Error::conceptual(
                vec![],
                Problem::LoneVariant(enumeration.0.clone()),
            ));
        }
        Ok(())
    }
}

impl Checkable for TraitDeclaration {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.identity.name.declare().place(0)?;
        self.identity.check(scope).place(0)?;
        let inner = Scope {
            file: scope.file,
            identity: Some(&self.identity),
            associated: match &self.body {
                TraitBody::Simple(_) => &[],
                TraitBody::Complex { types, .. } => types,
            },
            siblings: scope.siblings,
        };
        match &self.body {
            TraitBody::Simple(capabilities) => {
                let mut names = capabilities.names_in(0);
                for declared in &mut names {
                    declared.path.remove(0);
                    declared.path.insert(0, 1);
                }
                names.distinct()?;
                capabilities.check_children(&inner).place(1)
            }
            TraitBody::Complex {
                supertraits,
                types,
                constants,
                capabilities,
            } => {
                for (index, supertrait) in supertraits.iter().enumerate() {
                    if supertrait.reaches_supertrait(
                        &self.identity.name,
                        scope.file,
                        &mut vec![self.identity.name.clone()],
                    ) {
                        return Err(Error::conceptual(
                            vec![1, 0, index as Integer],
                            Problem::Cycle(self.identity.name.0.clone()),
                        ));
                    }
                }
                let mut names = types.names_in(1);
                names.extend(constants.names_in(2));
                names.extend(capabilities.names_in(3));
                for declared in &mut names {
                    declared.path.insert(0, 1);
                }
                names.distinct()?;
                supertraits.refer_each(&inner, Role::Trait, 0).place(1)?;
                types.check_each(&inner, 1).place(1)?;
                constants.check_each(&inner, 2).place(1)?;
                capabilities.check_each(&inner, 3).place(1)
            }
        }
    }
}

impl Checkable for AssociatedType {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.name.declare()?;
        // The bounds stand in the angled enclosure beside the name.
        let mut at = 0;
        for bound in &self.bounds {
            bound.refer(scope, Role::Trait).beside(at).place(BESIDE)?;
            at += bound.span();
        }
        Ok(())
    }
}

impl Checkable for AssociatedConstant {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.name.define().place(0)?;
        if self.name.0 != self.name.0.to_uppercase() {
            return Err(Error::conceptual(
                vec![],
                Problem::Name(self.name.0.clone()),
            ));
        }
        self.ty.check(scope).lifted(1)
    }
}

/// The trait whose capability checks a reference standing in a capability's signature.
trait Signing {
    fn sign(&self, scope: &Scope, place: Place) -> Result<(), Error>;
}

impl Signing for Reference {
    fn sign(&self, scope: &Scope, place: Place) -> Result<(), Error> {
        match self.stance(scope, place) {
            Stance::Bounding | Stance::Bound(_) => self.refer(scope, Role::Trait),
            // A capability's yield may be a `Stream` whole; its input may not.
            Stance::Concrete | Stance::Kept => match place {
                Place::Yield => self.admit(scope, Role::Type),
                Place::Input => self.refer(scope, Role::Type),
            },
        }
    }
}

impl Checkable for Capability {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        self.name.define().place(0)?;
        match &self.signature {
            Signature::Yielding(yields) => yields
                .iter()
                .try_for_each(|yields| yields.sign(scope, Place::Yield).beside(0).place(1)),
            Signature::Taking(inputs, yields) => {
                let mut at = 0;
                for input in inputs {
                    input
                        .sign(scope, Place::Input)
                        .beside(at)
                        .place(0)
                        .place(1)?;
                    at += input.span();
                }
                yields.iter().try_for_each(|yields| {
                    yields.sign(scope, Place::Yield).beside(0).place(1).place(1)
                })
            }
        }
    }
}

impl Checkable for Association {
    fn check(&self, scope: &Scope) -> Result<(), Error> {
        if scope.resolve(&self.identity.name) == Resolution::Undeclared {
            return Err(Error::conceptual(
                vec![],
                Problem::Undeclared(self.identity.name.0.clone()),
            ));
        }
        self.identity.check(scope).place(0)?;
        // The traits borne are named outside the identity that bears them.
        self.traits.refer_each(scope, Role::Trait, 0).place(1)
    }
}

// ---------------------------------------------------------------------------
// Siblings: a source opening with a word is a file beside this one
// ---------------------------------------------------------------------------

/// The trait whose capabilities resolve a source opening with a word against
/// the files beside the file: the sibling it names must stand there, and have
/// each name taken from it. A rooted source is a crate, trusted as it is; and
/// where the file was read from text alone, no sibling is known, and its
/// names are left unresolved.
trait Sibling {
    /// The sibling the source names, refused as `UnknownNamespace` where none
    /// stands beside the file, or where the source is more than one word.
    fn reached<'a>(&self, scope: &Scope<'a>) -> Result<Option<&'a File>, Error>;
    /// Refuse a name the sibling neither declares nor generates, as `UnknownName`.
    fn provides(&self, scope: &Scope, name: &Name) -> Result<(), Error>;
}

impl Sibling for crate::Source {
    fn reached<'a>(&self, scope: &Scope<'a>) -> Result<Option<&'a File>, Error> {
        if self.rooted() {
            return Ok(None);
        }
        let Some(stem) = self.sibling() else {
            let mut written = String::new();
            for segment in self.segments() {
                if !written.is_empty() {
                    written.push(':');
                }
                written.push_str(&segment.0);
            }
            return Err(Error::conceptual(
                vec![],
                Problem::UnknownNamespace(written),
            ));
        };
        let Some(siblings) = scope.siblings else {
            return Ok(None);
        };
        match siblings.sibling(stem) {
            Some(module) => Ok(Some(&module.file)),
            None => Err(Error::conceptual(
                vec![],
                Problem::UnknownNamespace(stem.to_owned()),
            )),
        }
    }

    fn provides(&self, scope: &Scope, name: &Name) -> Result<(), Error> {
        let (Ok(Some(file)), Some(stem)) = (self.reached(scope), self.sibling()) else {
            return Ok(());
        };
        if file.provides(name) {
            return Ok(());
        }
        Err(Error::conceptual(
            vec![],
            Problem::UnknownName(UnknownName_Data {
                first_string: stem.to_owned(),
                second_string: name.0.clone(),
            }),
        ))
    }
}

/// The trait whose capability resolves every import from a sibling: the
/// sibling at the segment heading the import, each name at its own path.
trait Reaching {
    fn reach(&self, scope: &Scope) -> Result<(), Error>;
}

impl Reaching for [Import] {
    fn reach(&self, scope: &Scope) -> Result<(), Error> {
        let mut at = 0;
        for import in self {
            let source = import.source();
            source.reached(scope).place(0).place(at).place(0)?;
            for (site, imported) in import.names().iter().zip(import.imported()) {
                source
                    .provides(scope, &imported.emitted)
                    .under(&site.path)
                    .place(at)
                    .place(0)?;
            }
            at += import.span();
        }
        Ok(())
    }
}

impl Neighbouring for File {
    fn validate_among(&self, siblings: &crate::Nexus) -> Result<(), Error> {
        self.check(&Scope {
            file: self,
            identity: None,
            associated: &[],
            siblings: Some(siblings),
        })
    }
}

impl Validating for File {
    fn validate(&self) -> Result<(), Error> {
        use crate::digest::Planning;
        self.check(&Scope {
            file: self,
            identity: None,
            associated: &[],
            siblings: None,
        })?;
        [("", self)]
            .as_slice()
            .plan(&[])
            .map_err(|refusal| refusal.error)?;
        Ok(())
    }
}
