//! The two primordial names: `Name` is capitalized, `Word` is not.

use crate::datom::{Composable, Datomizable};
use crate::problem::Expected;
use crate::reading::Error;
use crate::structure::{Built, Form, Refusing, Shape, Shaped, Structure};
use crate::Problem;
use rkyv::{Archive, Deserialize, Serialize};

/// The name of a type, of a trait, of a variant.
#[derive(Archive, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Name(pub String);

/// The name of a module, or of a method.
#[derive(Archive, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Word(pub String);

impl Datomizable for Name {
    fn datomize(&self) -> Structure {
        Form::Bare(self.0.clone()).built()
    }
}

impl Composable for Name {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match &structure.form {
            Form::Bare(run) if structure.shape() == Shape::BareName => Ok(Self(run.clone())),
            _ => Err(structure.refuse(Problem::Expected(Expected("Name".into())))),
        }
    }
}

impl Datomizable for Word {
    fn datomize(&self) -> Structure {
        Form::Bare(self.0.clone()).built()
    }
}

impl Composable for Word {
    fn compose(structure: &Structure) -> Result<Self, Error> {
        match &structure.form {
            Form::Bare(run) if structure.shape() == Shape::BareWord => Ok(Self(run.clone())),
            _ => Err(structure.refuse(Problem::Expected(Expected("Word".into())))),
        }
    }
}
