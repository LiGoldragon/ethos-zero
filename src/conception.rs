//! Conception: structural Protos to Ethos concepts.

use datom_codec::Integer;
use protos::{
    Boundary, Enclosure, Extent, ExtentAccess, PositionAccess, Protos, Protosizable, Separator,
    Symbol,
};

use crate::checking::{CheckingArity, Spanning, Taking};

use crate::{
    ArityProblem, AssociatedConstant, AssociatedType, Association, Capability, ConceptualErroring,
    Constraint, Emission, Entry, Error, Ethosizable, File, Form, Identifiable, Identity, Import,
    Imported, InlineDeclaration, Intrinsic, Library, Matrix, Name, Named, NamedReference,
    OpenEnumeration, Placing, Position, Problem, Process, ProcessDeclaration, Receiver, Reference,
    Root, Signal, Signature, Source, Spelled, Succeeding, TraitBody, TraitDeclaration,
    TypeDeclaration, Variant,
};

pub(crate) trait Conceiving<C> {
    fn conceive(&self) -> Result<C, Error>;
}
impl Ethosizable<File> for Protos {
    type Error = Error;
    fn ethosize(&self) -> Result<File, Self::Error> {
        self.conceive()
    }
}
trait Children {
    fn children(&self, enclosure: Enclosure) -> Option<&[Protos]>;
}
impl Children for Protos {
    fn children(&self, enclosure: Enclosure) -> Option<&[Protos]> {
        match self {
            Protos::Enclosed {
                enclosure: found,
                children,
                ..
            } if *found == enclosure => Some(children),
            _ => None,
        }
    }
}
trait Naming {
    fn name(&self) -> Result<Name, Error>;
}
impl Naming for Symbol {
    fn name(&self) -> Result<Name, Error> {
        Name::try_from(self.0.as_str())
            .map_err(|text| Error::conceptual(vec![], Problem::Name(text)))
    }
}
impl Naming for str {
    fn name(&self) -> Result<Name, Error> {
        Name::try_from(self).map_err(|text| Error::conceptual(vec![], Problem::Name(text)))
    }
}
trait Reading {
    fn list<C>(children: &[Protos]) -> Result<Vec<C>, Error>
    where
        Protos: Conceiving<C>;
}
impl Reading for Protos {
    fn list<C>(children: &[Protos]) -> Result<Vec<C>, Error>
    where
        Protos: Conceiving<C>,
    {
        let mut values = Vec::new();
        for (index, child) in children.iter().enumerate() {
            values.push(<Protos as Conceiving<C>>::conceive(child).place(index as Integer)?);
        }
        Ok(values)
    }
}

impl Conceiving<File> for Protos {
    fn conceive(&self) -> Result<File, Error> {
        let Protos::Headed {
            head,
            constraints,
            separator,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(vec![], Problem::Root));
        };
        if constraints.is_some() || *separator != Separator::Period {
            return Err(Error::conceptual(vec![], Problem::Root));
        };
        match Root::identify(&head.0) {
            Some(Root::Library) => Ok(File::Library(body.conceive().place(1)?)),
            Some(Root::Signal) => Ok(File::Signal(body.conceive().place(1)?)),
            Some(Root::Matrix) => Ok(File::Matrix(body.conceive().place(1)?)),
            Some(Root::Emission) => Ok(File::Emission(body.conceive().place(1)?)),
            Some(Root::Process) => Ok(File::Process(body.conceive().place(1)?)),
            None => match Root::successor(&head.0) {
                Some(successor) => Err(Error::conceptual(
                    vec![0],
                    Problem::Renamed(successor.name().to_owned()),
                )),
                None => Err(Error::conceptual(vec![0], Problem::Root)),
            },
        }
    }
}
trait Sections {
    fn sections(&self, count: usize) -> Result<&[Protos], Error>;
}
impl Sections for Protos {
    fn sections(&self, count: usize) -> Result<&[Protos], Error> {
        let Some(parts) = self.children(Enclosure::Braced) else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::File)));
        };
        if parts.len() != count {
            return Err(Error::conceptual(
                vec![],
                Problem::arity(count as Integer, parts.len() as Integer),
            ));
        };
        Ok(parts)
    }
}
trait Brackets {
    fn bracket<C>(&self) -> Result<Vec<C>, Error>
    where
        Protos: Conceiving<C>;
}
impl Brackets for Protos {
    fn bracket<C>(&self) -> Result<Vec<C>, Error>
    where
        Protos: Conceiving<C>,
    {
        let Some(children) = self.children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Section)));
        };
        Protos::list(children)
    }
}
/// The trait whose capability pairs each node of a list with the angle-bracketed
/// constraints written against it.
///
/// `Option<Integer>` is one type in Ethos and two sibling protos structures: a
/// constrained head that no separator follows is rewound to a bare run, leaving
/// the angled enclosure beside it.
///
/// This re-join is owed to protos, not to Ethos. `Protos::Headed` carries a
/// separator and a body unconditionally, so a name bearing constraints and no
/// body has no node to be read into; for Ethos to read and print
/// `Option<Integer>` as one structure, protos needs such a node -- constraints
/// on a bare run, or an optional separator and body on a headed one -- a reader
/// that keeps the constraints instead of rewinding past them, and a writer that
/// prints the constraints against the name with no space between. Until then
/// the re-join is done here, once, for every list context, and the canonical
/// reprint spells the type `Vector <Integer>`.
///
/// Each pair carries the node, the constraints if any, and the node's own
/// index, so an error still points at the authored position.
trait Constraining {
    fn constrained(&self) -> Vec<(&Protos, Option<&Vec<Protos>>, usize)>;
}
impl Constraining for [Protos] {
    fn constrained(&self) -> Vec<(&Protos, Option<&Vec<Protos>>, usize)> {
        let mut pairs = Vec::new();
        let mut index = 0;
        while index < self.len() {
            let arguments = match self.get(index + 1) {
                Some(Protos::Enclosed {
                    enclosure: Enclosure::Angled,
                    children,
                    ..
                }) => Some(children),
                _ => None,
            };
            pairs.push((&self[index], arguments, index));
            index += if arguments.is_some() { 2 } else { 1 };
        }
        pairs
    }
}
/// Declarations can be introduced by vectors in data definitions. Reference-only
/// positions (such as a Process's gifts or a trait's bounds) just name types.
#[derive(Clone, Copy)]
enum ReferencePlace {
    Data,
    Reference,
}

