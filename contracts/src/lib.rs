//! The Rust of the contracts in `used.md`: a module there is a module here.

#[rustfmt::skip]
pub mod listener;
#[rustfmt::skip]
pub mod listener_meta;
#[rustfmt::skip]
pub mod maker;
#[rustfmt::skip]
pub mod maker_meta;
#[rustfmt::skip]
pub mod maker_translator;
#[rustfmt::skip]
pub mod nexus;
#[rustfmt::skip]
pub mod ordinary;
#[rustfmt::skip]
pub mod translator;

/// That `GeneratorCall` bears `ProcessCallable` is said in Ethos; what it does
/// is written in Rust. No generator is set here.
impl translator::ProcessCallable for maker_translator::GeneratorCall {
    type End = maker_translator::GeneratorCallEnd;

    fn run(&self) -> Self::End {
        maker_translator::GeneratorCallEnd::Untuned
    }
}
