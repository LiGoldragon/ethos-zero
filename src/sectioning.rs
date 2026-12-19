//! Sectioning: a file's sections by role, whatever its root, and every type
//! it declares, in place or at the top of its types section.
//!
//! Signal and Emission share one shape: imports, the variants of a
//! request enum, the variants of a reply enum, the types they carry. Signal
//! implies `Input` and `Output`; Emission implies `Emission` and `Outcome`. Library, Matrix and
//! Process imply nothing yet: a Process's enums need the Nexus's other roots.
//!
//! A struct position may declare its type in place, `Brief.String`; that
//! type is a declaration of the file like any other, named by its own name,
//! and found by walking the declarations and the implied enums' variants.

use datom_codec::{Integer, Path};

use crate::checking::Spanning;
use crate::{
    Entry, File, Import, Name, NamedReference, Position, Reference, TypeDeclaration, Variant,
};

/// An enum a root implies: its name, its variants, and where each variant
/// is written in its file, the path of its name.
pub(crate) struct Implied {
    pub(crate) name: Name,
    pub(crate) variants: Vec<Variant>,
    pub(crate) sites: Vec<Path>,
}

/// A section of the file that lists type declarations: its index, and each
/// declaration with the Protos index of its node in the section.
pub(crate) struct Listed<'a> {
    pub(crate) section: Integer,
    pub(crate) declarations: Vec<(Integer, &'a TypeDeclaration)>,
}

/// A type declaration and the path of its node from the file's body.
pub(crate) struct Placed<'a> {
    pub(crate) path: Path,
    pub(crate) declaration: &'a TypeDeclaration,
}

/// The trait whose capabilities read a file's sections by role.
pub(crate) trait Sectioning {
    /// Where imported names come from.
    fn imports(&self) -> &[Import];
    /// The types section's declarations.
    fn types(&self) -> &[TypeDeclaration];
    /// The index of the types section.
    fn types_section(&self) -> Integer;
    /// Every section that lists type declarations, in section order: the
    /// types section, and for a Matrix its records, changes and answers
    /// before it, where an entry that names a type declares none.
    fn listed(&self) -> Vec<Listed<'_>>;
    /// The declarations the sections list at their top, in section order.
    fn listed_declarations(&self) -> Vec<&TypeDeclaration>;
    /// The enums the root implies, in section order.
    fn implied_enums(&self) -> Vec<Implied>;
}

impl Sectioning for File {
    fn imports(&self) -> &[Import] {
        match self {
            File::Library(library) => &library.imports,
            File::Signal(signal) => &signal.imports,
            File::Matrix(memory) => &memory.imports,
            File::Emission(emission) => &emission.imports,
            File::Process(process) => &process.imports,
        }
    }

    fn types(&self) -> &[TypeDeclaration] {
        match self {
            File::Library(library) => &library.types,
            File::Signal(signal) => &signal.types,
            File::Matrix(memory) => &memory.types,
            File::Emission(emission) => &emission.types,
            File::Process(process) => &process.types,
        }
    }

    fn types_section(&self) -> Integer {
        match self {
            File::Library(_) => 1,
            File::Process(_) => 2,
            File::Matrix(_) => 4,
            File::Signal(_) | File::Emission(_) => 3,
        }
    }

    fn listed(&self) -> Vec<Listed<'_>> {
        let mut sections = Vec::new();
        let entered = match self {
            File::Matrix(memory) => vec![
                (1, &memory.records),
                (2, &memory.changes),
                (3, &memory.answers),
            ],
            File::Emission(emission) => vec![(1, &emission.emissions)],
            File::Library(_) | File::Signal(_) | File::Process(_) => vec![],
        };
        {
            for (section, entries) in entered {
                let mut declarations = Vec::new();
                let mut at = 0;
                for entry in entries {
                    match entry {
                        Entry::Declared(declaration) => {
                            declarations.push((at, declaration));
                            at += declaration.span();
                        }
                        Entry::Named(_) => at += 1,
                    }
                }
                sections.push(Listed {
                    section,
                    declarations,
                });
            }
        }
        let mut declarations = Vec::new();
        let mut at = 0;
        for declaration in self.types() {
            declarations.push((at, declaration));
            at += declaration.span();
        }
        sections.push(Listed {
            section: self.types_section(),
            declarations,
        });
        sections
    }

    fn listed_declarations(&self) -> Vec<&TypeDeclaration> {
        let mut declarations = Vec::new();
        for listed in self.listed() {
            for (_, declaration) in listed.declarations {
                declarations.push(declaration);
            }
        }
        declarations
    }

    fn implied_enums(&self) -> Vec<Implied> {
        let (request, requests, requested, reply, replies) = match self {
            File::Library(_) | File::Matrix(_) | File::Process(_) => return vec![],
            File::Signal(signal) => (
                "Input",
                signal.inputs.clone(),
                signal.inputs.sites(1),
                "Output",
                signal.outputs.clone(),
            ),
            // Each emission is a type of its own name, and its variant in the
            // enum is written bare: it carries that type, or nothing where it
            // is a unit of its own. Each outcome is a variant as written.
            File::Emission(emission) => (
                "Emission",
                emission.emissions.bare(),
                emission.emissions.sites(1),
                "Outcome",
                emission.outcomes.clone(),
            ),
        };
        vec![
            Implied {
                name: Name::try_from(request).expect("static identifier"),
                variants: requests,
                sites: requested,
            },
            Implied {
                name: Name::try_from(reply).expect("static identifier"),
                sites: replies.sites(2),
                variants: replies,
            },
        ]
    }
}