/// Reads a type reference, using the same list machinery for its arguments.
trait Referencing {
    fn reference(&self, place: ReferencePlace) -> Result<Reference, Error>;
}

/// Attaches the angled arguments of a named reference.
trait Applying {
    fn apply(&mut self, children: &[Protos], place: ReferencePlace) -> Result<(), Error>;
}

impl Applying for Reference {
    fn apply(&mut self, children: &[Protos], place: ReferencePlace) -> Result<(), Error> {
        let Self::Named(reference) = self else {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Reference),
            ));
        };
        reference.arguments = children.references(place)?;
        Ok(())
    }
}

trait References {
    fn references(&self, place: ReferencePlace) -> Result<Vec<Reference>, Error>;
}

impl References for [Protos] {
    fn references(&self, place: ReferencePlace) -> Result<Vec<Reference>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            let mut reference = node.reference(place).place(index as Integer)?;
            if let Some(children) = arguments {
                reference
                    .apply(children, place)
                    .place((index + 1) as Integer)?;
            }
            values.push(reference);
        }
        Ok(values)
    }
}

/// A period or a colon after a capitalized name declares a type in place.
trait DeclaringInPlace {
    fn declares_in_place(&self) -> bool;
}

impl DeclaringInPlace for Protos {
    fn declares_in_place(&self) -> bool {
        match self {
            Protos::Headed {
                separator: Separator::Period,
                ..
            } => true,
            Protos::Headed {
                head,
                separator: Separator::Colon,
                ..
            } => head.0.starts_with(char::is_uppercase),
            _ => false,
        }
    }
}

/// The positions of a struct or the single element of a vector.
trait Positions {
    fn positions(&self) -> Result<Vec<Position>, Error>;
}

