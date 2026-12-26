//! What is said to each program, and what it answers, in Datom: read as the
//! type the contract gives, and written again the same.

use contracts::translator::{ProcessCallEnd, ProcessCallable};
use contracts::{listener, listener_meta, maker, maker_meta, maker_translator, ordinary};
use protos::{Composable, Datomizable};

trait Lasting {
    fn lasts(text: &str) -> Self;
}

impl<T: Composable + Datomizable> Lasting for T {
    fn lasts(text: &str) -> Self {
        let value = Self::read(text).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        let written = value.datom();
        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(words(&written), words(text));
        value
    }
}

#[test]
fn maker_is_spoken_to() {
    maker::Input::lasts("Make.{ maker /example/maker/design }");
    maker::Output::lasts("Made./example/maker/code");
    maker::Output::lasts("Unmade.DesignNotFound");
    maker::Output::lasts("Unobserved.Rejection.Unadmitted");
    maker::Emission::lasts("Generate./example/maker/design");
    maker::Outcome::lasts("Generation.CodeDirectory./example/maker/code");
    maker::Maker::lasts("{ 100 [ { maker /example/maker/design /example/maker/code } ] }");
    maker_meta::Input::lasts("Configure.100");
    maker_translator::Programs::lasts("{}");
    maker_translator::Programs::lasts("{ { ethos [] } }");
    ProcessCallEnd::lasts("ProcessReturn.{ ExitCode.0 Whole «» «» }");
    let call =
        maker_translator::GeneratorCall::lasts("{ [ /example/maker/design/maker.Signal ] /code }");
    assert_eq!(call.run(), maker_translator::GeneratorCallEnd::Untuned);
}

#[test]
fn the_listener_is_spoken_to() {
    ordinary::Input::lasts("Begin");
    ordinary::Input::lasts("BeginCustom.{}");
    ordinary::Input::lasts("BeginCustom.{ Copied }");
    ordinary::Input::lasts("BeginCustom.{ Copied [ whisper ] }");
    ordinary::Input::lasts("BeginCustom.{ None [ whisper ] }");
    ordinary::Output::lasts("Begun.JobId.k2m4");
    ordinary::Output::lasts(
        "JobRecalled.{ «two words» NotPasted.PasteCallEnd.PasteExit.FocusMoved }",
    );
    ordinary::Output::lasts("Subscribed.[ { k2m4 Recording } ]");
    ordinary::Output::lasts("JobChange.Forgotten.k2m4");
    ordinary::Output::lasts(
        "Retranscribed.Untranscribed.[ { whisper Failure.Network.«no route» } ]",
    );
    listener_meta::Input::lasts("Configure.RemoveBackend.whisper");
    listener_meta::Input::lasts("Configure.Order.[ whisper gemini ]");
    listener_meta::Output::lasts("Refused.UnknownBackend.whisper");
    listener::Configuration::lasts(CONFIGURATION);
}

const CONFIGURATION: &str = "{
  [ { whisper
      OpenAiRealtimeTranscription.{ 24000 100 200 }
      https://example/v1
      large
      whisper-key
      en
      «»
      60 } ]
  [ whisper ]
  Pasted
  Kept
  AsRecorded
  Days.30
  Forever
  [ Nexus Ethos ]
  32
  Default
  50
  /example/audio
  10
  5
  5
  16
  { Default
    listener
    48000
    Mono
    1920
    7680
    96000
    TwentyMilliseconds
    Voice
    ConstrainedVariable
    10
    Voice
    Automatic
    Disabled
    Disabled
    0
    50
    SyncEachPage
    Silence
    100 } }";