/// The trait whose capability gives where each element of a section is
/// written: the path of its name, `[ section at 0 ]` under a head and
/// `[ section at ]` where it is bare.
trait Siting {
    fn sites(&self, section: Integer) -> Vec<Path>;
}

impl Siting for [Variant] {
    fn sites(&self, section: Integer) -> Vec<Path> {
        let mut at = 0;
        let mut sites = Vec::with_capacity(self.len());
        for variant in self {
            sites.push(match variant {
                Variant::Bare(_) => vec![section, at],
                _ => vec![section, at, 0],
            });
            at += variant.span();
        }
        sites
    }
}

impl Siting for [Entry] {
    fn sites(&self, section: Integer) -> Vec<Path> {
        let mut at = 0;
        let mut sites = Vec::with_capacity(self.len());
        for entry in self {
            sites.push(match entry {
                Entry::Named(_) => vec![section, at],
                Entry::Declared(_) => vec![section, at, 0],
            });
            at += entry.span();
        }
        sites
    }
}

/// The trait whose capability writes the entries of an Emission's section
/// as the bare variants of its enum, each named for its type.
trait Baring {
    fn bare(&self) -> Vec<Variant>;
}

impl Baring for [Entry] {
    fn bare(&self) -> Vec<Variant> {
        self.iter()
            .map(|entry| match entry {
                Entry::Declared(declaration) => Variant::Bare(
                    crate::checking::Identified::identity(declaration)
                        .name
                        .clone(),
                ),
                Entry::Named(name) => Variant::Bare(name.clone()),
            })
            .collect()
    }
}

/// The trait whose capabilities list every type declaration of a file.
pub(crate) trait Hoisting {
    /// Every declaration: each of the types section in order, each followed
    /// by those declared in place within it, then those declared in place in
    /// the implied enums' variants.
    fn declarations(&self) -> Vec<Placed<'_>>;
    /// Only the declarations made in place, in the same order.
    fn inlined(&self) -> Vec<Placed<'_>>;
}

impl Hoisting for File {
    fn declarations(&self) -> Vec<Placed<'_>> {
        let mut placed = Vec::new();
        for listed in self.listed() {
            for (at, declaration) in listed.declarations {
                declaration.hoist(vec![listed.section, at], &mut placed);
            }
        }
        // A Signal declares in place within its inputs and outputs, and an
        // Emission within its outcomes; its emissions are listed above.
        if let File::Signal(signal) = self {
            signal.inputs.hoist_variants(vec![1], &mut placed);
            signal.outputs.hoist_variants(vec![2], &mut placed);
        }
        if let File::Emission(emission) = self {
            emission.outcomes.hoist_variants(vec![2], &mut placed);
        }
        placed
    }

    // A declaration of the types section sits at `[ section at ]`; one
    // declared in place sits deeper.
    fn inlined(&self) -> Vec<Placed<'_>> {
        let mut inlined = Vec::new();
        for placed in self.declarations() {
            if placed.path.len() > 2 {
                inlined.push(placed);
            }
        }
        inlined
    }
}

/// The trait whose capabilities walk the declarations below a node.
trait Hoist {
    fn hoist<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>);
}

/// The trait whose capability walks the declarations in a list of positions.
trait PositionsHoisting {
    fn hoist_positions<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>);
}

/// The trait whose capability walks the declarations in a list of variants.
trait VariantsHoisting {
    fn hoist_variants<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>);
}