impl Positions for [Protos] {
    fn positions(&self) -> Result<Vec<Position>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            if node.declares_in_place() {
                values.push(Position::Declared(node.declared(arguments, index)?));
                continue;
            }
            let mut reference = node
                .reference(ReferencePlace::Data)
                .place(index as Integer)?;
            if let Some(children) = arguments {
                reference
                    .apply(children, ReferencePlace::Data)
                    .place((index + 1) as Integer)?;
            }
            values.push(Position::Referenced(reference));
        }
        Ok(values)
    }
}
trait Declarations {
    fn declarations(&self) -> Result<Vec<TypeDeclaration>, Error>;
}
impl Declarations for [Protos] {
    fn declarations(&self) -> Result<Vec<TypeDeclaration>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            values.push(node.declared(arguments, index)?);
        }
        Ok(values)
    }
}
/// The trait whose capability reads one declaration of a list, at its index,
/// with the angled arguments written beside it.
trait Declaring {
    fn declared(
        &self,
        arguments: Option<&Vec<Protos>>,
        index: usize,
    ) -> Result<TypeDeclaration, Error>;
}
impl Declaring for Protos {
    fn declared(
        &self,
        arguments: Option<&Vec<Protos>>,
        index: usize,
    ) -> Result<TypeDeclaration, Error> {
        let mut declaration: TypeDeclaration = self.conceive().place(index as Integer)?;
        if let Some(children) = arguments {
            let TypeDeclaration::Alias(_, reference) = &mut declaration else {
                return Err(Error::conceptual(
                    vec![(index + 1) as Integer],
                    Problem::Expected(Form::Declaration),
                ));
            };
            reference
                .apply(children, ReferencePlace::Data)
                .place((index + 1) as Integer)?;
        }
        Ok(declaration)
    }
}
trait Variants {
    fn variants(&self) -> Result<Vec<Variant>, Error>;
}
impl Variants for [Protos] {
    fn variants(&self) -> Result<Vec<Variant>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            let mut variant: Variant = node.conceive().place(index as Integer)?;
            if let Some(children) = arguments {
                let Variant::Typed(_, reference) = &mut variant else {
                    return Err(Error::conceptual(
                        vec![(index + 1) as Integer],
                        Problem::Expected(Form::Variant),
                    ));
                };
                reference
                    .apply(children, ReferencePlace::Data)
                    .place((index + 1) as Integer)?;
            }
            values.push(variant);
        }
        Ok(values)
    }
}
trait AssociatedTypes {
    fn associated_types(&self) -> Result<Vec<AssociatedType>, Error>;
}
impl AssociatedTypes for [Protos] {
    fn associated_types(&self) -> Result<Vec<AssociatedType>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            let Protos::Bare { text, .. } = node else {
                return Err(Error::conceptual(
                    vec![index as Integer],
                    Problem::Expected(Form::Trait),
                ));
            };
            let bounds = match arguments {
                Some(children) => Protos::list(children).place((index + 1) as Integer)?,
                None => vec![],
            };
            values.push(AssociatedType {
                name: text.as_str().name().place(index as Integer)?,
                bounds,
            });
        }
        Ok(values)
    }
}
impl Conceiving<Library> for Protos {
    fn conceive(&self) -> Result<Library, Error> {
        let s = self.sections(4)?;
        let Some(declarations) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Section)));
        };
        Ok(Library {
            imports: s[0].imports().place(0)?,
            types: declarations.declarations().place(1)?,
            traits: s[2].bracket().place(2)?,
            associations: s[3].bracket().place(3)?,
        })
    }
}
impl Conceiving<Signal> for Protos {
    fn conceive(&self) -> Result<Signal, Error> {
        let s = self.sections(4)?;
        let Some(inputs) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Section)));
        };
        let Some(outputs) = s[2].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![2], Problem::Expected(Form::Section)));
        };
        let Some(declarations) = s[3].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![3], Problem::Expected(Form::Section)));
        };
        Ok(Signal {
            imports: s[0].imports().place(0)?,
            inputs: inputs.variants().place(1)?,
            outputs: outputs.variants().place(2)?,
            types: declarations.declarations().place(3)?,
        })
    }
}
impl Conceiving<Emission> for Protos {
    fn conceive(&self) -> Result<Emission, Error> {
        let s = self.sections(4)?;
        let Some(emissions) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Section)));
        };
        let Some(outcomes) = s[2].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![2], Problem::Expected(Form::Section)));
        };
        let Some(declarations) = s[3].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![3], Problem::Expected(Form::Section)));
        };
        Ok(Emission {
            imports: s[0].imports().place(0)?,
            emissions: emissions.variants().place(1)?,
            outcomes: outcomes.variants().place(2)?,
            types: declarations.declarations().place(3)?,
        })
    }
}
impl Conceiving<Process> for Protos {
    fn conceive(&self) -> Result<Process, Error> {
        let s = self.sections(3)?;
        let Some(processes) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Section)));
        };
        let Some(declarations) = s[2].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![2], Problem::Expected(Form::Section)));
        };
        Ok(Process {
            imports: s[0].imports().place(0)?,
            processes: Protos::list(processes).place(1)?,
            types: declarations.declarations().place(2)?,
        })
    }
}
/// A process is its name, a period and a brace of two brackets, the
/// configured values and the gifts, and the outcome when there is one.
impl Conceiving<ProcessDeclaration> for Protos {
    fn conceive(&self) -> Result<ProcessDeclaration, Error> {
        let Protos::Headed {
            head,
            constraints: None,
            separator: Separator::Period,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Process)));
        };
        let name = head.name().place(0)?;
        let Some(parts) = body.children(Enclosure::Braced) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Process)));
        };
        if parts.len() < 2 {
            return Err(Error::conceptual(
                vec![1],
                Problem::arity(3, parts.len() as Integer),
            ));
        }
        let Some(configured) = parts[0].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(
                vec![1, 0],
                Problem::Expected(Form::Section),
            ));
        };
        let Some(gifts) = parts[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(
                vec![1, 1],
                Problem::Expected(Form::Section),
            ));
        };
        let outcome = parts[2..].references(ReferencePlace::Reference).place(1)?;
        if outcome.len() > 1 {
            return Err(Error::conceptual(
                vec![1],
                Problem::arity(3, parts.len() as Integer),
            ));
        }
        Ok(ProcessDeclaration {
            name,
            configured: configured
                .references(ReferencePlace::Reference)
                .place(0)
                .place(1)?,
            gifts: gifts
                .references(ReferencePlace::Reference)
                .place(1)
                .place(1)?,
            outcome: outcome.into_iter().next(),
        })
    }
}
impl Conceiving<Matrix> for Protos {
    fn conceive(&self) -> Result<Matrix, Error> {
        let s = self.sections(5)?;
        let Some(records) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![1], Problem::Expected(Form::Section)));
        };
        let Some(changes) = s[2].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![2], Problem::Expected(Form::Section)));
        };
        let Some(answers) = s[3].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![3], Problem::Expected(Form::Section)));
        };
        let Some(types) = s[4].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![4], Problem::Expected(Form::Section)));
        };
        Ok(Matrix {
            imports: s[0].imports().place(0)?,
            records: records.entries().place(1)?,
            changes: changes.entries().place(2)?,
            answers: answers.entries().place(3)?,
            types: types.declarations().place(4)?,
        })
    }
}
/// The trait whose capability reads the entries of a Matrix section: a bare
/// name is a type named, anything else a type declared where it is listed.
trait Entries {
    fn entries(&self) -> Result<Vec<Entry>, Error>;
}
impl Entries for [Protos] {
    fn entries(&self) -> Result<Vec<Entry>, Error> {
        let mut values = Vec::new();
        for (node, arguments, index) in self.constrained() {
            match (node, arguments) {
                (Protos::Bare { text, .. }, None) => {
                    values.push(Entry::Named(text.as_str().name().place(index as Integer)?));
                }
                _ => values.push(Entry::Declared(node.declared(arguments, index)?)),
            }
        }
        Ok(values)
    }
}
/// The trait whose capability reads an imports section.
///
/// A rooted import, from a crate, is a bare run: `:flow_ethos:message:Type`
/// takes one name, and `:protos:` followed by the bracket beside it,
/// `:protos:[ String Integer ]`, takes several. An import opening with a word,
/// from a sibling file, `signal:Total` or `signal:[ Input Output ]`, is one
/// headed structure, each further segment heading the rest; a sibling is one
/// segment, and more are refused when the file is checked.
trait Imports {
    fn imports(&self) -> Result<Vec<Import>, Error>;
}
impl Imports for Protos {
    fn imports(&self) -> Result<Vec<Import>, Error> {
        let Some(children) = self.children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Section)));
        };
        children.imports()
    }
}
impl Imports for [Protos] {
    fn imports(&self) -> Result<Vec<Import>, Error> {
        let mut values = Vec::new();
        let mut index = 0;
        while index < self.len() {
            let at = index as Integer;
            let Protos::Bare { text, .. } = &self[index] else {
                values.push(self[index].conceive().place(at)?);
                index += 1;
                continue;
            };
            if let Some(source) = text.strip_suffix(':') {
                let source = Source::try_from(source)
                    .map_err(|text| Error::conceptual(vec![at], Problem::Name(text)))?;
                let Some(children) = self
                    .get(index + 1)
                    .and_then(|beside| beside.children(Enclosure::Bracketed))
                else {
                    return Err(Error::conceptual(vec![at], Problem::Expected(Form::Import)));
                };
                values.push(Import::Many(source, Protos::list(children).place(at + 1)?));
                index += 2;
                continue;
            }
            let Some((source, imported)) = text.rsplit_once(':') else {
                values.push(self[index].conceive().place(at)?);
                index += 1;
                continue;
            };
            let source = Source::try_from(source)
                .map_err(|text| Error::conceptual(vec![at], Problem::Name(text)))?;
            let imported = match imported.split_once('.') {
                Some((name, emitted)) => Imported {
                    name: name.name().place(at)?,
                    emitted: emitted.name().place(at)?,
                },
                None => {
                    let name = imported.name().place(at)?;
                    Imported {
                        name: name.clone(),
                        emitted: name,
                    }
                }
            };
            values.push(Import::One(source, imported));
            index += 1;
        }
        Ok(values)
    }
}
impl Conceiving<Imported> for Protos {
    fn conceive(&self) -> Result<Imported, Error> {
        let name = match self {
            Protos::Bare { text, .. } => text.as_str().name()?,
            Protos::Headed {
                head,
                separator: Separator::Period,
                body,
                ..
            } => {
                let Protos::Bare { text, .. } = body.as_ref() else {
                    return Err(Error::conceptual(vec![1], Problem::Expected(Form::Import)));
                };
                return Ok(Imported {
                    name: head.name().place(0)?,
                    emitted: text.as_str().name().place(1)?,
                });
            }
            _ => return Err(Error::conceptual(vec![], Problem::Expected(Form::Import))),
        };
        Ok(Imported {
            name: name.clone(),
            emitted: name,
        })
    }
}
impl Conceiving<Import> for Protos {
    fn conceive(&self) -> Result<Import, Error> {
        let Protos::Headed {
            head,
            separator: Separator::Colon,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Import)));
        };
        let source = Source::try_from(head.0.as_str())
            .map_err(|text| Error::conceptual(vec![0], Problem::Name(text)))?;
        if let Protos::Headed {
            constraints: None,
            separator: Separator::Colon,
            ..
        } = body.as_ref()
        {
            // A further segment heads the rest, `tally:signal:[ Input ]`: read
            // whole, and refused when the file is checked, a sibling being one segment.
            return match body.conceive().place(1)? {
                Import::One(inner, imported) => {
                    Ok(Import::One(inner.beneath(&source).place(1)?, imported))
                }
                Import::Many(inner, imported) => {
                    Ok(Import::Many(inner.beneath(&source).place(1)?, imported))
                }
            };
        }
        if let Some(children) = body.children(Enclosure::Bracketed) {
            Ok(Import::Many(source, Protos::list(children).place(1)?))
        } else {
            Ok(Import::One(source, body.conceive().place(1)?))
        }
    }
}
/// The trait whose capability writes a chained source beneath the segment
/// that heads it: `signal` beneath `signal_capsule` is
/// `signal_capsule:signal`.
trait Nesting {
    fn beneath(&self, outer: &Source) -> Result<Source, Error>;
}
impl Nesting for Source {
    fn beneath(&self, outer: &Source) -> Result<Source, Error> {
        let mut text = String::new();
        for segment in outer.segments().iter().chain(self.segments()) {
            if !text.is_empty() {
                text.push(':');
            }
            text.push_str(&segment.0);
        }
        Source::try_from(text.as_str())
            .map_err(|text| Error::conceptual(vec![], Problem::Name(text)))
    }
}
impl Conceiving<Reference> for Protos {
    fn conceive(&self) -> Result<Reference, Error> {
        self.reference(ReferencePlace::Reference)
    }
}

