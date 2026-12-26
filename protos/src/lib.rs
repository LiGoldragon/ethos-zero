//! Protos, second edition: the parser, the universal base.
//!
//! `reading` makes structures of characters and `writing` makes characters of
//! structures. `datom` is the dialect for data: a structure becomes a value of
//! the type its place says, and a value becomes a structure.

// What is generated names this crate as every other does.
extern crate self as protos;

pub mod datom;
#[rustfmt::skip]
pub mod problem;
pub mod reading;
pub mod structure;
pub mod word;
pub mod writing;

pub use datom::{Composable, Datomizable, Enveloping};
pub use problem::Problem;
pub use reading::{Error, Structuring};
pub use structure::{Built, Envelope, Extent, Form, Separator, Shape, Shaped, Structure};
pub use word::{Name, Word};
pub use writing::Textualizable;