impl Hoist for TypeDeclaration {
    fn hoist<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>) {
        let mut body = path.clone();
        body.push(1);
        let mut beside = path.clone();
        if let Some(at) = beside.last_mut() {
            *at += 1;
        }
        placed.push(Placed {
            path,
            declaration: self,
        });
        match self {
            TypeDeclaration::Struct(_, positions) => positions.hoist_positions(body, placed),
            TypeDeclaration::Enum(_, variants) => variants.hoist_variants(body, placed),
            TypeDeclaration::Alias(_, reference) => reference.hoist_reference(body, beside, placed),
            // Every variant carries the one type: what it declares in place
            // is declared once, at the first variant.
            TypeDeclaration::OpenEnum(_, open_enum) => {
                if let Some(Variant::Typed(_, carried)) = open_enum.variants.first() {
                    let mut node = body.clone();
                    node.extend([0, 1]);
                    let mut beside = body;
                    beside.push(1);
                    carried.hoist_reference(node, beside, placed);
                }
            }
        }
    }
}

impl PositionsHoisting for [Position] {
    fn hoist_positions<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>) {
        let mut at = 0;
        for position in self {
            let mut here = path.clone();
            here.push(at);
            match position {
                Position::Declared(declaration) => declaration.hoist(here, placed),
                Position::Referenced(reference) => {
                    let mut beside = path.clone();
                    beside.push(at + 1);
                    reference.hoist_reference(here, beside, placed);
                }
            }
            at += position.span();
        }
    }
}

impl VariantsHoisting for [Variant] {
    fn hoist_variants<'a>(&'a self, path: Path, placed: &mut Vec<Placed<'a>>) {
        let mut at = 0;
        for variant in self {
            let mut body = path.clone();
            body.extend([at, 1]);
            match variant {
                Variant::Struct(_, positions) => positions.hoist_positions(body, placed),
                Variant::Enum(_, variants) => variants.hoist_variants(body, placed),
                Variant::Typed(_, reference) => {
                    let mut beside = path.clone();
                    beside.push(at + 1);
                    reference.hoist_reference(body, beside, placed);
                }
                Variant::Bare(_) => {}
            }
            at += variant.span();
        }
    }
}

/// Walks declarations below a type reference. Its arguments stand beside the
/// reference node; a white bracket or a white brace puts its elements and their angle lists inside.
trait ReferenceHoisting {
    fn hoist_reference<'a>(&'a self, node: Path, beside: Path, placed: &mut Vec<Placed<'a>>);
}

impl ReferenceHoisting for Reference {
    fn hoist_reference<'a>(&'a self, node: Path, beside: Path, placed: &mut Vec<Placed<'a>>) {
        match self {
            Reference::Named(reference) => {
                let mut at = 0;
                for argument in &reference.arguments {
                    let mut argument_node = beside.clone();
                    argument_node.push(at);
                    let mut argument_beside = beside.clone();
                    argument_beside.push(at + 1);
                    argument.hoist_reference(argument_node, argument_beside, placed);
                    at += argument.span();
                }
            }
            Reference::Vector(element) => {
                let mut child = node.clone();
                child.push(0);
                let mut next = node;
                next.push(1);
                element.hoist_reference(child, next, placed);
            }
            Reference::Map(entry) => {
                let mut at = 0;
                for part in entry.iter() {
                    let mut child = node.clone();
                    child.push(at);
                    let mut next = node.clone();
                    next.push(at + 1);
                    part.hoist_reference(child, next, placed);
                    at += part.span();
                }
            }
            Reference::Inline(inline) => inline.declaration.hoist(node, placed),
        }
    }
}

/// The trait whose capability yields the type a position holds, by reference:
/// a declaration in place is held by its name.
pub(crate) trait Referencing {
    fn reference(&self) -> Reference;
}

impl Referencing for Position {
    fn reference(&self) -> Reference {
        match self {
            Position::Referenced(reference) => reference.clone(),
            Position::Declared(declaration) => Reference::Named(NamedReference {
                source: None,
                name: crate::checking::Identified::identity(declaration)
                    .name
                    .clone(),
                arguments: vec![],
            }),
        }
    }
}

/// The trait whose capability yields every position's type by reference.
pub(crate) trait ReferencingEach {
    fn references(&self) -> Vec<Reference>;
}

impl ReferencingEach for [Position] {
    fn references(&self) -> Vec<Reference> {
        self.iter().map(Referencing::reference).collect()
    }
}
