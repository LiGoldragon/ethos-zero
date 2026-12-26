//! Protos Datom: data. The place gives the type, the text carries the value.

use std::collections::BTreeMap;

use crate::problem::{Arity, Feathers, Found, Problem, Twice, Unknown, Wanted};
use crate::reading::{Error, Structuring};
use crate::structure::{Built, Envelope, Extent, Form, Refusing, Separator, Structure};
use crate::writing::{Feathering, Textualizable};

/// A value that becomes a structure.
pub trait Datomizable {
    fn datomize(&self) -> Structure;

    /// Its text.
    fn datom(&self) -> String {
        self.datomize().textualize()
    }
}

/// A type whose values are composed from structures.
pub trait Composable: Sized {
    fn compose(structure: &Structure) -> Result<Self, Error>;

    /// The value this text is.
    fn read(text: &str) -> Result<Self, Error> {
        Self::compose(&text.structure()?)
    }
}

/// A type whose text is an envelope: a struct, a vector, a map. What it holds
/// is given and taken apart from the envelope, so that a structural enum can
/// write it in another one.
pub trait Enveloping: Sized {
    const ENVELOPE: Envelope;
    fn held(&self) -> Vec<Structure>;
    fn gather(extent: Extent, held: &[Structure]) -> Result<Self, Error>;
}

/// `Datomizable` and `Composable`, of a type that is `Enveloping`.
#[macro_export]
macro_rules! by_envelope {
    ([$($given:tt)*] $type:ty) => {
        impl<$($given)*> $crate::Datomizable for $type {
            fn datomize(&self) -> $crate::Structure {
                let envelope = <Self as $crate::Enveloping>::ENVELOPE;
                $crate::Built::built($crate::Form::Enveloped(
                    envelope,
                    $crate::Enveloping::held(self),
                ))
            }
        }

        impl<$($given)*> $crate::Composable for $type {
            fn compose(structure: &$crate::Structure) -> Result<Self, $crate::Error> {
                let envelope = <Self as $crate::Enveloping>::ENVELOPE;
                let held = $crate::structure::Opened::opened(structure, envelope)?;
                $crate::Enveloping::gather(structure.extent, held)
            }
        }
    };
}

/// A struct: its fields, then the optional ones at its end, which can be left
/// out, the last first.
#[macro_export]
macro_rules! sculpted {
    ($type:ident { $($field:ident)* } { $($optional:ident)* }) => {
        impl $crate::Enveloping for $type {
            const ENVELOPE: $crate::Envelope = $crate::Envelope::Sculpted;

            fn held(&self) -> std::vec::Vec<$crate::Structure> {
                #[allow(unused_mut)]
                let mut held = vec![$($crate::Datomizable::datomize(&self.$field)),*];
                $crate::datom::Trailing::trail(
                    &mut held,
                    vec![$(self.$optional.as_ref().map($crate::Datomizable::datomize)),*],
                );
                held
            }

            fn gather(
                extent: $crate::Extent,
                held: &[$crate::Structure],
            ) -> Result<Self, $crate::Error> {
                #[allow(unused_mut)]
                let mut places = $crate::datom::Places { extent, held, taken: 0 };
                let wanted = <[&str]>::len(&[$(stringify!($field)),*]);
                let optional = <[&str]>::len(&[$(stringify!($optional)),*]);
                $crate::datom::Placing::measure(&places, wanted, optional)?;
                Result::Ok(Self {
                    $($field: $crate::datom::Placing::place(&mut places)?,)*
                    $($optional: $crate::datom::Placing::place_optional(&mut places)?,)*
                })
            }
        }

        $crate::by_envelope!([] $type);
    };
}

/// A vector or a map: it is what it wraps, under its own name.
#[macro_export]
macro_rules! held {
    ($type:ident $wrapped:ty) => {
        impl $crate::Enveloping for $type {
            const ENVELOPE: $crate::Envelope = <$wrapped as $crate::Enveloping>::ENVELOPE;

            fn held(&self) -> std::vec::Vec<$crate::Structure> {
                $crate::Enveloping::held(&self.0)
            }

            fn gather(
                extent: $crate::Extent,
                held: &[$crate::Structure],
            ) -> Result<Self, $crate::Error> {
                Result::Ok(Self($crate::Enveloping::gather(extent, held)?))
            }
        }

        $crate::by_envelope!([] $type);
    };
}