impl Referencing for Protos {
    fn reference(&self, place: ReferencePlace) -> Result<Reference, Error> {
        match self {
            Protos::Bare { text, .. } => match text.rsplit_once(':') {
                // A rooted reference, `:protos:Error`, names its source in place.
                Some((source, name)) if text.starts_with(':') => {
                    Ok(Reference::Named(NamedReference {
                        source: Some(
                            Source::try_from(source)
                                .map_err(|text| Error::conceptual(vec![], Problem::Name(text)))?,
                        ),
                        name: name.name()?,
                        arguments: vec![],
                    }))
                }
                _ => Ok(Reference::Named(NamedReference {
                    source: None,
                    name: text.as_str().name()?,
                    arguments: vec![],
                })),
            },
            Protos::Enclosed {
                enclosure: Enclosure::WhiteBracketed,
                children,
                ..
            } => {
                let element = match place {
                    ReferencePlace::Data => {
                        let mut elements = children.positions()?;
                        Intrinsic::Vector.arity().check_arity(elements.len())?;
                        match elements.remove(0) {
                            Position::Referenced(reference) => reference,
                            Position::Declared(declaration) => {
                                let name = crate::checking::Identified::identity(&declaration)
                                    .name
                                    .clone();
                                Reference::Inline(Box::new(InlineDeclaration {
                                    reference: NamedReference {
                                        name,
                                        source: None,
                                        arguments: vec![],
                                    },
                                    declaration,
                                }))
                            }
                        }
                    }
                    ReferencePlace::Reference => {
                        let mut elements = children.references(place)?;
                        Intrinsic::Vector.arity().check_arity(elements.len())?;
                        elements.remove(0)
                    }
                };
                Ok(Reference::Vector(Box::new(element)))
            }
            Protos::Headed {
                head,
                separator: Separator::Colon,
                body,
                ..
            } => {
                let Reference::Named(mut r) = body.reference(place).place(1)? else {
                    return Err(Error::conceptual(
                        vec![1],
                        Problem::Expected(Form::Reference),
                    ));
                };
                if r.source.as_ref().is_some_and(Spelled::rooted) {
                    return Err(Error::conceptual(
                        vec![1],
                        Problem::Expected(Form::Reference),
                    ));
                }
                let source = Source::try_from(head.0.as_str())
                    .map_err(|text| Error::conceptual(vec![0], Problem::Name(text)))?;
                // A further segment heads the rest, `std:sync:Mutex`: read whole,
                // and refused when the file is checked, a sibling being one segment.
                r.source = Some(match &r.source {
                    Some(inner) => inner.beneath(&source).place(1)?,
                    None => source,
                });
                Ok(Reference::Named(r))
            }
            _ => Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Reference),
            )),
        }
    }
}
/// The trait whose capability reads the body of an alias written with the
/// import inline, the colon in place of the period: in `Topic:custom:Name`,
/// the body `custom:Name` is the sibling `custom` and the name `Name`.
trait Rooting {
    fn rooted(&self) -> Result<Reference, Error>;
}
impl Rooting for Protos {
    fn rooted(&self) -> Result<Reference, Error> {
        let mut source = String::new();
        let mut node = self;
        let mut depth = Vec::new();
        while let Protos::Headed {
            head,
            constraints: None,
            separator: Separator::Colon,
            body,
            ..
        } = node
        {
            if !source.is_empty() {
                source.push(':');
            }
            source.push_str(&head.0);
            depth.push(1);
            node = body;
        }
        let Protos::Bare { text, .. } = node else {
            return Err(Error::conceptual(depth, Problem::Expected(Form::Reference)));
        };
        if source.is_empty() {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Reference),
            ));
        }
        let name = Name::try_from(text.as_str())
            .map_err(|text| Error::conceptual(depth, Problem::Name(text)))?;
        let source = Source::try_from(source.as_str())
            .map_err(|text| Error::conceptual(vec![0], Problem::Name(text)))?;
        Ok(Reference::Named(NamedReference {
            source: Some(source),
            name,
            arguments: vec![],
        }))
    }
}
impl Conceiving<TypeDeclaration> for Protos {
    fn conceive(&self) -> Result<TypeDeclaration, Error> {
        if let Protos::Headed {
            head,
            constraints: None,
            separator: Separator::Colon,
            body,
            ..
        } = self
        {
            let identity = Identity {
                name: head.name().place(0)?,
                constraints: vec![],
            };
            return Ok(TypeDeclaration::Alias(identity, body.rooted().place(1)?));
        }
        let Protos::Headed {
            head,
            constraints,
            separator: Separator::Period,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Declaration),
            ));
        };
        if constraints.is_some() {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Declaration),
            ));
        }
        let identity = Identity {
            name: head.name().place(0)?,
            constraints: vec![],
        };
        if let Some(p) = body.children(Enclosure::Braced) {
            Ok(TypeDeclaration::Struct(identity, p.positions().place(1)?))
        } else if let Some(v) = body.children(Enclosure::Bracketed) {
            Ok(TypeDeclaration::Enum(identity, v.variants().place(1)?))
        } else if let Some(read) = body.parenthesized() {
            let list = read?;
            let variants = list
                .children(Enclosure::Bracketed)
                .unwrap_or_default()
                .variants()
                .place(1)?;
            Ok(TypeDeclaration::OpenEnum(
                identity,
                variants.open_enumeration().place(1)?,
            ))
        } else {
            Ok(TypeDeclaration::Alias(
                identity,
                body.reference(ReferencePlace::Data).place(1)?,
            ))
        }
    }
}
/// The trait whose capability reads what a parenthesis holds as the list a
/// bracket would: Protos reads `( … )` as opaque text, which an open enum's
/// declaration holds its variants in. The list's extents are those
/// of the source, so an error inside the parenthesis is found where it lies.
pub(crate) trait Parenthesizing {
    fn parenthesized(&self) -> Option<Result<Protos, protos::Error>>;
}
impl Parenthesizing for Protos {
    fn parenthesized(&self) -> Option<Result<Protos, protos::Error>> {
        let Protos::Opaque {
            extent,
            boundary: Boundary::Parentheses,
            content,
        } = self
        else {
            return None;
        };
        // The bracket stands where the opening parenthesis stood, so an
        // offset in the bracketed text is the content's offset in the source.
        let offset = extent.start().get();
        let text = format!("[{content}]");
        Some(match <str as Protosizable>::protosize(&text) {
            Ok(list) => Ok((&list).displaced(offset)),
            Err(error) => Err(protos::Error {
                extent: error.extent.displaced(offset),
                problem: error.problem,
            }),
        })
    }
}
/// The trait whose capability moves a read tree's extents by an offset.
trait Displacing {
    type Displaced;
    fn displaced(self, offset: usize) -> Self::Displaced;
}
impl Displacing for Extent {
    type Displaced = Extent;
    fn displaced(self, offset: usize) -> Extent {
        Extent::from_offsets(self.start().get() + offset, self.end().get() + offset)
    }
}
impl Displacing for &Protos {
    type Displaced = Protos;
    fn displaced(self, offset: usize) -> Protos {
        match self {
            Protos::Headed {
                extent,
                head,
                constraints,
                separator,
                body,
            } => Protos::Headed {
                extent: extent.displaced(offset),
                head: head.clone(),
                constraints: constraints
                    .as_ref()
                    .map(|node| Box::new(node.as_ref().displaced(offset))),
                separator: *separator,
                body: Box::new(body.as_ref().displaced(offset)),
            },
            Protos::Enclosed {
                extent,
                enclosure,
                children,
            } => Protos::Enclosed {
                extent: extent.displaced(offset),
                enclosure: *enclosure,
                children: children
                    .iter()
                    .map(|child| child.displaced(offset))
                    .collect(),
            },
            Protos::Opaque {
                extent,
                boundary,
                content,
            } => Protos::Opaque {
                extent: extent.displaced(offset),
                boundary: *boundary,
                content: content.clone(),
            },
            Protos::Bare { extent, text } => Protos::Bare {
                extent: extent.displaced(offset),
                text: text.clone(),
            },
        }
    }
}
/// The trait whose capability reads an open enum's variants: each a
/// bare name, or a name carrying a type, every one carrying the same.
trait OpenEnumerating {
    fn open_enumeration(self) -> Result<OpenEnumeration, Error>;
}
impl OpenEnumerating for Vec<Variant> {
    fn open_enumeration(self) -> Result<OpenEnumeration, Error> {
        let mut names = Vec::with_capacity(self.len());
        let mut carried: Option<Option<Reference>> = None;
        let mut at = 0;
        for variant in self {
            let index = at;
            at += variant.span();
            let (name, carrying) = match variant {
                Variant::Bare(name) => (name, None),
                Variant::Typed(name, reference) => (name, Some(reference)),
                Variant::Struct(_, _) | Variant::Enum(_, _) => {
                    return Err(Error::conceptual(
                        vec![index, 1],
                        Problem::Expected(Form::Reference),
                    ));
                }
            };
            match &carried {
                None => carried = Some(carrying),
                Some(first) if *first == carrying => {}
                Some(_) => {
                    return Err(Error::conceptual(
                        vec![index],
                        Problem::Carrying(name.0.clone()),
                    ));
                }
            }
            names.push(name);
        }
        Ok(OpenEnumeration {
            names,
            carried: carried.flatten(),
        })
    }
}
impl Conceiving<Variant> for Protos {
    fn conceive(&self) -> Result<Variant, Error> {
        match self {
            Protos::Bare { text, .. } => Ok(Variant::Bare(text.as_str().name()?)),
            Protos::Headed {
                head,
                separator: Separator::Period,
                body,
                ..
            } => {
                let n = head.name().place(0)?;
                if let Some(p) = body.children(Enclosure::Braced) {
                    Ok(Variant::Struct(n, p.positions().place(1)?))
                } else if let Some(v) = body.children(Enclosure::Bracketed) {
                    Ok(Variant::Enum(n, v.variants().place(1)?))
                } else {
                    Ok(Variant::Typed(
                        n,
                        body.reference(ReferencePlace::Data).place(1)?,
                    ))
                }
            }
            _ => Err(Error::conceptual(vec![], Problem::Expected(Form::Variant))),
        }
    }
}

