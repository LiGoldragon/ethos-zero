//! Each layer, asked for alone: the text, then what every step makes of it.

use ethos::answer::Asking;
use protos::Datomizable;

trait Shown {
    fn shows(&self, answer: &str);
}

impl Shown for str {
    fn shows(&self, answer: &str) {
        assert_eq!(self.ask().datom(), answer);
    }
}

/// The document's blocks are one file, each line where it stood, and its
/// extension is its variant.
#[test]
fn a_file_is_written_out() {
    "WriteOut.{ ../ethos/language/prelude.datom ethos.datom redesign clock }".shows(
        "WrittenOut.[ «Types.⦃






Milliseconds.Integer

Timer.{ Milliseconds Repeats.Boolean }





Snooze.Milliseconds

⦄» ]",
    );
}

#[test]
fn protos_gives_structures() {
    "Parse.{ ../ethos/language/prelude.datom ethos.datom redesign clock }".shows(
        "Parsed.[ Named.{
           Name.Types
           Molded.[
             Named.{
               Name.Milliseconds
               Name.Integer }
             Named.{
               Name.Timer
               Sculpted.[
                 Name.Milliseconds
                 Named.{
                   Name.Repeats
                   Name.Boolean } ] }
             Named.{
               Name.Snooze
               Name.Milliseconds } ] } ]",
    );
}

/// `Snooze` carries the clock's type, in this environment. A name in line
/// stands at the root, and each has its library.
#[test]
fn every_name_is_specified() {
    "Specify.{ ../ethos/language/prelude.datom ethos.datom redesign clock }".shows(
        "Specified.{
  clock
  [ Newtype.{
      { clock Milliseconds }
      { core-names Integer } }
    Newtype.{
      { clock Repeats }
      { core-names Boolean } }
    Newtype.{
      { clock Snooze }
      { clock Milliseconds } }
    Struct.{
      { clock Timer }
      [ { clock Milliseconds }
        { clock Repeats } ]
      [] } ]
  [] }",
    );
    "Specify.{ ../ethos/language/prelude.datom ethos.datom redesign alarm }".shows(
        "Specified.{
  alarm
  [ Enum.{
      { alarm Event }
      [ { Timer
          { clock Timer } }
        { Snooze
          { clock Snooze } }
        { Stopped } ] } ]
  [] }",
    );
}

#[test]
fn a_trait_is_specified() {
    "Specify.{ ../ethos/language/prelude.datom ethos.datom main clock }".shows(
        "Specified.{
  clock
  [ Newtype.{
      { clock Label }
      { core-names String } }
    Newtype.{
      { clock Milliseconds }
      { core-names Integer } }
    Struct.{
      { clock Timer }
      [ { clock Milliseconds }
        { clock Label } ]
      [] }
    Trait.{
      { clock Elapsing }
      []
      []
      []
      [ { remaining
          Shared
          []
          Typed.{ clock Milliseconds } }
        { spend
          Mutable
          [ Typed.{ clock Milliseconds } ]
          Typed.{ core-names Boolean } }
        { follow
          Mutable
          [ Bearing.{ clock Elapsing } ] }
        { started
          Selfless
          [ Typed.{ clock Timer } ]
          Typed.{ core-names Self } } ] } ]
  [ { { clock Timer }
      { clock Elapsing } } ] }",
    );
}