/// A map, and the order of its archive, which rkyv leaves out and which the
/// archive of a key needs.
#[macro_export]
macro_rules! molded {
    ($type:ident $archived:ident $wrapped:ty) => {
        $crate::held!($type $wrapped);

        impl std::cmp::PartialOrd for $archived {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Option::Some(self.cmp(other))
            }
        }

        impl std::cmp::Ord for $archived {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.0.iter().cmp(other.0.iter())
            }
        }
    };
}

/// A new type over anything else.
#[macro_export]
macro_rules! wrapped {
    ($type:ident) => {
        impl $crate::Datomizable for $type {
            fn datomize(&self) -> $crate::Structure {
                $crate::Datomizable::datomize(&self.0)
            }
        }

        impl $crate::Composable for $type {
            fn compose(structure: &$crate::Structure) -> Result<Self, $crate::Error> {
                Result::Ok(Self($crate::Composable::compose(structure)?))
            }
        }
    };
}

/// An enum: the variants that carry nothing, then those that carry a type.
#[macro_export]
macro_rules! variants {
    ($type:ident { $($bare:ident)* } { $($carrying:ident)* }) => {
        impl $crate::Datomizable for $type {
            fn datomize(&self) -> $crate::Structure {
                match self {
                    $(Self::$bare => $crate::datom::Heading::headed(stringify!($bare), Option::None),)*
                    $(Self::$carrying(carried) => $crate::datom::Heading::headed(
                        stringify!($carrying),
                        Option::Some($crate::Datomizable::datomize(carried)),
                    ),)*
                }
            }
        }

        impl $crate::Composable for $type {
            fn compose(structure: &$crate::Structure) -> Result<Self, $crate::Error> {
                match $crate::datom::Parting::part(structure) {
                    $(Option::Some((stringify!($bare), Option::None)) => Result::Ok(Self::$bare),)*
                    $(Option::Some((stringify!($carrying), Option::Some(carried))) => {
                        Result::Ok(Self::$carrying($crate::Composable::compose(carried)?))
                    })*
                    _ => Result::Err($crate::datom::Parting::unknown(structure)),
                }
            }
        }
    };
}

/// A structural enum: each variant has a shape in place of a name.
#[macro_export]
macro_rules! structural {
    ($type:ident { $($shape:ident $variant:ident)* }) => {
        // Two variants of one shape are one name twice, and rustc says so.
        const _: () = { $(struct $shape;)* };

        impl $crate::Datomizable for $type {
            fn datomize(&self) -> $crate::Structure {
                match self {
                    $(Self::$variant(carried) => $crate::structural!(@write $shape carried),)*
                }
            }
        }

        impl $crate::Composable for $type {
            fn compose(structure: &$crate::Structure) -> Result<Self, $crate::Error> {
                let shape = $crate::Shaped::shape(structure);
                $(if shape == $crate::structural!(@shape $shape) {
                    return Result::Ok(Self::$variant($crate::structural!(@read $shape structure)?));
                })*
                let shapes = [$(stringify!($shape)),*].join(" ");
                Result::Err($crate::structure::Refusing::expected(structure, &shapes))
            }
        }
    };

    (@shape BareName) => { $crate::Shape::BareName };
    (@shape BareWord) => { $crate::Shape::BareWord };
    (@shape Named) => { $crate::Shape::Named };
    (@shape Exclaimed) => { $crate::Shape::Exclaimed };
    (@shape Coloned) => { $crate::Shape::Coloned };
    (@shape Applied) => { $crate::Shape::Applied };
    (@shape $envelope:ident) => { $crate::Shape::Enveloped($crate::Envelope::$envelope) };

    (@write BareName $carried:ident) => { $crate::Datomizable::datomize($carried) };
    (@write BareWord $carried:ident) => { $crate::Datomizable::datomize($carried) };
    (@write $shape:ident $carried:ident) => {
        <$crate::Structure as $crate::structure::Parted>::joined(
            $crate::structural!(@shape $shape),
            $crate::Enveloping::held($carried),
        )
    };

    (@read BareName $structure:ident) => { $crate::Composable::compose($structure) };
    (@read BareWord $structure:ident) => { $crate::Composable::compose($structure) };
    (@read $shape:ident $structure:ident) => {
        $crate::Enveloping::gather(
            $structure.extent,
            &$crate::structure::Parted::parts($structure),
        )
    };
}

