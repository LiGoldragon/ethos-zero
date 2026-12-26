//! What Protos gives: structures. It says what stands where, never what it means.

use crate::problem::{Expected, Problem};
use crate::reading::Error;

/// Where a structure stands in the text, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub extent: Extent,
    pub form: Form,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// `Milliseconds`, `clock`, `1990`
    Bare(String),
    /// `Label.String`: a structure, a separator, a structure.
    Named(Box<Structure>, Separator, Box<Structure>),
    /// `Option<Year>`: a structure, and what is given to it.
    Applied(Box<Structure>, Vec<Structure>),
    /// `{ … }`, `[ … ]`, `⦃ … ⦄` and the others.
    Enveloped(Envelope, Vec<Structure>),
    /// `«12 Rue de la Paix»`: every glyph is content.
    Feathered(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separator {
    Dot,
    Exclamation,
    Colon,
}

/// The envelopes that hold structures. The twelfth, `« »`, holds text alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Envelope {
    Sculpted,
    Molded,
    Serial,
    Pillared,
    Supple,
    Rimmed,
    Chiseled,
    Fluted,
    Discreet,
    Shielded,
    Directional,
}

/// A structure's kind, which is all that a structural enum matches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A bare run, capitalized.
    BareName,
    /// Any other bare run.
    BareWord,
    /// Named by a dot.
    Named,
    /// Named by an exclamation mark.
    Exclaimed,
    /// Named by a colon.
    Coloned,
    Applied,
    Feathered,
    Enveloped(Envelope),
}

pub trait Glyphed: Sized + Copy + 'static {
    const ALL: &'static [Self];
    fn glyphs(self) -> (char, char);

    fn opened_by(glyph: char) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|one| one.glyphs().0 == glyph)
    }
}

impl Glyphed for Envelope {
    const ALL: &'static [Self] = &[
        Self::Sculpted,
        Self::Molded,
        Self::Serial,
        Self::Pillared,
        Self::Supple,
        Self::Rimmed,
        Self::Chiseled,
        Self::Fluted,
        Self::Discreet,
        Self::Shielded,
        Self::Directional,
    ];

    fn glyphs(self) -> (char, char) {
        match self {
            Self::Sculpted => ('{', '}'),
            Self::Molded => ('⦃', '⦄'),
            Self::Serial => ('[', ']'),
            Self::Pillared => ('⟦', '⟧'),
            Self::Supple => ('(', ')'),
            Self::Rimmed => ('⦅', '⦆'),
            Self::Chiseled => ('⟨', '⟩'),
            Self::Fluted => ('⟪', '⟫'),
            Self::Discreet => ('‹', '›'),
            Self::Shielded => ('⟬', '⟭'),
            Self::Directional => ('<', '>'),
        }
    }
}

impl Glyphed for Separator {
    const ALL: &'static [Self] = &[Self::Dot, Self::Exclamation, Self::Colon];

    /// A separator is one glyph, so it opens and closes with the same one.
    fn glyphs(self) -> (char, char) {
        match self {
            Self::Dot => ('.', '.'),
            Self::Exclamation => ('!', '!'),
            Self::Colon => (':', ':'),
        }
    }
}

pub trait Delimiting {
    /// Opens or closes an envelope, or opens a comment: it ends a bare run.
    fn delimits(self) -> bool;
    fn closes(self) -> bool;
}

impl Delimiting for char {
    fn delimits(self) -> bool {
        matches!(self, '«' | ';') || Envelope::opened_by(self).is_some() || self.closes()
    }

    fn closes(self) -> bool {
        self == '»'
            || Envelope::ALL
                .iter()
                .any(|envelope| self == envelope.glyphs().1)
    }
}

pub trait Shaped {
    fn shape(&self) -> Shape;
}

impl Shaped for Structure {
    fn shape(&self) -> Shape {
        match &self.form {
            Form::Bare(text) if text.starts_with(char::is_uppercase) => Shape::BareName,
            Form::Bare(_) => Shape::BareWord,
            Form::Named(_, Separator::Dot, _) => Shape::Named,
            Form::Named(_, Separator::Exclamation, _) => Shape::Exclaimed,
            Form::Named(_, Separator::Colon, _) => Shape::Coloned,
            Form::Applied(..) => Shape::Applied,
            Form::Feathered(_) => Shape::Feathered,
            Form::Enveloped(envelope, _) => Shape::Enveloped(*envelope),
        }
    }
}

/// A structure that is built, and stands in no text yet.
pub trait Built {
    fn built(self) -> Structure;
}

impl Built for Form {
    fn built(self) -> Structure {
        Structure {
            extent: Extent { start: 0, end: 0 },
            form: self,
        }
    }
}

/// An error at the place a structure stands.
pub trait Refusing {
    fn refuse(&self, problem: Problem) -> Error;
    fn expected(&self, what: &str) -> Error;
}

impl Refusing for Structure {
    fn refuse(&self, problem: Problem) -> Error {
        Error {
            extent: self.extent,
            problem,
        }
    }

    fn expected(&self, what: &str) -> Error {
        self.refuse(Problem::Expected(Expected(what.to_owned())))
    }
}

pub trait Opened {
    /// What it holds, where it is this envelope.
    fn opened(&self, envelope: Envelope) -> Result<&[Structure], Error>;
}

impl Opened for Structure {
    fn opened(&self, envelope: Envelope) -> Result<&[Structure], Error> {
        match &self.form {
            Form::Enveloped(found, held) if *found == envelope => Ok(held),
            _ => Err(self.expected(&format!("{envelope:?}"))),
        }
    }
}

/// What a structure is made of, whatever its shape: what an envelope holds;
/// the name and the body of a named one; the name of an applied one, then
/// what is given to it, in its `< >`.
pub trait Parted {
    fn parts(&self) -> Vec<Structure>;
    fn joined(shape: Shape, parts: Vec<Structure>) -> Structure;
}

impl Parted for Structure {
    fn parts(&self) -> Vec<Structure> {
        match &self.form {
            Form::Bare(_) | Form::Feathered(_) => Vec::new(),
            Form::Enveloped(_, held) => held.clone(),
            Form::Named(name, _, body) => vec![(**name).clone(), (**body).clone()],
            Form::Applied(name, given) => {
                let given = Structure {
                    extent: self.extent,
                    form: Form::Enveloped(Envelope::Directional, given.clone()),
                };
                vec![(**name).clone(), given]
            }
        }
    }

    fn joined(shape: Shape, parts: Vec<Structure>) -> Structure {
        let separator = match shape {
            Shape::Enveloped(envelope) => return Form::Enveloped(envelope, parts).built(),
            Shape::Exclaimed => Separator::Exclamation,
            Shape::Coloned => Separator::Colon,
            _ => Separator::Dot,
        };
        let [name, body] =
            <[Structure; 2]>::try_from(parts).expect("a name and a body: a struct of two fields");
        match body.form {
            Form::Enveloped(Envelope::Directional, given) if shape == Shape::Applied => {
                Form::Applied(Box::new(name), given).built()
            }
            _ => Form::Named(Box::new(name), separator, Box::new(body)).built(),
        }
    }
}
