//! A value stands as text, as bytes, and in memory, and is the same.

use std::fmt::Debug;

use examples::{call, clock, codon, herdr, job, kinds, lock, memory, number, shape, sink, week};
use protos::{Composable, Datomizable};
use rkyv::api::high::{HighDeserializer, HighSerializer, HighValidator};
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor::Error;
use rkyv::ser::allocator::ArenaHandle;
use rkyv::util::AlignedVec;
use rkyv::{Archive, Deserialize, Serialize};

trait Wording {
    /// The text on one line.
    fn words(&self) -> String;
}

impl Wording for str {
    fn words(&self) -> String {
        self.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

trait Lasting: Sized {
    /// Reads the text, takes it through its bytes, and writes it again.
    fn lasts(text: &str) -> Self;
}

impl<T> Lasting for T
where
    T: Datomizable + Composable + Debug + PartialEq,
    T: Archive + for<'a> Serialize<HighSerializer<AlignedVec, ArenaHandle<'a>, Error>>,
    T::Archived: for<'a> CheckBytes<HighValidator<'a, Error>>,
    T::Archived: Deserialize<T, HighDeserializer<Error>>,
{
    fn lasts(text: &str) -> Self {
        let value = Self::read(text).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(value.datom().words(), text.words());
        let bytes = rkyv::to_bytes::<Error>(&value).unwrap();
        assert_eq!(rkyv::from_bytes::<Self, Error>(&bytes).unwrap(), value);
        value
    }
}

#[test]
fn values_last() {
    clock::Timer::lasts("{ 500 «time for tea» }");
    codon::Reading::lasts("{ Impure 3 }");
    codon::Depths::lasts("[ 1 2 3 ]");
    job::Ending::lasts("TimedOut");
    job::Ending::lasts("ExitCode.2");
    job::Notice::lasts("Forgotten.17");
    week::Weekday::lasts("Friday");
    call::Call::lasts("{ git [ status --short ] 2000 ExitCode.0 }");
    kinds::Marks::lasts("[ Dot Comment.«two words» ]");
    kinds::Places::lasts("⦃ Dot.{ 1 2 } Semicolon.{ 3 4 } ⦄");
    lock::Input::lasts("Lock.{ boot 500 }");
    lock::Output::lasts("Refused.Held");
    memory::Memory::lasts("{ ⦃ 1.{ boot 500 } ⦄ 2 }");
    herdr::Emission::lasts("Command.{ Show [ PaneName.left Quiet ] }");
    herdr::Outcome::lasts("Failed.1");
    sink::Sink::lasts("{ news [ one two ] }");
}

/// What is left out at the end is left out in the text. One that is left out
/// before one that is there is written, or the next would be read for it.
#[test]
fn optional_fields_end_a_struct() {
    let number = number::Number::lasts("{ 1 }");
    assert_eq!(number.revision_option, None);
    number::Number::lasts("{ 1 2 }");
    number::Number::lasts("{ 1 2 0 }");
    let number = number::Number::lasts("{ 1 None 0 }");
    assert_eq!(number.revision_option, Some(number::Revision(0)));
    assert!(number::Number::read("{ 1 2 0 4 }").is_err());
    assert!(number::Number::read("{ 1 2 None }").is_err());
}

/// No variant is named in the text: each is told by its structure.
#[test]
fn a_structural_enum_is_told_by_its_structure() {
    use shape::Amount;
    assert!(matches!(Amount::lasts("Everything"), Amount::Name(_)));
    assert!(matches!(Amount::lasts("12"), Amount::Count(_)));
    assert!(matches!(Amount::lasts("Euro.12"), Amount::Priced(_)));
    assert!(matches!(
        Amount::lasts("Euro<10 20>"),
        Amount::Discounted(_)
    ));
    assert!(matches!(
        Amount::lasts("«about a dozen»"),
        Amount::Remark(_)
    ));
    assert!(matches!(Amount::lasts("{ 1 12 }"), Amount::Range(_)));
    assert!(matches!(
        Amount::lasts("⟦12 { 1 12 } ⟦Euro.12⟧⟧"),
        Amount::Several(_)
    ));
    assert!(Amount::read("[ 12 ]").is_err());
}

/// A key that carries something cannot be told from its value: the text says
/// that the key is `Comment`. It is refused, and not mended.
#[test]
fn a_key_that_carries_is_not_read_back() {
    let comment = kinds::Mark::Comment(kinds::Comment("hello".into()));
    let position = kinds::Position {
        line: kinds::Line(1),
        column: kinds::Column(2),
    };
    let places = kinds::Places([(comment, position)].into());
    assert_eq!(places.datom(), "⦃ Comment.hello.{ 1 2 } ⦄");
    assert!(kinds::Places::read(&places.datom()).is_err());
}

#[test]
fn a_trait_is_borne() {
    use clock::Elapsing;
    use sink::{Fillable, Summarizable};
    let mut timer = clock::Timer::started(clock::Timer::read("{ 500 tea }").unwrap());
    assert!(timer.spend(clock::Milliseconds(400)));
    assert_eq!(timer.datom(), "{ 100 tea }");
    let mut sink = sink::Sink::create();
    assert_eq!(sink.push("one".to_owned()), Ok(1));
    sink.take("two".to_owned());
    assert_eq!(sink.push("three".to_owned()), Err(sink::SinkError::Full));
    assert_eq!(sink.summarize(), "sink: 2");
}