/// The optional fields at the end of a struct.
pub trait Trailing {
    fn trail(&mut self, optional: Vec<Option<Structure>>);
}

impl Trailing for Vec<Structure> {
    /// The empty ones at the end are left out. An empty one that stands before
    /// a full one is written `None`, or the full one would be read in its place:
    /// that is this edition's own, for no word says what is written there.
    fn trail(&mut self, optional: Vec<Option<Structure>>) {
        let full = optional
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |last| last + 1);
        for one in optional.into_iter().take(full) {
            self.push(one.unwrap_or_else(|| "None".headed(None)));
        }
    }
}

/// The places of a struct, taken one after the other.
pub struct Places<'a> {
    pub extent: Extent,
    pub held: &'a [Structure],
    pub taken: usize,
}

pub trait Placing {
    fn measure(&self, wanted: usize, optional: usize) -> Result<(), Error>;
    fn place<T: Composable>(&mut self) -> Result<T, Error>;
    fn place_optional<T: Composable>(&mut self) -> Result<Option<T>, Error>;
}

impl Placing for Places<'_> {
    fn measure(&self, wanted: usize, optional: usize) -> Result<(), Error> {
        let found = self.held.len();
        if (wanted..=wanted + optional).contains(&found) {
            return Ok(());
        }
        Err(Error {
            extent: self.extent,
            problem: Problem::Arity(Arity {
                wanted: Wanted(wanted as i64),
                found: Found(found as i64),
            }),
        })
    }

    fn place<T: Composable>(&mut self) -> Result<T, Error> {
        self.taken += 1;
        T::compose(&self.held[self.taken - 1])
    }

    fn place_optional<T: Composable>(&mut self) -> Result<Option<T>, Error> {
        self.taken += 1;
        match self.held.get(self.taken - 1) {
            None => Ok(None),
            Some(held) if held.part() == Some(("None", None)) && self.taken < self.held.len() => {
                Ok(None)
            }
            Some(held) => T::compose(held).map(Some),
        }
    }
}

/// A variant as it is written: its name, then what it carries.
pub trait Heading {
    fn headed(&self, carried: Option<Structure>) -> Structure;
}

impl Heading for str {
    fn headed(&self, carried: Option<Structure>) -> Structure {
        let name = Form::Bare(self.to_owned()).built();
        match carried {
            None => name,
            Some(body) => Form::Named(Box::new(name), Separator::Dot, Box::new(body)).built(),
        }
    }
}

/// A variant as it is read.
pub trait Parting {
    fn part(&self) -> Option<(&str, Option<&Structure>)>;
    fn unknown(&self) -> Error;
}

impl Parting for Structure {
    fn part(&self) -> Option<(&str, Option<&Structure>)> {
        match &self.form {
            Form::Bare(name) => Some((name, None)),
            Form::Named(name, Separator::Dot, carried) => match &name.form {
                Form::Bare(name) => Some((name, Some(carried))),
                _ => None,
            },
            _ => None,
        }
    }

    fn unknown(&self) -> Error {
        self.refuse(Problem::Unknown(Unknown(self.textualize())))
    }
}

impl<T: Datomizable + Composable> Enveloping for Vec<T> {
    const ENVELOPE: Envelope = Envelope::Serial;

    fn held(&self) -> Vec<Structure> {
        self.iter().map(Datomizable::datomize).collect()
    }

    fn gather(_: Extent, held: &[Structure]) -> Result<Self, Error> {
        held.iter().map(T::compose).collect()
    }
}
by_envelope!([T: Datomizable + Composable] Vec<T>);

impl<K: Datomizable + Composable + Ord, V: Datomizable + Composable> Enveloping for BTreeMap<K, V> {
    const ENVELOPE: Envelope = Envelope::Molded;

    fn held(&self) -> Vec<Structure> {
        self.iter()
            .map(|(key, value)| {
                let (key, value) = (key.datomize().key(), value.datomize());
                Form::Named(Box::new(key), Separator::Dot, Box::new(value)).built()
            })
            .collect()
    }