impl Conceiving<Constraint> for Protos {
    fn conceive(&self) -> Result<Constraint, Error> {
        if let Some(c) = self.children(Enclosure::Bracketed) {
            Ok(Constraint::Many(Protos::list(c)?))
        } else {
            Ok(Constraint::One(self.conceive()?))
        }
    }
}
impl Conceiving<Receiver> for Separator {
    fn conceive(&self) -> Result<Receiver, Error> {
        Ok(match self {
            Separator::Period => Receiver::Shared,
            Separator::Exclamation => Receiver::Mutable,
            Separator::Colon => Receiver::Static,
        })
    }
}
impl Conceiving<AssociatedType> for Protos {
    fn conceive(&self) -> Result<AssociatedType, Error> {
        match self {
            Protos::Bare { text, .. } => Ok(AssociatedType {
                name: text.as_str().name()?,
                bounds: vec![],
            }),
            Protos::Headed {
                head, constraints, ..
            } => Ok(AssociatedType {
                name: head.name().place(0)?,
                bounds: match constraints.as_deref() {
                    Some(Protos::Enclosed { children, .. }) => Protos::list(children).place(0)?,
                    _ => vec![],
                },
            }),
            _ => Err(Error::conceptual(vec![], Problem::Expected(Form::Trait))),
        }
    }
}
impl Conceiving<AssociatedConstant> for Protos {
    fn conceive(&self) -> Result<AssociatedConstant, Error> {
        let Protos::Headed {
            head,
            separator: Separator::Period,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Constant)));
        };
        Ok(AssociatedConstant {
            name: head.name().place(0)?,
            ty: body.conceive().place(1)?,
        })
    }
}
impl Conceiving<Capability> for Protos {
    fn conceive(&self) -> Result<Capability, Error> {
        let Protos::Headed {
            head,
            separator,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Capability),
            ));
        };
        let name = head.name().place(0)?;
        let receiver = separator.conceive()?;
        if let Some(y) = body.children(Enclosure::Bracketed) {
            let yields = y.references(ReferencePlace::Reference).place(1)?;
            if yields.len() > 1 {
                return Err(Error::conceptual(vec![1], Problem::Yield));
            };
            return Ok(Capability {
                name,
                receiver,
                signature: Signature::Yielding(yields.into_iter().next()),
            });
        };
        let sections = body.sections(2).place(1)?;
        let Some(input_nodes) = sections[0].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(
                vec![1, 0],
                Problem::Expected(Form::Capability),
            ));
        };
        let inputs = input_nodes
            .references(ReferencePlace::Reference)
            .place(0)
            .place(1)?;
        let Some(y) = sections[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(
                vec![1, 1],
                Problem::Expected(Form::Capability),
            ));
        };
        let yields = y.references(ReferencePlace::Reference).place(1).place(1)?;
        if yields.len() > 1 {
            return Err(Error::conceptual(vec![1, 1], Problem::Yield));
        };
        Ok(Capability {
            name,
            receiver,
            signature: Signature::Taking(inputs, yields.into_iter().next()),
        })
    }
}
impl Conceiving<TraitDeclaration> for Protos {
    fn conceive(&self) -> Result<TraitDeclaration, Error> {
        let Protos::Headed {
            head,
            constraints,
            separator: Separator::Period,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(vec![], Problem::Expected(Form::Trait)));
        };
        let identity = Identity {
            name: head.name().place(0)?,
            constraints: match constraints.as_deref() {
                Some(Protos::Enclosed { children, .. }) => Protos::list(children).place(0)?,
                _ => vec![],
            },
        };
        if let Some(c) = body.children(Enclosure::Bracketed) {
            return Ok(TraitDeclaration {
                identity,
                body: TraitBody::Simple(Protos::list(c).place(1)?),
            });
        };
        let s = body.sections(4).place(1)?;
        let Some(types) = s[1].children(Enclosure::Bracketed) else {
            return Err(Error::conceptual(
                vec![1, 1],
                Problem::Expected(Form::Trait),
            ));
        };
        Ok(TraitDeclaration {
            identity,
            body: TraitBody::Complex {
                supertraits: s[0].bracket().place(0).place(1)?,
                types: types.associated_types().place(1).place(1)?,
                constants: s[2].bracket().place(2).place(1)?,
                capabilities: s[3].bracket().place(3).place(1)?,
            },
        })
    }
}
impl Conceiving<Association> for Protos {
    fn conceive(&self) -> Result<Association, Error> {
        let Protos::Headed {
            head,
            separator: Separator::Period,
            body,
            ..
        } = self
        else {
            return Err(Error::conceptual(
                vec![],
                Problem::Expected(Form::Association),
            ));
        };
        Ok(Association {
            identity: Identity {
                name: head.name().place(0)?,
                constraints: vec![],
            },
            traits: body.bracket().place(1)?,
        })
    }
}
