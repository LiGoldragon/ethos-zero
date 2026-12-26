//! Ethos, second edition: the dialect for runtime logic, on the structures of
//! Protos. Each layer is a module, and each can be asked for alone.
//!
//! `file` → `join` → `specify` → `rust`. What is generated is generated from
//! `language/`, Ethos in Ethos.

pub mod answer;
pub mod file;
pub mod join;
pub mod parse;
pub mod rust;
pub mod specify;

#[rustfmt::skip]
pub mod command;
#[rustfmt::skip]
pub mod prelude;
pub use protos::problem;
#[rustfmt::skip]
pub mod registry;
#[rustfmt::skip]
pub mod runtime;
#[rustfmt::skip]
pub mod structure;
#[rustfmt::skip]
pub mod syntax;