    fn gather(_: Extent, held: &[Structure]) -> Result<Self, Error> {
        let mut map = Self::new();
        for entry in held {
            let Form::Named(key, Separator::Dot, value) = &entry.form else {
                return Err(entry.expected("a key, a dot, a value"));
            };
            let composed = K::compose(&key.value())?;
            if map.insert(composed, V::compose(value)?).is_some() {
                return Err(key.refuse(Problem::Twice(Twice(key.textualize()))));
            }
        }
        Ok(map)
    }
}
by_envelope!([K: Datomizable + Composable + Ord, V: Datomizable + Composable] BTreeMap<K, V>);

/// A string that holds a separator, where it is the key of a map, stands in
/// feathers: bare, it would be parted at that separator.
trait Keyed {
    fn key(self) -> Structure;
    fn value(&self) -> Structure;
}

impl Keyed for Structure {
    fn key(self) -> Structure {
        match self.form {
            Form::Bare(run) if run.parts() => Form::Feathered(run).built(),
            _ => self,
        }
    }

    fn value(&self) -> Structure {
        match &self.form {
            Form::Feathered(run) if run.stands_bare() && run.parts() => Structure {
                extent: self.extent,
                form: Form::Bare(run.clone()),
            },
            _ => self.clone(),
        }
    }
}

impl Datomizable for String {
    fn datomize(&self) -> Structure {
        match self.stands_bare() {
            true => Form::Bare(self.clone()).built(),
            false => Form::Feathered(self.clone()).built(),
        }
    }
}

impl Composable for String {
    /// A bare string can hold separators: `12:30`, `clock/0.1.0.md`.
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match &structure.form {
            Form::Feathered(content) if content.stands_bare() => {
                Err(structure.refuse(Problem::Feathers(Feathers(content.clone()))))
            }
            Form::Feathered(content) => Ok(content.clone()),
            Form::Bare(run) => Ok(run.clone()),
            Form::Named(..) if structure.textualize().stands_bare() => Ok(structure.textualize()),
            _ => Err(structure.expected("String")),
        }
    }
}

impl Datomizable for i64 {
    fn datomize(&self) -> Structure {
        Form::Bare(self.to_string()).built()
    }
}

impl Composable for i64 {
    /// Its canonical decimal alone: no leading zero, no plus.
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match &structure.form {
            Form::Bare(run) => match run.parse::<i64>() {
                Ok(integer) if integer.to_string() == *run => Ok(integer),
                _ => Err(structure.expected("Integer")),
            },
            _ => Err(structure.expected("Integer")),
        }
    }
}

impl Datomizable for bool {
    fn datomize(&self) -> Structure {
        if *self { "True" } else { "False" }.headed(None)
    }
}

impl Composable for bool {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match structure.part() {
            Some(("True", None)) => Ok(true),
            Some(("False", None)) => Ok(false),
            _ => Err(structure.expected("Boolean")),
        }
    }
}

impl<T: Datomizable> Datomizable for Option<T> {
    fn datomize(&self) -> Structure {
        match self {
            None => "None".headed(None),
            Some(value) => "Some".headed(Some(value.datomize())),
        }
    }
}

impl<T: Composable> Composable for Option<T> {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match structure.part() {
            Some(("None", None)) => Ok(None),
            Some(("Some", Some(value))) => T::compose(value).map(Some),
            _ => Err(structure.expected("Option")),
        }
    }
}

impl<T: Datomizable, E: Datomizable> Datomizable for Result<T, E> {
    fn datomize(&self) -> Structure {
        match self {
            Ok(value) => "Ok".headed(Some(value.datomize())),
            Err(value) => "Err".headed(Some(value.datomize())),
        }
    }
}

impl<T: Composable, E: Composable> Composable for Result<T, E> {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match structure.part() {
            Some(("Ok", Some(value))) => T::compose(value).map(Ok),
            Some(("Err", Some(value))) => E::compose(value).map(Err),
            _ => Err(structure.expected("Result")),
        }
    }
}

/// A box is of the memory, and has no text of its own.
impl<T: Datomizable> Datomizable for Box<T> {
    fn datomize(&self) -> Structure {
        (**self).datomize()
    }
}

impl<T: Composable> Composable for Box<T> {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        T::compose(structure).map(Box::new)
    }
}
