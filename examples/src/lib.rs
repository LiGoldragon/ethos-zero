//! The Rust of the examples. `ethos/clock.Types` and its like become
//! `clock.rs`; in the environment `redesign`, they become `redesign/clock.rs`.

#[rustfmt::skip]
pub mod alarm;
#[rustfmt::skip]
pub mod bell;
#[rustfmt::skip]
pub mod call;
#[rustfmt::skip]
pub mod clock;
#[rustfmt::skip]
pub mod codon;
#[rustfmt::skip]
pub mod herdr;
#[rustfmt::skip]
pub mod job;
#[rustfmt::skip]
pub mod kinds;
#[rustfmt::skip]
pub mod lock;
#[rustfmt::skip]
pub mod memory;
#[rustfmt::skip]
pub mod number;
/// It holds a `Name`, which is of Protos.
#[cfg(feature = "datom")]
#[rustfmt::skip]
pub mod shape;
#[rustfmt::skip]
pub mod sink;
#[rustfmt::skip]
pub mod tree;
#[rustfmt::skip]
pub mod week;

pub mod redesign {
    #[rustfmt::skip]
    pub mod alarm;
    #[rustfmt::skip]
    pub mod clock;
}

pub mod bearing;
