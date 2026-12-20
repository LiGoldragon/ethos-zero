//! Public reader and generator contracts.  These cover the current roots and
//! the constructs that consumers write; detailed parser failures live beside
//! the reader in `src/lib.rs`.

use ethos_zero::{
    Actualizing, ArityProblem, Error, File, Form, Generating, Potential, Printable, Problem,
    Wrapper_Data,
};
use protos::{Compactable, Protosizable, Textualizable};

fn read(source: &str) -> File {
    match Potential::<File>::from(source).actualize() {
        Ok(file) => file,
        Err(_) => panic!("source did not read: {source}"),
    }
}

#[test]
fn full_library_round_trips_and_generates_named_types_and_traits() {
    let source = "Library [ :std:[ Clonable Sendable Serializable ] ] [ SinkError.[ Closed Full ] Sink.{ String } ] [ Fillable.[ push!{ [ Serializable ] [ Result<Integer SinkError> ] } drain![ ⟦ String ⟧ ] create:[ Self ] ] Streamable.{ [ Fillable ] [ Item<Serializable> ] [ CAPACITY.Integer ] [ next![ Option<Item> ] ] } Processable<[Clonable Sendable] Serializable>.[ process.[ String ] ] ] [ Sink.[ Fillable ] ]";
    let file = read(source);
    let repeated = read(&file.protosize().textualize());
    assert_eq!(file, repeated);

    let rust = match file.generate() {
        Ok(rust) => rust.rust,
        Err(_) => panic!("checked Library generates"),
    };
    assert!(rust.contains("pub struct Sink"));
    assert!(rust.contains("pub string: alloc::string::String"));
    assert!(rust.contains("core::result::Result<i64, SinkError>"));
    assert!(rust.contains("pub trait Streamable"));
    assert!(rust.contains("pub trait Processable"));
}

#[test]
fn signal_generates_input_output_and_optional_datom_derives() {
    let file = read(include_str!("../fixtures/orchestrate.ethos"));
    let rust = match file.generate() {
        Ok(rust) => rust.rust,
        Err(_) => panic!("checked Signal generates"),
    };
    assert!(rust.contains("pub enum Input"));
    assert!(rust.contains("pub enum Output"));
    assert!(rust.contains("feature = \"datom\""));
    assert!(rust.contains("datom_codec::Datomizable, datom_codec::Compositional"));
    assert!(rust.contains("pub struct LockId(pub i64)"));
}

#[test]
fn the_empty_sections_at_a_files_end_are_not_written() {
    for (written, whole) in [
        (
            "Matrix [ signal:[ Git Repository Reference Revision ] ] [ Git Pins.⟦ Pin ⟧ Pin.{ Repository Reference Revision } ]",
            "Matrix [ signal:[ Git Repository Reference Revision ] ] [ Git Pins.⟦ Pin ⟧ Pin.{ Repository Reference Revision } ] [] [] []",
        ),
        (
            "Emission [ signal:[ Git Repository Reference Revision ] ] [ Resolve.{ Git Repository Reference } ] [ Resolution.[ Resolved.Revision Unresolved.Integer ] ]",
            "Emission [ signal:[ Git Repository Reference Revision ] ] [ Resolve.{ Git Repository Reference } ] [ Resolution.[ Resolved.Revision Unresolved.Integer ] ] []",
        ),
        (
            "Library [] [ RowCount.Integer ]",
            "Library [] [ RowCount.Integer ] [] []",
        ),
    ] {
        let file = read(written);
        assert_eq!(file, read(whole));
        assert_eq!(read(whole).print(), file.print());
        assert!(!file.print().trim_end().ends_with("[]"), "{}", file.print());
    }
    // An empty section before a written one holds its place.
    assert_eq!(
        read("Library [] [ RowCount.Integer ]").print(),
        "Library\n[]\n[ RowCount.Integer ]\n"
    );
    // A file with every section empty is its head alone, read and printed.
    for root in ["Library", "Signal", "Matrix", "Emission", "Process"] {
        let file = read(root);
        assert_eq!(file, read(&format!("{root} [] []")));
        assert_eq!(file.print(), format!("{root}\n"));
        assert_eq!(read(&file.print()), file);
    }
}

#[test]
fn memory_has_five_sections_imports_records_changes_answers_and_types() {
    let file = read("Matrix [ :crate:[ Handle ] ] [ Record.{ Handle String } ] [] [] []");
    assert_eq!(file, read(&file.protosize().textualize()));
    assert!(
        Potential::<File>::from("Matrix [] [] [] [] [] []")
            .actualize()
            .is_err()
    );
    assert_eq!(
        read("Matrix [] [ Record.{ String } ]"),
        read("Matrix [] [ Record.{ String } ] [] [] []")
    );
}

#[test]
fn a_file_headed_sema_is_refused() {
    assert!(
        Potential::<File>::from("Sema [] [ Record.{ String } ]")
            .actualize()
            .is_err()
    );
}

#[test]
fn emission_generates_its_enums_and_binds_each_emission_to_its_outcome() {
    let source = include_str!("../fixtures/command-emission.ethos");
    let file = read(source);
    assert!(matches!(file, File::Emission(_)));
    assert_eq!(file, read(&file.protosize().textualize()));
    let rust = source.compact();
    for expected in [
        "pubstructCommand{pubverb:Verb,pubargument_vector:alloc::vec::Vec<Argument>,}",
        "pubenumEmission{Command(Command),}",
        "pubenumOutcome_Data{Done,Refused(i64),}",
        "pubenumOutcome{Outcome(Outcome_Data),}",
        "pubtraitEmitted{typeOutcome;}",
        "implEmittedforCommand{typeOutcome=Outcome_Data;}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    assert!(!rust.contains("Emittable"), "{rust}");
    // The imported Signal names are written where they are used, and the
    // fixture uses neither.
    assert!(!rust.contains("signal_herdr"), "{rust}");
}

#[test]
fn an_emission_can_import_the_shared_trait_without_reserving_or_copying_it() {
    let rust = "Emission [ :translator_contract:Emittable ] [ Go ] [ Done ] []".compact();
    assert!(rust.contains("implEmittedforGo{typeOutcome=();}"), "{rust}");
    assert!(!rust.contains("traitEmittable"), "{rust}");
}

#[test]
fn an_outcome_past_the_last_emission_pairs_with_none_and_a_bare_outcome_carries_nothing() {
    let rust = "Emission [] [ Go.⟦ String ⟧ Stop Ask.Question ] [ Gone Stopped.Integer Answer Extra.String ] [ Question.String Answer.Integer ]".compact();
    for expected in [
        "pubstructGo(puballoc::vec::Vec<alloc::string::String>);",
        "pubstructAsk(pubQuestion);",
        "pubenumOutcome{Gone,Stopped(i64),Answer(Answer),Extra(alloc::string::String),}",
        "implEmittedforGo{typeOutcome=();}",
        "implEmittedforStop{typeOutcome=i64;}",
        "implEmittedforAsk{typeOutcome=Answer;}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    assert!(!rust.contains("pubstructGone"), "{rust}");
    // `Extra` pairs with none.
    assert_eq!(rust.matches("implEmittedfor").count(), 3, "{rust}");
}

#[test]
fn each_emission_is_a_type_of_its_own_name_and_each_outcome_a_variant() {
    let source =
        "Emission [] [ Go Stop.{ String } Ask ] [ Gone.[ Fast Slow ] Stopped Told ] [ Ask.String ]";
    let file = read(source);
    assert_eq!(file, read(&file.protosize().textualize()));
    let rust = source.compact();
    for expected in [
        "pubstructGo{}",
        "pubstructStop{pubstring:alloc::string::String,}",
        "pubenumGone_Data{Fast,Slow,}",
        "pubenumEmission{Go,Stop(Stop),Ask(Ask),}",
        "pubenumOutcome{Gone(Gone_Data),Stopped,Told,}",
        "implEmittedforGo{typeOutcome=Gone_Data;}",
        "implEmittedforStop{typeOutcome=();}",
        "implEmittedforAsk{typeOutcome=();}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    // An emission named bare for a declared type is that type, so `Ask`
    // has no unit; an outcome is no type, so `Stopped` and `Told` have none.
    for unexpected in ["pubstructAsk{}", "pubstructStopped", "pubstructTold"] {
        assert!(!rust.contains(unexpected), "{unexpected} in {rust}");
    }
    // An emission named bare for a type brought in is refused: that type is
    // another contract's, and a head of its own carries it.
    let (path, problem) = "Emission [ :herdr:Pane ] [ Pane ] [ Shown ] []".refusal();
    assert_eq!(problem, Problem::Import("Pane".to_owned()));
    assert_eq!(path, vec![1, 1, 0]);
    let (_, problem) =
        "Emission [ :flow:signal:[ Output ] ] [ Output ] [ Printed.Integer ]".refusal();
    assert_eq!(problem, Problem::Import("Output".to_owned()));
    // So is one named for a built-in, which is no type of its file either
    // (ethos-emission 0.5.0): a head of its own carries it.
    for builtin in ["Integer", "String"] {
        let (path, problem) = format!("Emission [] [ {builtin} ] [ Counted ]").refusal();
        assert_eq!(problem, Problem::Import(builtin.to_owned()));
        assert_eq!(path, vec![1, 1, 0]);
    }
    let rust = "Emission [] [ Count.Integer ] [ Counted ]".compact();
    for expected in [
        "pubstructCount(pubi64);",
        "pubenumEmission{Count(Count),}",
        "implEmittedforCount{typeOutcome=();}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    assert!(!rust.contains("Emittedfori64"), "{rust}");
    // A type of another contract is carried bare by an emission of its own,
    // and its outcome is the variant's payload.
    let rust =
        "Emission [ :flow:signal:[ Output ] ] [ Print.Output ] [ Printed.Integer ]".compact();
    for expected in [
        "pubstructPrint(pubflow::signal::Output);",
        "pubenumOutcome{Printed(i64),}",
        "implEmittedforPrint{typeOutcome=i64;}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    assert!(!rust.contains("pubstructPrinted"), "{rust}");
}

#[test]
fn an_outcome_may_bear_its_emissions_name_and_two_emissions_of_one_name_collide() {
    // An outcome is a variant of `Outcome` and no type, so it may bear the
    // name of its emission, as Flow's do.
    let rust = "Emission [] [ Herdr.HerdrCommand Git.GitCommand ] [ Herdr.ProcessReply Git.ProcessReply ] [ HerdrCommand.[ ListSessions Snapshot ] GitCommand.[ ShowsWorkTree Add ] ProcessReply.[ Succeeded Failed ] ]".compact();
    for expected in [
        "pubstructHerdr(pubHerdrCommand);",
        "pubstructGit(pubGitCommand);",
        "pubenumEmission{Herdr(Herdr),Git(Git),}",
        "pubenumOutcome{Herdr(ProcessReply),Git(ProcessReply),}",
        "implEmittedforHerdr{typeOutcome=ProcessReply;}",
        "implEmittedforGit{typeOutcome=ProcessReply;}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    let rust = "Emission [] [ Go Halt ] [ Go Halted ] []".compact();
    assert!(rust.contains("pubenumOutcome{Go,Halted,}"), "{rust}");
    // An outcome may be named for the enum of the outcomes.
    let rust = "Emission [] [ Go ] [ Outcome.[ Done Refused ] ]".compact();
    assert!(
        rust.contains("implEmittedforGo{typeOutcome=Outcome_Data;}"),
        "{rust}"
    );
    // An emission is a type of its own name: two of one name collide, and
    // so do an emission and a type.
    let (_, problem) = "Emission [] [ Go Go ] [ Gone Went ] []".refusal();
    assert_eq!(problem, Problem::Collision("Go".to_owned()));
    let (_, problem) = "Emission [] [ Go.{ String } ] [ Gone ] [ Go.Integer ]".refusal();
    assert_eq!(problem, Problem::Collision("Go".to_owned()));
    // Two outcomes of one name are two variants of one name.
    let (_, problem) = "Emission [] [ Go Stop ] [ Done Done ] []".refusal();
    assert_eq!(problem, Problem::Collision("Done".to_owned()));
}

#[test]
fn a_bare_emission_whose_unit_a_type_may_not_take_is_refused() {
    for name in ["Emission", "Outcome", "Emitted"] {
        assert_eq!(
            format!("Emission [] [ {name} ] [ Done ] []").refusal().1,
            Problem::Collision(name.to_owned())
        );
    }
    assert_eq!(
        "Emission [] [ Go Sized ] [ Gone Done ] []".refusal(),
        (vec![1, 1, 1], Problem::Intrinsic("Sized".to_owned()))
    );
}

#[test]
fn self_in_an_emission_is_its_own_type() {
    let rust = "Emission [] [ Go.⟦ Self ⟧ ] [ Gone ] []".compact();
    assert!(
        rust.contains("pubstructGo(puballoc::vec::Vec<Self>);"),
        "{rust}"
    );
    assert!(rust.contains("implEmittedforGo{typeOutcome=();}"), "{rust}");
}

#[test]
fn a_process_root_reads_its_processes_round_trips_and_generates_its_outcome_types() {
    let source = "Process [ signal:[ Report Reported ] memory:[ Watch RowCount ] emission:[ Follow ] ] [ Report.{ [] [ Reported Watch ] Reporting } Watch.{ [ RowCount ] [ Follow ] Watching } ] [ Reporting.[ Observed Unremembered ] Watching.[ Forgotten Unfollowed ] ]";
    let file = read(source);
    let File::Process(process) = &file else {
        panic!("a file headed Process is a Process");
    };
    assert_eq!(process.processes.len(), 2);
    assert_eq!(process.processes[0].gifts.len(), 2);
    assert!(process.processes[1].outcome.is_some());
    assert_eq!(file, read(&file.protosize().textualize()));
    let rust = source.compact();
    for expected in [
        "pubenumReporting{Observed,Unremembered,}",
        "pubenumWatching{Forgotten,Unfollowed,}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
}

#[test]
fn a_process_that_ends_one_way_declares_no_outcome() {
    let file = read(
        "Process [ :signal:Subscribe :signal:Subscribed ] [ Subscribe.{ [] [ Subscribed ] } ] []",
    );
    let File::Process(process) = &file else {
        panic!("a file headed Process is a Process");
    };
    assert_eq!(process.processes[0].outcome, None);
    assert_eq!(file, read(&file.protosize().textualize()));
}

#[test]
fn a_process_born_of_a_name_neither_imported_nor_declared_is_refused() {
    assert_eq!(
        "Process [ :signal:Reported ] [ Report.{ [] [ Reported ] } ] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Undeclared("Report".to_owned()))
    );
    assert_eq!(
        "Process [ :signal:Report ] [ Report.{ [] [ Reported ] } ] []".refusal(),
        (
            vec![1, 1, 0, 1, 1, 0],
            Problem::Undeclared("Reported".to_owned())
        )
    );
}

#[test]
fn two_processes_of_one_name_and_a_type_named_as_a_generated_enum_are_refused() {
    assert_eq!(
        "Process [ :signal:Report ] [ Report.{ [] [] } Report.{ [] [] } ] []".refusal(),
        (vec![1, 1, 1, 0], Problem::Collision("Report".to_owned()))
    );
    assert_eq!(
        "Process [ :signal:Report ] [ Report.{ [] [] } ] [ Gift.[ One Two ] ]".refusal(),
        (vec![1, 2, 0, 0], Problem::Collision("Gift".to_owned()))
    );
}

#[test]
fn a_process_of_one_bracket_or_of_two_outcomes_is_refused() {
    match Potential::<File>::from("Process [ :signal:Report ] [ Report.{ [] } ] []").actualize() {
        Err(Error::Conceptual(data)) => assert!(
            matches!(data.problem, Problem::Arity(_)),
            "{:?}",
            data.problem
        ),
        other => panic!("one bracket is refused: {other:?}"),
    }
    match Potential::<File>::from(
        "Process [ :signal:Report ] [ Report.{ [] [] One Two } ] [ One.[ A B ] Two.[ C D ] ]",
    )
    .actualize()
    {
        Err(Error::Conceptual(data)) => assert!(
            matches!(data.problem, Problem::Arity(_)),
            "{:?}",
            data.problem
        ),
        other => panic!("two outcomes are refused: {other:?}"),
    }
}

#[test]
fn an_emission_left_without_an_outcome_is_refused_at_its_path() {
    assert_eq!(
        "Emission [] [ Go.⟦ String ⟧ Stop ] [ Gone ] []".refusal(),
        (vec![1, 1, 1], Problem::Unpaired("Stop".to_owned()))
    );
    assert_eq!(
        "Emission [] [ Go ] [] []".refusal(),
        (vec![1, 1, 0], Problem::Unpaired("Go".to_owned()))
    );
}

#[test]
fn two_emissions_may_carry_one_type() {
    let rust =
        "Emission [] [ Show.Pane Close.Pane ] [ Shown Closed.Pane ] [ Pane.String ]".compact();
    for expected in [
        "pubstructShow(pubPane);",
        "pubstructClose(pubPane);",
        "implEmittedforShow{typeOutcome=();}",
        "implEmittedforClose{typeOutcome=Pane;}",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    let rust = "Emission [] [ Show.Pane Pane ] [ Shown Closed ] [ Pane.String ]".compact();
    assert!(
        rust.contains("implEmittedforPane{typeOutcome=();}"),
        "{rust}"
    );
}

#[test]
fn an_emission_declaring_an_implied_enum_or_trait_name_is_refused() {
    for name in ["Emission", "Outcome", "Emitted"] {
        assert_eq!(
            format!("Emission [] [ Go ] [ Gone ] [ {name}.String ]").refusal(),
            (vec![1, 3, 0, 0], Problem::Collision(name.to_owned()))
        );
    }
}

#[test]
fn a_signal_generates_answering_with_one_capability_per_input_and_the_input_answerable_by_it() {
    let rust = "Signal [] [ Launch.LaunchRequest Report.{ String } Ping ] [ Launched.FlowId Reported Pong Refused.String ] [ LaunchRequest.{ String } FlowId.Integer ]".compact();
    // prettyplease ends a parameter list it wraps with a comma.
    let rust = rust.replace(",)", ")");
    for expected in [
        "pubtraitAnswering{fnlaunch(&self,launch_request:&LaunchRequest)->core::result::Result<FlowId,Output>;",
        "fnreport(&self,report:&Report_Data)->core::result::Result<(),Output>;",
        "fnping(&self)->core::result::Result<(),Output>;}",
        "pubtraitAnswerable{typeAnswer;fnanswer<Nexus:Answering>(&self,nexus:&Nexus)->Self::Answer;}",
        "implAnswerableforInput{typeAnswer=Output;fnanswer<Nexus:Answering>(&self,nexus:&Nexus)->Output{matchself{",
        "Input::Launch(carried)=>",
        "nexus.launch(carried).map_or_else(|refusal|refusal,Output::Launched)",
        "Input::Report(carried)=>",
        "nexus.report(carried).map_or_else(|refusal|refusal,|()|Output::Reported)",
        "Input::Ping=>",
        "nexus.ping().map_or_else(|refusal|refusal,|()|Output::Pong)",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    // `Refused` is past the last input: it answers none.
    assert!(!rust.contains("Output::Refused"), "{rust}");
}

#[test]
fn an_input_s_capability_borrows_self_as_the_input_and_a_keyword_raw() {
    let rust =
        "Signal [] [ Again.⟦ Self ⟧ Match.Type ] [ Done.Option<Self> Matched ] [ Type.String ]"
            .compact();
    // prettyplease ends a parameter list it wraps with a comma.
    let rust = rust.replace(",)", ")");
    for expected in [
        "fnagain(&self,input_vector:&alloc::vec::Vec<Input>)->core::result::Result<core::option::Option<alloc::boxed::Box<Output>>,Output>;",
        "fnr#match(&self,r#type:&Type)->core::result::Result<(),Output>;",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
}

#[test]
fn a_signal_without_inputs_generates_no_answering() {
    let rust = "Signal [] [] [ Told ] []".compact();
    assert!(!rust.contains("Answering"), "{rust}");
    assert!(!rust.contains("Answerable"), "{rust}");
}

#[test]
fn an_input_named_answer_has_the_capability_answer() {
    let rust = "Signal [] [ Answer ] [ Answered ] []".compact();
    for expected in [
        "pubtraitAnswering{fnanswer(&self)->core::result::Result<(),Output>;}",
        "Input::Answer=>",
        "nexus.answer().map_or_else(|refusal|refusal,|()|Output::Answered)",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
}

#[test]
fn an_input_left_without_an_output_is_refused_at_its_path() {
    assert_eq!(
        "Signal [] [ Ask.⟦ String ⟧ Tell ] [ Told ] []".refusal(),
        (vec![1, 1, 1], Problem::Unpaired("Tell".to_owned()))
    );
}

#[test]
fn an_input_whose_capability_name_is_taken_is_refused() {
    assert_eq!(
        "Signal [] [ UrlFetch URLFetch ] [ Fetched Fetched2 ] []".refusal(),
        (vec![1, 1, 1], Problem::Collision("url_fetch".to_owned()))
    );
    for name in ["Answering", "Answerable", "Answer"] {
        assert_eq!(
            format!("Signal [] [ Ask ] [ Told ] [ {name}.String ]").refusal(),
            (vec![1, 3, 0, 0], Problem::Collision(name.to_owned()))
        );
    }
}

#[test]
fn no_file_digest_is_left_so_its_name_is_free() {
    for source in [
        "Library [] [ DIGEST.String ]",
        "Signal [] [] [] [ DIGEST.String ]",
        "Matrix [] [ DIGEST.String ]",
    ] {
        assert!(generates(source).contains("pub struct DIGEST("), "{source}");
    }
}

#[test]
fn a_named_position_declares_its_type_in_place() {
    let file = read(
        "Matrix [] [ Flow.{ Integer Brief.String State.[ Running Ended ] Capsule.{ Home.String Login.⟦ String ⟧ } } ] [] [] []",
    );
    assert_eq!(file, read(&file.protosize().textualize()));
    let rust = match file.generate() {
        Ok(rust) => rust.rust,
        Err(_) => panic!("a struct with named positions generates"),
    };
    assert!(
        rust.contains("pub struct Brief(pub alloc::string::String);"),
        "{rust}"
    );
    assert!(rust.contains("pub enum State {"), "{rust}");
    assert!(rust.contains("pub struct Capsule {"), "{rust}");
    assert!(
        rust.contains("pub struct Login(pub alloc::vec::Vec<alloc::string::String>);"),
        "{rust}"
    );
    assert!(rust.contains("pub home: Home"), "{rust}");
    assert!(rust.contains("pub login: Login"), "{rust}");
    assert!(rust.contains("pub brief: Brief"), "{rust}");
    assert!(rust.contains("pub state: State"), "{rust}");
    assert!(rust.contains("pub capsule: Capsule"), "{rust}");
}

#[test]
fn a_named_position_shares_the_file_namespace() {
    assert!(
        read("Matrix [] [ A.{ Brief.String } B.{ Brief.Integer } ] [] [] []")
            .generate()
            .is_err()
    );
    assert!(
        read("Library [] [ Brief.String A.{ Brief.Integer } ] [] []")
            .generate()
            .is_err()
    );
}

#[test]
fn a_variant_payload_declares_named_positions_in_place() {
    let rust =
        match read("Signal [] [ Launch.{ Integer Brief.String } ] [ Launched ] []").generate() {
            Ok(rust) => rust.rust,
            Err(_) => panic!("a payload with a named position generates"),
        };
    assert!(
        rust.contains("pub struct Brief(pub alloc::string::String);"),
        "{rust}"
    );
    assert!(rust.contains("pub brief: Brief"), "{rust}");
}

#[test]
fn retired_roots_are_not_accepted() {
    assert!(
        Potential::<File>::from("Types [] [] []")
            .actualize()
            .is_err()
    );
    assert!(Potential::<File>::from("Traits [] []").actualize().is_err());
}

#[test]
fn operation_free_signal_generates_only_its_declared_shared_data() {
    let generated = match read("Signal [] [] [] [ Shared.{ Name } Name.String ]").generate() {
        Ok(generated) => generated.rust,
        Err(_) => panic!("operation-free Signal generates"),
    };
    assert!(generated.contains("pub struct Shared"));
    assert!(!generated.contains("pub enum Input"));
    assert!(!generated.contains("pub enum Output"));
}

#[test]
fn a_signal_declaring_the_input_type_is_refused() {
    // The generator emits `pub enum Input` (the vision's implied namespace
    // `signal:[ Input Output ]`), so `Input` is the name a Signal may not
    // also declare.
    assert_eq!(
        "Signal [] [ Ask.Input ] [ Told.Input ] [ Input.{ String } ]".refusal(),
        (vec![1, 3, 0, 0], Problem::Collision("Input".to_owned()))
    );
    // `Query` and `Response` are ordinary names: nothing is generated under them.
    let generated = match read(
        "Signal [] [ Ask.Query ] [ Told.Response ] [ Query.{ String } Response.{ String } ]",
    )
    .generate()
    {
        Ok(generated) => generated.rust,
        Err(_) => panic!("a Signal declaring Query and Response generates"),
    };
    assert!(generated.contains("pub struct Query"));
    assert!(generated.contains("pub struct Response"));
    assert_eq!(generated.matches("pub enum Input").count(), 1);
    assert_eq!(generated.matches("pub enum Output").count(), 1);
}

#[test]
fn a_signal_declaring_the_output_type_is_refused() {
    assert_eq!(
        "Signal [] [ Ask.Output ] [ Told.Output ] [ Output.{ String } ]".refusal(),
        (vec![1, 3, 0, 0], Problem::Collision("Output".to_owned()))
    );
}

#[test]
fn memory_generates_a_record_type_named_record() {
    // Matrix's second section is its record types and reserves no name;
    // Matrix generates no implied type of its own.
    let generated = match read("Matrix [] [ Record.{ String Integer } ] [] [] []").generate() {
        Ok(generated) => generated.rust,
        Err(_) => panic!("a Matrix record named Record generates"),
    };
    assert!(generated.contains("pub struct Record"));
    assert!(generated.contains("pub string: alloc::string::String"));
    assert!(generated.contains("pub integer: i64"));
}

#[test]
fn memory_generates_every_declared_record_and_refuses_a_collision() {
    let generated = match read("Matrix [] [ Entry.{ String } Record.{ Entry ⟦ Entry ⟧ } ] [] [] []")
        .generate()
    {
        Ok(generated) => generated.rust,
        Err(_) => panic!("a two-record Matrix generates"),
    };
    assert!(generated.contains("pub struct Entry"));
    assert!(generated.contains("pub entry_vector: alloc::vec::Vec<Entry>"));
    assert!(
        read("Matrix [] [ Entry.{ String } Entry.{ Integer } ] [] [] []")
            .generate()
            .is_err()
    );
}

#[test]
fn self_in_a_data_position_is_named_for_the_enclosing_type() {
    // `Self` is an intrinsic (Vision/ethos.md) and `self` is not a name a
    // field may bear, so the field is named for the type `Self` stands for.
    let generated = match read("Library [] [ Node.{ String Option<Self> } ] [] []").generate() {
        Ok(generated) => generated.rust,
        Err(_) => panic!("Self in a data position generates"),
    };
    assert!(generated.contains("pub node_option: core::option::Option<alloc::boxed::Box<Self>>"));
}

#[test]
fn a_sourced_generic_in_a_data_position_reads_and_reprints() {
    // ethos-zero's own printer emits `:external:Vector<String>`; its reader
    // must take that shape back.
    let file =
        read("Library [ :external:[ Vector ] ] [ Record.{ :external:Vector<String> } ] [] []");
    assert_eq!(file, read(&file.protosize().textualize()));
    let generated = match file.generate() {
        Ok(generated) => generated.rust,
        Err(_) => panic!("a sourced generic position generates"),
    };
    assert!(generated.contains("pub string_vector: ::external::Vector<alloc::string::String>"));
}

#[test]
fn a_source_opening_with_a_word_in_type_and_struct_positions_is_a_sibling() {
    for source in [
        "Library [] [ Topic.custom:Name ] [] []",
        "Library [] [ Holder.{ Topic.custom:Name String } ] [] []",
        "Matrix [] [ Holder.{ Topic.custom:Name String } ] [] [] []",
    ] {
        let generated = match read(source).generate() {
            Ok(generated) => generated.rust,
            Err(_) => panic!("{source}: a sibling read alone is left unresolved and generates"),
        };
        assert!(generated.contains("super::custom::Name"), "{generated}");
    }
}

#[test]
fn a_dotted_source_is_refused() {
    match Potential::<File>::from("Library [] [ MyType.std.custom:Mutex ] [] []").actualize() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.problem, Problem::Expected(Form::Reference));
        }
        Err(Error::Structural(_)) => panic!("the dotted source form is a conceptual refusal"),
        Ok(_) => panic!("the dotted source form remains refused"),
    }
}

/// Generate a source that must read, check and generate, and reprint to the same file.
fn generates(source: &str) -> String {
    let file = read(source);
    assert_eq!(
        file,
        read(&file.protosize().textualize()),
        "{source} reprints"
    );
    match file.generate() {
        Ok(generated) => {
            syn::parse_file(&generated.rust).expect("generated Rust parses");
            generated.rust
        }
        Err(_) => panic!("{source} generates"),
    }
}

#[test]
fn rooted_imports_in_the_imports_section_take_every_namespace_segment() {
    let source = "Library [ :flow_ethos:message:Type :flow_ethos:signal:[ Input Output ] :protos:[ Textualizable ] ] [ Record.{ Type Input ⟦ Output ⟧ } ] [] [ Record.[ Textualizable ] ]";
    let generated = generates(source);
    assert!(
        generated.contains(": flow_ethos::message::Type"),
        "{generated}"
    );
    assert!(
        generated.contains(": flow_ethos::signal::Input"),
        "{generated}"
    );
    assert!(
        generated.contains("alloc::vec::Vec<flow_ethos::signal::Output>"),
        "{generated}"
    );

    let print = read(source).protosize().textualize();
    assert!(print.contains(":flow_ethos:message:Type"), "{print}");
    // protos lays the bare source and its bracket out as two siblings.
    assert!(print.contains(":flow_ethos:signal:"), "{print}");
    assert!(print.contains("[ Input Output ]"), "{print}");

    let memory = generates("Matrix [ :crate:message:[ FlowId ] ] [ Flow.{ FlowId } ] [] [] []");
    assert!(
        memory.contains("pub flow_id: crate::message::FlowId"),
        "{memory}"
    );
}

#[test]
fn a_source_of_more_than_one_word_is_an_unknown_namespace() {
    for (source, written, path) in [
        (
            "Library [ signal_capsule:signal:[ Input Output ] ] [ Record.{ Input ⟦ Output ⟧ } ] [] []",
            "signal_capsule:signal",
            vec![1, 0, 0, 0],
        ),
        (
            "Library [ :flow_ethos:message:Type a:b:c:[ Deep Deeper.Deepest ] ] [ Record.{ Type Deep Deeper } ] [] []",
            "a:b:c",
            vec![1, 0, 1, 0],
        ),
        (
            "Library [] [ Holder.{ std:sync:Mutex String } ] [] []",
            "std:sync",
            vec![1, 1, 0, 1, 0, 0],
        ),
        (
            "Library [] [ Topic:custom:sub:Name ] [] []",
            "custom:sub",
            vec![1, 1, 0, 1, 0],
        ),
    ] {
        // It reads, and reprints as it was written.
        let file = read(source);
        assert_eq!(file, read(&file.protosize().textualize()), "{source}");
        match file.generate() {
            Err(Error::Conceptual(data)) => {
                assert_eq!(
                    data.problem,
                    Problem::UnknownNamespace(written.to_owned()),
                    "{source}"
                );
                assert_eq!(data.integer_vector, path, "{source}");
            }
            other => panic!("{source} must be refused: {other:?}"),
        }
    }
    // Rooted, the same segments are a crate path.
    let generated = generates(
        "Library [ :signal_capsule:signal:[ Input Output ] ] [ Record.{ Input ⟦ Output ⟧ } ] [] []",
    );
    assert!(
        generated.contains(": signal_capsule::signal::Input"),
        "{generated}"
    );
    assert!(
        generated.contains("alloc::vec::Vec<signal_capsule::signal::Output>"),
        "{generated}"
    );
}

#[test]
fn an_import_of_one_word_is_the_module_beside() {
    let sibling = generates(
        "Library [ protos:[ Textualizable ] external:Handle ] [ Record.{ Handle } ] [] [ Record.[ Textualizable ] ]",
    );
    assert!(
        sibling.contains("pub handle: super::external::Handle"),
        "{sibling}"
    );
    let rooted = generates(
        "Library [ :protos:[ Textualizable ] :external:Handle ] [ Record.{ Handle } ] [] [ Record.[ Textualizable ] ]",
    );
    assert!(rooted.contains("pub handle: external::Handle"), "{rooted}");
}

#[test]
fn an_import_refuses_a_capitalized_segment_and_places_its_names_below_its_segment() {
    for (source, name, path) in [
        (
            "Library [ signal_capsule:Signal:[ Input Output ] ] [] [] []",
            "Signal",
            vec![1, 0, 0, 1, 0],
        ),
        ("Library [ a:B:c:Type ] [] [] []", "B", vec![1, 0, 0, 1, 0]),
        (
            "Library [] [ Holder.{ std:Sync:Mutex String } ] [] []",
            "Sync",
            vec![1, 1, 0, 1, 0, 1, 0],
        ),
    ] {
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => {
                assert_eq!(data.problem, Problem::Name(name.to_owned()), "{source}");
                assert_eq!(data.integer_vector, path, "{source}");
            }
            Err(Error::Structural(_)) => panic!("{source} is a conceptual refusal"),
            Ok(_) => panic!("{source} must be refused"),
        }
    }

    // `a:[ X Y ]` holds its names below its segment.
    match read("Library [ c:[ Y ] a:[ X Y ] ] [] [] []").generate() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.problem, Problem::Collision("Y".to_owned()));
            assert_eq!(data.integer_vector, vec![1, 0, 1, 1, 1]);
        }
        other => panic!("a name imported twice is refused: {other:?}"),
    }
}

#[test]
fn a_sibling_inline_in_an_alias_puts_the_colon_where_the_period_was() {
    let generated = generates(
        "Library [] [ Topic:custom:Name Nested.:flow_ethos:message:Type Listed.:external:sub:Vector<String> ] [] []",
    );
    assert!(
        generated.contains("pub struct Topic(pub super::custom::Name);"),
        "{generated}"
    );
    assert!(
        generated.contains("pub struct Nested(pub flow_ethos::message::Type);"),
        "{generated}"
    );
    assert!(
        generated
            .contains("pub struct Listed(pub ::external::sub::Vector<alloc::string::String>);"),
        "{generated}"
    );
    // The sibling prints with the colon, the crate with the period before its own.
    let print = read("Library [] [ Topic.custom:Name Nested.:flow_ethos:message:Type ] [] []")
        .protosize()
        .textualize();
    assert!(print.contains("Topic:custom:Name"), "{print}");
    assert!(print.contains("Nested.:flow_ethos:message:Type"), "{print}");

    let in_place = generates("Library [] [ Holder.{ Topic:custom:Name String } ] [] []");
    assert!(
        in_place.contains("pub struct Topic(pub super::custom::Name);"),
        "{in_place}"
    );
    assert!(in_place.contains("pub topic: Topic"), "{in_place}");
}

#[test]
fn a_rooted_import_inline_in_a_field_takes_its_leading_colon() {
    let generated = generates(
        "Library [] [ Failure.{ :protos:Error String } Carrier.{ :flow_ethos:message:Type :external:sub:Vector<String> } ] [] []",
    );
    assert!(
        generated.contains("pub error: protos::Error"),
        "{generated}"
    );
    assert!(
        generated.contains("flow_ethos::message::Type"),
        "{generated}"
    );
    assert!(
        generated.contains("external::sub::Vector<alloc::string::String>"),
        "{generated}"
    );

    let record = generates("Matrix [] [ Holder.{ :flow_ethos:message:Type String } ] [] [] []");
    assert!(record.contains("flow_ethos::message::Type"), "{record}");
}

#[test]
fn a_rooted_namespace_segment_is_uncapitalized_and_a_name_seen_twice_is_placed_beside() {
    for source in [
        "Library [ :Flow:Type ] [] [] []",
        "Library [] [ Holder.{ :flow:Message:Type } ] [] []",
        "Library [] [ Topic:Custom:Name ] [] []",
    ] {
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => {
                assert!(
                    matches!(data.problem, Problem::Name(_)),
                    "{source}: {:?}",
                    data.problem
                );
            }
            Err(Error::Structural(_)) => panic!("{source} is a conceptual refusal"),
            Ok(_) => panic!("{source} must be refused"),
        }
    }

    // `:a:b:` and its bracket are two siblings, so the second import's
    // names sit in the bracket at index three.
    match read("Library [ :a:b:[ X ] :c:[ Y X ] ] [] [] []").generate() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.problem, Problem::Collision("X".to_owned()));
            assert_eq!(data.integer_vector, vec![1, 0, 3, 1]);
        }
        other => panic!("a name imported twice is refused: {other:?}"),
    }
}

#[test]
fn an_authored_name_capturing_a_derived_inline_name_is_refused() {
    // The audit's row-15 probe: two enums each declare X in place, and an
    // authored X_Data would capture the short name. The authored name is
    // the occurrence refused, at its declaration.
    let probe = "Library [] [ P.[ X.{ String } Y ] Q.[ X.{ Integer } Y ] X_Data.String ] [] []";
    assert!(read(probe).generate().is_ok());
    let captured = "Library [] [ P.[ X.{ String } Y ] P_X_Data.String ] [] []";
    assert!(read(captured).generate().is_ok());
    let captured =
        "Library [] [ P.[ X.{ String } Y ] Q.[ X.{ Integer } Y ] P_X_Data.String ] [] []";
    match read(captured).generate() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.problem, Problem::Collision("P_X_Data".to_owned()));
            assert_eq!(data.integer_vector, vec![1, 1, 2, 0]);
        }
        _ => panic!("an authored name capturing a derived one is refused"),
    }
    let captured = "Library [] [ P.[ X.{ String } Y ] X_Data.String ] [] []";
    match read(captured).generate() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.problem, Problem::Collision("X_Data".to_owned()));
            assert_eq!(data.integer_vector, vec![1, 1, 1, 0]);
        }
        _ => panic!("an authored X_Data beside a unique inline X is refused"),
    }
}

#[test]
fn signal_input_and_output_inline_payloads_are_unique_file_wide() {
    let generated = match read("Signal [] [ Ask.{ String } ] [ Ask.{ Integer } ] []").generate() {
        Ok(generated) => generated.rust,
        Err(_) => panic!("Input and Output each declaring Ask in place generate"),
    };
    assert!(generated.contains("pub struct Input_Ask_Data"));
    assert!(generated.contains("pub struct Output_Ask_Data"));
    syn::parse_file(&generated).expect("generated Rust parses");
}

/// The trait whose capability yields the conceptual refusal a source meets on generation.
trait Refusing {
    fn refusal(&self) -> (Vec<i64>, Problem);
}

impl Refusing for str {
    fn refusal(&self) -> (Vec<i64>, Problem) {
        match read(self).generate() {
            Err(Error::Conceptual(data)) => (data.integer_vector, data.problem),
            Err(Error::Structural(_)) => panic!("{self} must be refused conceptually"),
            Ok(_) => panic!("{self} must be refused"),
        }
    }
}

/// The wrapper problem carrying the head and the structural type it wrapped.
fn wrapper(head: &str, wrapped: &str) -> Problem {
    Problem::Wrapper(Wrapper_Data {
        first_string: head.to_owned(),
        second_string: wrapped.to_owned(),
    })
}

#[test]
fn types_section_declarations_refuse_wrapper_named_structs_and_enums() {
    for (source, problem) in [
        (
            "Library [] [ Record.{ String } Wrapped.Record ] [] []",
            wrapper("Wrapped", "Record"),
        ),
        (
            "Library [] [ Choice.[ First Second ] Wrapped.Choice ] [] []",
            wrapper("Wrapped", "Choice"),
        ),
        (
            "Signal [] [ Ask ] [] [ Wrapped.Input ]",
            wrapper("Wrapped", "Input"),
        ),
    ] {
        assert_eq!(source.refusal().1, problem, "{source}");
    }
}

#[test]
fn a_variant_named_as_a_defined_type_declaring_a_payload_carries_that_payload() {
    // The carrying rule is a bare variant's: a variant with a payload of its
    // own is a variant of that name carrying that payload, the variant and
    // the type being two names in Rust.
    for (source, carried) in [
        (
            "Library [] [ Code.String TextPart.[ Plain.String Code.String ] ] [] []",
            "pubenumTextPart{Plain(alloc::string::String),Code(alloc::string::String),}",
        ),
        (
            "Library [] [ Code.String TextPart.[ Plain Code.{ String Integer } ] ] [] []",
            "pubenumTextPart{Plain,Code(Code_Data),}",
        ),
        (
            "Library [] [ Code.String Outer.[ Plain Inner.[ Other Code.[ A B ] ] ] ] [] []",
            "Code(Inner_Data_Code_Data)",
        ),
        (
            "Signal [] [ Ask ] [ Told ] [ Code.String Part.[ Plain Code.Integer ] ]",
            "pubenumPart{Plain,Code(i64),}",
        ),
    ] {
        let rust = source.compact();
        assert!(rust.contains(carried), "{source}: {rust}");
        assert!(
            rust.contains("pubstructCode(puballoc::string::String);"),
            "{source}: {rust}"
        );
    }
}

#[test]
fn a_root_section_variant_named_as_a_defined_type_declaring_a_payload_carries_that_payload() {
    for (source, carried) in [
        (
            "Signal [] [ Lock.Request ] [ Locked.Lock ] [ Request.String Lock.String ]",
            "pubenumInput{Lock(Request),}",
        ),
        (
            "Signal [] [ Ask.Lock ] [ Lock ] [ Lock.String ]",
            "pubenumOutput{Lock(Lock),}",
        ),
    ] {
        let rust = source.compact();
        assert!(rust.contains(carried), "{source}: {rust}");
    }
}

#[test]
fn the_vision_lock_signal_takes_lock_beside_a_declared_lock() {
    let rust = include_str!("../fixtures/lock-signal.ethos").compact();
    assert!(
        rust.contains("pubenumInput{Lock(LockRequest),Release(LockId),}"),
        "{rust}"
    );
    assert!(
        rust.contains("pubenumOutput{Locked(Lock),Released(Lock),}"),
        "{rust}"
    );
    assert!(
        rust.contains("pubstructLock{publock_id:LockId,publock_name:LockName,}"),
        "{rust}"
    );
    assert!(
        rust.contains(
            "fnlock(&self,lock_request:&LockRequest)->core::result::Result<Lock,Output>;"
        ),
        "{rust}"
    );
}

#[test]
fn a_bare_variant_named_as_an_imported_type_carries_it() {
    let rust = "Library [ :sema:Block ] [ Part.[ Plain.String Block ] ] [] []".compact();
    assert!(rust.contains("Block(sema::Block)"), "{rust}");
    let rust = "Library [ :sema:Block ] [ Part.[ Plain Block.:sema:Block ] ] [] []".compact();
    assert!(
        rust.contains("pubenumPart{Plain,Block(sema::Block),}"),
        "{rust}"
    );
}

#[test]
fn a_field_is_named_for_its_type_alone_never_its_namespace() {
    let rust = "Library [ :nexus:[ ConfigurationState ] :signal_orchestrate:[ OrchestrateNexusConfiguration ] ] [ StoredMetadata.{ ConfigurationState<OrchestrateNexusConfiguration> } Errors.{ :a:Error :b:sub:Error } Sourced.{ :flow_ethos:message:Type :external:Vector<String> } ] [] []".compact();
    assert!(
        rust.contains("puborchestrate_nexus_configuration_configuration_state:::nexus::ConfigurationState<signal_orchestrate::OrchestrateNexusConfiguration,>"),
        "{rust}"
    );
    assert!(
        rust.contains("pubstructErrors{pubfirst_error:a::Error,pubsecond_error:b::sub::Error,}"),
        "{rust}"
    );
    assert!(
        rust.contains("pubstructSourced{pubr#type:flow_ethos::message::Type,pubstring_vector:::external::Vector<alloc::string::String>,}"),
        "{rust}"
    );
}

#[test]
fn positions_whose_fields_would_meet_are_refused_at_the_later_position() {
    for (source, path) in [
        (
            "Library [] [ Pair.{ String String FirstString } FirstString.String ] [] []",
            vec![1, 1, 0, 1, 2],
        ),
        (
            "Library [] [ Holder.{ Inner.{ String String FirstString } } FirstString.String ] [] []",
            vec![1, 1, 0, 1, 0, 1, 2],
        ),
        (
            "Library [] [ Tree.[ Leaf Node.{ String String FirstString } ] FirstString.String ] [] []",
            vec![1, 1, 0, 1, 1, 1, 2],
        ),
        (
            "Signal [] [ Ask.{ String String FirstString } ] [ Told ] [ FirstString.String ]",
            vec![1, 1, 0, 1, 2],
        ),
        (
            "Matrix [] [ Record.{ String FirstString String } FirstString.String ] [] [] []",
            vec![1, 1, 0, 1, 1],
        ),
    ] {
        assert_eq!(
            source.refusal(),
            (path, Problem::DuplicateField("first_string".to_owned())),
            "{source}"
        );
    }
}

#[test]
fn an_enum_of_one_variant_is_refused_naming_the_enum() {
    // An enum has two variants or more: a declared enum is named by its
    // declaration, an enum a variant declares in place by that variant.
    for (source, path, enumeration) in [
        (
            "Library [] [ Reply.[ Accepted ] ] [] []",
            vec![1, 1, 0, 1],
            "Reply",
        ),
        (
            "Matrix [] [ Mode.[ Strict ] ] [] [] []",
            vec![1, 1, 0, 1],
            "Mode",
        ),
        (
            "Signal [] [ Ask ] [ Told ] [ Mode.[ Strict ] ]",
            vec![1, 3, 0, 1],
            "Mode",
        ),
    ] {
        assert_eq!(
            source.refusal(),
            (path, Problem::LoneVariant(enumeration.to_owned())),
            "{source}"
        );
    }
}

#[test]
fn an_inline_enum_of_one_variant_is_refused_naming_its_variant() {
    for (source, path, enumeration) in [
        (
            "Library [] [ Reply.[ Accepted Refused.[ Busy ] ] ] [] []",
            vec![1, 1, 0, 1, 1, 1],
            "Refused",
        ),
        (
            "Library [] [ Reply.[ Accepted Refused.[ Busy Down.[ Hard ] ] ] ] [] []",
            vec![1, 1, 0, 1, 1, 1, 1, 1],
            "Down",
        ),
        (
            "Signal [] [ Ask.[ Strict ] ] [ Told ] []",
            vec![1, 1, 0, 1],
            "Ask",
        ),
    ] {
        assert_eq!(
            source.refusal(),
            (path, Problem::LoneVariant(enumeration.to_owned())),
            "{source}"
        );
    }
}

#[test]
fn an_enum_of_no_variants_is_refused_naming_the_enum() {
    // Two variants or more: an enum of none is refused as one of one is,
    // declared, declared in place by a variant, or in a struct position.
    for (source, path, enumeration) in [
        ("Library [] [ Never.[] ] [] []", vec![1, 1, 0, 1], "Never"),
        (
            "Library [] [ Never.[] Holder.{ Never } ] [] []",
            vec![1, 1, 0, 1],
            "Never",
        ),
        (
            "Library [] [ Reply.[ Accepted Refused.[] ] ] [] []",
            vec![1, 1, 0, 1, 1, 1],
            "Refused",
        ),
        (
            "Matrix [] [ Holder.{ State.[] } ] [] [] []",
            vec![1, 1, 0, 1, 0, 1],
            "State",
        ),
        (
            "Emission [] [ Go ] [ Gone ] [ Never.[] ]",
            vec![1, 3, 0, 1],
            "Never",
        ),
    ] {
        assert_eq!(
            source.refusal(),
            (path, Problem::LoneVariant(enumeration.to_owned())),
            "{source}"
        );
    }
    // A root's sections are the root's: a Signal with no inputs and no
    // outputs generates no Input and no Output, and is accepted.
    assert!(read("Signal [] [] [] []").generate().is_ok());
    assert!(read("Emission [] [] [] []").generate().is_ok());
}

#[test]
fn an_enum_of_two_variants_is_accepted_declared_and_inline() {
    let rust = "Library [] [ Reply.[ Accepted Refused.[ Busy Down ] ] ] [] []".compact();
    assert!(
        rust.contains("pubenumReply{Accepted,Refused(Refused_Data),}"),
        "{rust}"
    );
    assert!(rust.contains("pubenumRefused_Data{Busy,Down,}"), "{rust}");
    // A root's sections are not enums the file declares: a Signal of one
    // input and one output is accepted.
    assert!(read("Signal [] [ Ask ] [ Told ] []").generate().is_ok());
}

#[test]
fn a_repeated_type_is_told_apart_as_first_and_second() {
    let rust = "Library [] [ Pair.{ String String } StringVector.String Both.{ ⟦ String ⟧ StringVector } ] [] []".compact();
    assert!(
        rust.contains("pubstructPair{pubfirst_string:alloc::string::String,pubsecond_string:alloc::string::String,}"),
        "{rust}"
    );
    assert!(
        rust.contains("pubstructBoth{pubfirst_string_vector:alloc::vec::Vec<alloc::string::String>,pubsecond_string_vector:StringVector,}"),
        "{rust}"
    );
}

#[test]
fn a_variant_named_as_an_implied_type_carries_nothing_and_takes_a_payload() {
    let rust = "Signal [] [ Input ] [ Output ] []".compact();
    assert!(rust.contains("pubenumInput{Input,}"), "{rust}");
    assert!(rust.contains("pubenumOutput{Output,}"), "{rust}");
    let rust = "Signal [] [ Input.Ask ] [ Told ] [ Ask.String ]".compact();
    assert!(rust.contains("pubenumInput{Input(Ask),}"), "{rust}");
}

#[test]
fn a_variant_named_as_a_defined_type_and_written_bare_carries_it() {
    let source = "Library [] [ Held.[ Lock Free Count.Integer ] Lock.{ Integer } ] [] []";
    let file = read(source);
    assert!(
        file.print()
            .contains("Held.[\n    Lock\n    Free\n    Count.Integer ]")
    );
    assert_eq!(file, read(&file.print()));
    let rust = source.compact();
    assert!(
        rust.contains("pubenumHeld{Lock(Lock),Free,Count(i64),}"),
        "{rust}"
    );
    let rust = "Signal [] [ Acquire.Request ] [ Lock ] [ Request.String Lock.String ]".compact();
    assert!(rust.contains("pubenumOutput{Lock(Lock),}"), "{rust}");
}

#[test]
fn a_bare_variant_uses_a_builtin_type_but_not_a_trait() {
    let rust =
        "Library [] [ Value.[ String Integer Decimal Boolean Sized Pending ] ] [ Pending.[] ] []"
            .compact();
    assert!(
        rust.contains("pubenumValue{String(alloc::string::String),Integer(i64),Decimal(datom_codec::Decimal),Boolean(bool),Sized,Pending,}"),
        "{rust}"
    );
    let rust = "Signal [] [ String ] [ Integer ] []".compact();
    assert!(
        rust.contains(
            "fnstring(&self,string:&alloc::string::String,)->core::result::Result<i64,Output>;"
        ),
        "{rust}"
    );
    assert!(matches!(
        "Library [] [ Value.[ Option Pending ] ] [] []".refusal().1,
        Problem::Arity(_)
    ));
    let rust = "Library [] [ Value.[ Option.Option<Integer> Pending ] ] [] []".compact();
    assert!(rust.contains("Option(core::option::Option<i64>)"), "{rust}");
    // An emission is a type of its own: one named bare for a built-in is
    // refused (ethos-emission 0.5.0), and a head of its own carries it.
    assert_eq!(
        "Emission [] [ String ] [ Integer ] []".refusal().1,
        Problem::Import("String".to_owned())
    );
    let rust = "Emission [] [ Say.String ] [ Integer ] []".compact();
    assert!(rust.contains("pubenumEmission{Say(Say),}"), "{rust}");
    assert!(
        rust.contains("implEmittedforSay{typeOutcome=i64;}"),
        "{rust}"
    );
}

#[test]
fn a_variant_may_not_repeat_its_own_name_as_its_payload() {
    for (source, path) in [
        (
            "Library [] [ Lock.{ Integer } Held.[ Lock.Lock Free ] ] [] []",
            vec![1, 1, 1, 1, 0, 1],
        ),
        (
            "Library [] [ Value.[ Free String.String ] ] [] []",
            vec![1, 1, 0, 1, 1, 1],
        ),
        (
            "Library [ :sema:Block ] [ Part.[ Plain Block.Block ] ] [] []",
            vec![1, 1, 0, 1, 1, 1],
        ),
        (
            "Signal [] [ Lock.Lock ] [ Opened ] [ Lock.Integer ]",
            vec![1, 1, 0, 1],
        ),
        (
            "Signal [] [ Open ] [ Lock.Lock ] [ Lock.Integer ]",
            vec![1, 2, 0, 1],
        ),
        (
            "Library [] [ Holder.[ Empty Held.[ Lock.Lock Free ] ] Lock.Integer ] [] []",
            vec![1, 1, 0, 1, 1, 1, 0, 1],
        ),
        (
            "Library [] [ Held.( Lock.Lock ) Lock.Integer ] [] []",
            vec![1, 1, 0, 1, 0, 1],
        ),
    ] {
        assert_eq!(
            source.unread(),
            (path, Problem::Expected(Form::Variant)),
            "{source}"
        );
    }
}

#[test]
fn variant_wrapping_of_named_types_and_inline_shapes_remains_valid() {
    let source = "Library [] [ Record.{ String } Inner.[ First Second ] Outer.[ Other Wrapped.Record Nested.Inner Items.⟦ String ⟧ Inline.{ String Integer } ] ] [] []";
    assert!(read(source).generate().is_ok(), "{source}");
}

#[test]
fn scalar_vector_inline_and_nested_newtype_wrapping_remains_valid() {
    for source in [
        "Library [] [ Distance.Integer ] [] []",
        "Library [] [ Meters.Integer Distance.Meters ] [] []",
        "Library [] [ Names.⟦ String ⟧ More.Names ] [] []",
        "Library [] [ Record.{ String } Holder.{ Inline.Record } ] [] []",
        "Signal [] [ Acquire.LockRequest ] [ Locked.Lock ] [ LockRequest.{ String } Lock.{ String } ]",
    ] {
        assert!(read(source).generate().is_ok(), "{source}");
    }
}

#[test]
fn a_declared_intrinsic_name_is_refused_by_name() {
    // Declaring Result used to shadow the intrinsic, and the later
    // Result<String Integer> failed as an obscure Arity.{ 0 2 }.
    assert_eq!(
        "Library [] [ Result.{ String } Pair.{ Result<String Integer> } ] [] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Intrinsic("Result".to_owned()))
    );
    assert_eq!(
        "Library [] [] [ Option.[] ] []".refusal(),
        (vec![1, 2, 0, 0], Problem::Intrinsic("Option".to_owned()))
    );
    assert_eq!(
        "Signal [] [] [] [ Integer.{ String } ]".refusal(),
        (vec![1, 3, 0, 0], Problem::Intrinsic("Integer".to_owned()))
    );
}

#[test]
fn meaning_is_resolved_only_when_declared_or_imported() {
    assert_eq!(
        "Library [] [ Note.{ Meaning } ] [] []".refusal().1,
        Problem::Undeclared("Meaning".to_owned())
    );
    let declared = "Library [] [ Meaning.String Note.{ Meaning } ] [] []".compact();
    assert!(
        declared.contains("pubstructMeaning(puballoc::string::String);")
            && declared.contains("pubstructNote{pubmeaning:Meaning,}"),
        "{declared}"
    );
    let imported = "Library [ :custom:Meaning ] [ Note.{ Meaning } ] [] []".compact();
    assert!(
        imported.contains("pubstructNote{pubmeaning:custom::Meaning,}"),
        "{imported}"
    );
}

#[test]
fn a_lowercase_type_or_trait_name_is_refused() {
    assert_eq!(
        "Library [] [ a.{ String } ] [] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Case("a".to_owned()))
    );
    assert_eq!(
        "Library [] [] [ runnable.[] ] []".refusal(),
        (vec![1, 2, 0, 0], Problem::Case("runnable".to_owned()))
    );
    assert_eq!(
        "Matrix [] [ record.{ String } ] [] [] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Case("record".to_owned()))
    );
}

#[test]
fn a_type_with_no_finite_value_is_refused() {
    assert_eq!(
        "Library [] [ S.{ Self } ] [] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Cycle("S".to_owned()))
    );
    assert_eq!(
        "Library [] [ Leaf.String A.{ Leaf B } B.{ A } ] [] []".refusal(),
        (vec![1, 1, 1, 0], Problem::Cycle("A".to_owned()))
    );
    assert_eq!(
        "Library [] [ E.[ Only.E Also.E ] ] [] []".refusal(),
        (vec![1, 1, 0, 0], Problem::Cycle("E".to_owned()))
    );
    // A Vector, an Option or another variant is a way out.
    for finite in [
        "Library [] [ S.{ ⟦ Self ⟧ } ] [] []",
        "Library [] [ S.{ Option<Self> } ] [] []",
        "Library [] [ E.[ Leaf Node.{ E E } ] ] [] []",
        "Library [] [ S.{ Result<Self String> } ] [] []",
    ] {
        assert!(read(finite).generate().is_ok(), "{finite} generates");
    }
}

#[test]
fn outer_option_and_result_are_written_fully_qualified() {
    let generated = match read(
        "Library [] [ Wrapped.{ Option<Integer> Result<String Integer> } Chain.{ Option<Chain> } ] [] []",
    )
    .generate()
    {
        Ok(generated) => generated.rust,
        Err(_) => panic!("outer containers generate"),
    };
    assert!(generated.contains("pub integer_option: core::option::Option<i64>"));
    assert!(
        generated.contains(
            "pub string_integer_result: core::result::Result<alloc::string::String, i64>"
        )
    );
    assert!(generated.contains("core::option::Option<alloc::boxed::Box<Chain>>"));
    assert!(!generated.contains(" Option<"));
    assert!(!generated.contains(" Result<"));
}

#[test]
fn every_generated_item_carries_rustfmt_skip() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut generated = vec![
        format!("{root}/src/error.rs"),
        format!("{root}/src/ethos-zero.rs"),
    ];
    let mut directories = vec![format!("{root}/tests/generated")];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).expect("generated fixtures") {
            let path = entry.expect("fixture entry").path();
            if path.is_dir() {
                directories.push(path.display().to_string());
            } else {
                generated.push(path.display().to_string());
            }
        }
    }
    for path in generated {
        let text = std::fs::read_to_string(&path).expect("generated module reads");
        assert!(
            text.starts_with(
                "#![allow(\n    dead_code,\n    non_camel_case_types,\n    non_snake_case,\n    unused_extern_crates,\n    clippy::type_complexity\n)]\n"
            ),
            "{path} opens with the generated-file header"
        );
        let file = syn::parse_file(&text).expect("generated module parses");
        for item in &file.items {
            let attributes = match item {
                syn::Item::Struct(item) => &item.attrs,
                syn::Item::Enum(item) => &item.attrs,
                // What a process takes where one kind of thing returns to it is that type, bare.
                syn::Item::Type(item) => &item.attrs,
                syn::Item::Trait(item) => &item.attrs,
                syn::Item::Const(item) => &item.attrs,
                syn::Item::Impl(item) => &item.attrs,
                syn::Item::ExternCrate(item) => &item.attrs,
                _ => panic!("{path} holds an item generation does not emit"),
            };
            assert!(
                attributes.iter().any(|attribute| {
                    let segments = &attribute.path().segments;
                    segments.len() == 2
                        && segments[0].ident == "rustfmt"
                        && segments[1].ident == "skip"
                }),
                "{path}: an item lacks #[rustfmt::skip]"
            );
        }
    }
}

/// The generated Rust with its whitespace removed, so an assertion names the
/// signature and not where prettyplease breaks it.
trait Compact {
    fn compact(&self) -> String;
}

impl Compact for str {
    fn compact(&self) -> String {
        match read(self).generate() {
            Ok(rust) => rust
                .rust
                .chars()
                .filter(|glyph| !glyph.is_whitespace())
                .collect(),
            Err(error) => panic!("{self} must generate: {error:?}"),
        }
    }
}

#[test]
fn an_empty_yield_returns_nothing_for_every_receiver() {
    let source = "Library [] [ Event.{ String } ] [ Acting.[ after!{ [ Event ] [] } reset![] look.{ [ Event ] [] } touch.[] make:{ [ Event ] [] } start:[] ] ] []";
    let rust = source.compact();
    for expected in [
        "fnafter(&mutself,input:Event);",
        "fnreset(&mutself);",
        "fnlook(&self,input:Event);",
        "fntouch(&self);",
        "fnmake(input:Event);",
        "fnstart();",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    let acting = rust
        .split("pubtraitActing")
        .nth(1)
        .expect("the trait is generated");
    assert!(!acting.contains("->"), "{rust}");
    // The empty yield prints back and reads as it was written.
    let file = read(source);
    match file.generate() {
        Ok(generated) => {
            syn::parse_file(&generated.rust).expect("generated Rust parses");
        }
        Err(error) => panic!("{source} must generate: {error:?}"),
    }
    let printed = file.protosize().textualize();
    let compact: String = printed
        .chars()
        .filter(|glyph| !glyph.is_whitespace())
        .collect();
    assert!(compact.contains("after!{[Event][]}"), "{printed}");
    assert!(compact.contains("reset![]"), "{printed}");
    assert_eq!(read(&printed), file);
}

#[test]
fn an_empty_yield_takes_a_trait_input_as_a_parameter() {
    let rust =
        "Library [ :harness:Event ] [] [ Transitionable.[ after!{ [ Event ] [] } ] ] []".compact();
    assert!(
        rust.contains("pubtraitTransitionable{fnafter<N:harness::Event>(&mutself,input:N);}"),
        "{rust}"
    );
    // An input of Self still asks a sized receiver.
    let rust = "Library [] [] [ Absorbing.[ absorb!{ [ Self ] [] } ] ] []".compact();
    assert!(
        rust.contains("fnabsorb(&mutself,input:Self)whereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn a_yield_bracket_of_two_types_is_refused() {
    for (source, path) in [
        (
            "Library [] [] [ Acting.[ act.[ String Integer ] ] ] []",
            vec![1, 2, 0, 1, 0, 1],
        ),
        (
            "Library [] [] [ Acting.[ act!{ [ String ] [ String Integer ] } ] ] []",
            vec![1, 2, 0, 1, 0, 1, 1],
        ),
    ] {
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => assert_eq!(
                (data.integer_vector, data.problem),
                (path, Problem::Yield),
                "{source}"
            ),
            _ => panic!("{source} must be refused as it is read"),
        }
    }
}

#[test]
fn a_trait_in_an_input_becomes_a_parameter_bounded_by_it() {
    let rust = "Library [] [] [ Textualizable.[ textualize.[ String ] ] Resolvable.[ resolve.{ [ Textualizable ] [ Self ] } ] ] []".compact();
    assert!(
        rust.contains("fnresolve<N:Textualizable>(&self,input:N)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn each_trait_in_the_inputs_takes_its_own_parameter() {
    let rust = "Library [ :protos:Textualizable ] [] [ Joinable.[ join!{ [ Textualizable Textualizable Self ] [ Integer ] } ] ] []".compact();
    assert!(
        rust.contains("fnjoin<N:protos::Textualizable,O:protos::Textualizable>(&mutself,input_0:N,input_1:O,input_2:Self,)->i64whereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn a_trait_in_a_yield_becomes_a_parameter_bounded_by_it() {
    let rust = "Library [] [] [ Textualizable.[ textualize.[ String ] ] Making.[ make:[ Textualizable ] ] ] []".compact();
    assert!(rust.contains("fnmake<N:Textualizable>()->N;"), "{rust}");
}

#[test]
fn a_trait_the_head_already_binds_stays_the_associated_type() {
    let rust = "Library [] [] [ Textualizable.[ textualize.[ String ] ] Streamable.{ [] [ Item<Textualizable> ] [] [ push!{ [ Textualizable ] [ Self ] } ] } ] []".compact();
    assert!(
        rust.contains("fnpush(&mutself,input:Self::Item)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn self_and_the_traits_own_parameters_stay_as_they_are() {
    let rust = "Library [ :serde:Serializable ] [] [ Processable<Serializable>.[ process.{ [ Serializable Self ] [ Self ] } ] ] []".compact();
    assert!(
        rust.contains("fnprocess(&self,input_0:A,input_1:Self)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn a_concrete_type_in_an_input_is_written_as_that_type() {
    let rust = "Library [] [ Rec.String ] [ Resolvable.[ resolve.{ [ Self Rec ] [ Self ] } ] ] []"
        .compact();
    assert!(
        rust.contains("fnresolve(&self,input_0:Self,input_1:Rec)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
    let rust = "Library [] [] [ Resolvable.[ resolve.{ [ String ] [ Self ] } ] ] []".compact();
    assert!(
        rust.contains("fnresolve(&self,input:alloc::string::String)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
    let rust =
        "Library [] [ Outline.String ] [ Outlined.[ outline.{ [ ⟦ Outline ⟧ ] [ Self ] } ] ] []"
            .compact();
    assert!(
        rust.contains("fnoutline(&self,input:alloc::vec::Vec<Outline>)->SelfwhereSelf:Sized;"),
        "{rust}"
    );
}

#[test]
fn a_stream_takes_two_types() {
    for (source, problem) in [
        (
            "Signal [] [ Watch ] [ Watched.Stream<String> ] []",
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 2,
                second_integer: 1,
            }),
        ),
        (
            "Signal [] [ Watch ] [ Watched.Stream<String Integer Boolean> ] []",
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 2,
                second_integer: 3,
            }),
        ),
        (
            "Signal [] [ Watch ] [ Watched.Stream ] []",
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 2,
                second_integer: 0,
            }),
        ),
    ] {
        assert_eq!(source.refusal(), (vec![1, 2, 0, 1], problem), "{source}");
    }
}

#[test]
fn a_stream_is_refused_wherever_it_is_not_a_whole_output_or_a_capability_s_yield() {
    let placement = Problem::Placement("Stream".to_owned());
    for (source, path) in [
        // A field, of every root.
        (
            "Library [] [ Rec.{ Stream<String Integer> } ] [] []",
            vec![1, 1, 0, 1, 0],
        ),
        (
            "Matrix [] [ Rec.{ String Stream<String Integer> } ] [] [] []",
            vec![1, 1, 0, 1, 1],
        ),
        // An alias.
        (
            "Library [] [ Feed.Stream<String Integer> ] [] []",
            vec![1, 1, 0, 1],
        ),
        (
            "Signal [] [ Ask ] [ Told ] [ Feed.Stream<String Integer> ]",
            vec![1, 3, 0, 1],
        ),
        // A variant's payload in a declared enum.
        (
            "Library [] [ E.[ A.Stream<String Integer> B ] ] [] []",
            vec![1, 1, 0, 1, 0, 1],
        ),
        (
            "Signal [] [ Ask ] [ Told ] [ E.[ A.Stream<String Integer> B ] ]",
            vec![1, 3, 0, 1, 0, 1],
        ),
        // An Emission's outcome section.
        (
            "Emission [] [ Go ] [ Gone.Stream<String Integer> ] []",
            vec![1, 2, 0, 1],
        ),
        // A Signal's input.
        (
            "Signal [] [ Watch.Stream<String Integer> ] [ Watched ] []",
            vec![1, 1, 0, 1],
        ),
        // Inside another type, in an output.
        (
            "Signal [] [ Watch ] [ Watched.⟦ Stream<String Integer> ⟧ ] []",
            vec![1, 2, 0, 1, 0],
        ),
        (
            "Signal [] [ Watch ] [ Watched.Option<Stream<String Integer>> ] []",
            vec![1, 2, 1, 0],
        ),
        (
            "Signal [] [ Watch ] [ Watched.Stream<Stream<String Integer> Integer> ] []",
            vec![1, 2, 1, 0],
        ),
        (
            "Signal [] [ Watch ] [ Watched.Stream<String Stream<String Integer>> ] []",
            vec![1, 2, 1, 1],
        ),
        // In an output, but not as its whole payload.
        (
            "Signal [] [ Watch ] [ Watched.{ Stream<String Integer> } ] []",
            vec![1, 2, 0, 1, 0],
        ),
        (
            "Signal [] [ Watch ] [ Watched.[ Open.Stream<String Integer> Shut ] ] []",
            vec![1, 2, 0, 1, 0, 1],
        ),
        // A capability's input.
        (
            "Library [] [] [ Merging.{ [] [ State Change ] [] [ merge.{ [ Stream<State Change> ] [ Integer ] } ] } ] []",
            vec![1, 2, 0, 1, 3, 0, 1, 0, 0],
        ),
        // A capability's input, where the capability yields nothing.
        (
            "Library [] [] [ Merging.{ [] [ State Change ] [] [ merge!{ [ Stream<State Change> ] [] } ] } ] []",
            vec![1, 2, 0, 1, 3, 0, 1, 0, 0],
        ),
        // Inside a capability's yield.
        (
            "Library [] [] [ Publishing.{ [] [ State Change ] [] [ open.[ Option<Stream<State Change>> ] ] } ] []",
            vec![1, 2, 0, 1, 3, 0, 1, 1, 0],
        ),
    ] {
        assert_eq!(source.refusal(), (path, placement.clone()), "{source}");
    }
}

#[test]
fn a_capability_yields_a_stream_of_its_associated_types() {
    let rust = include_str!("../fixtures/publishing-trait.ethos").compact();
    assert!(
        rust.contains("pubtraitPublishing{typeState;typeChange;fnopen(&self,input:Self::State)->signal::Stream<Self::State,Self::Change>;}"),
        "{rust}"
    );
}

#[test]
fn a_stream_output_holds_one_frame_and_its_input_is_answered_with_the_stream() {
    let rust = include_str!("../fixtures/stream-signal.ethos").compact();
    // prettyplease ends a parameter list it wraps with a comma.
    let rust = rust.replace(",)", ")");
    for expected in [
        "pubenumOutput{Launched(FlowId),Watched(signal::Frame<alloc::vec::Vec<Pane>,Changed>),Subscribed(signal::Frame<FlowId,Changed>),Refused(alloc::string::String),}",
        "pubenumAnswer{Once(Output),Watched(signal::Stream<alloc::vec::Vec<Pane>,Changed>),Subscribed(signal::Stream<FlowId,Changed>),}",
        "fnlaunch(&self,launch_request:&LaunchRequest)->core::result::Result<FlowId,Output>;",
        "fnwatch(&self,selection:&Selection)->core::result::Result<signal::Stream<alloc::vec::Vec<Pane>,Changed>,Output>;",
        "fnsubscribe(&self)->core::result::Result<signal::Stream<FlowId,Changed>,Output>;",
        "pubtraitAnswerable{typeAnswer;fnanswer<Nexus:Answering>(&self,nexus:&Nexus)->Self::Answer;}",
        "implAnswerableforInput{typeAnswer=Answer;fnanswer<Nexus:Answering>(&self,nexus:&Nexus)->Answer{matchself{",
        "Answer::Once(nexus.launch(carried).map_or_else(|refusal|refusal,Output::Launched))",
        "nexus.watch(carried).map_or_else(Answer::Once,Answer::Watched)",
        "nexus.subscribe().map_or_else(Answer::Once,Answer::Subscribed)",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    // The answer holds a live stream: it is never archived and derives nothing.
    let answer = rust
        .split("pubenumAnswer")
        .next()
        .expect("text before the answer");
    assert!(
        answer.ends_with("#[allow(clippy::large_enum_variant)]"),
        "{rust}"
    );
}

#[test]
fn a_signal_with_no_stream_answers_with_its_output() {
    let rust = "Signal [] [ Ask ] [ Told.String ] []".compact();
    assert!(
        rust.contains("implAnswerableforInput{typeAnswer=Output;fnanswer<Nexus:Answering>(&self,nexus:&Nexus)->Output{"),
        "{rust}"
    );
    assert!(!rust.contains("pubenumAnswer"), "{rust}");
    // A stream output answering no input is a reaction: its frame is an
    // Output, and no input is answered with it.
    let rust = "Signal [] [ Ask ] [ Told Pushed.Stream<String Integer> ] []".compact();
    assert!(
        rust.contains("Pushed(signal::Frame<alloc::string::String,i64>)"),
        "{rust}"
    );
    assert!(rust.contains("typeAnswer=Output;"), "{rust}");
    assert!(!rust.contains("pubenumAnswer"), "{rust}");
}

#[test]
fn a_stream_output_named_once_is_refused_and_one_named_answer_is_answered() {
    assert_eq!(
        "Signal [] [ Ask Watch ] [ Told Once.Stream<String Integer> ] []".refusal(),
        (vec![1, 2, 1, 0], Problem::Collision("Once".to_owned()))
    );
    // An output answered once may be named Once, and a stream Answer.
    let rust = "Signal [] [ Ask Watch ] [ Once Answer.Stream<String Integer> ] []".compact();
    // prettyplease ends a parameter list it wraps with a comma.
    let rust = rust.replace(",)", ")");
    for expected in [
        "pubenumAnswer{Once(Output),Answer(signal::Stream<alloc::string::String,i64>),}",
        "Answer::Once(nexus.ask().map_or_else(|refusal|refusal,|()|Output::Once))",
        "nexus.watch().map_or_else(Answer::Once,Answer::Answer)",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
}

#[test]
fn the_retired_stream_block_is_refused() {
    // `Name.Stream.( … )` is no type: its body is read where a reference
    // stands, and refused there.
    for (source, path) in [
        (
            "Signal [] [ Watch ] [ Watched.Stream.( Query Event ) ] []",
            vec![1, 2, 0, 1],
        ),
        (
            "Library [] [ Feed.Stream.( Query Event ) ] [] []",
            vec![1, 1, 0, 1],
        ),
        (
            "Signal [] [ Watch.Stream.( Query Event ) ] [ Watched ] []",
            vec![1, 1, 0, 1],
        ),
    ] {
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => assert_eq!(
                (data.integer_vector, data.problem),
                (path, Problem::Expected(Form::Reference)),
                "{source}"
            ),
            _ => panic!("{source} must be refused as it is read"),
        }
    }
}

#[test]
fn white_vectors_generate_nested_rust_vectors_and_legacy_spelling_is_refused() {
    let legacy = "Library [] [ FilePath.String SyntaxError.Vector<FilePath> Table.{ Vector<Vector<Option<String>>> } Tree.{ Vector<Self> } Reply.[ Many.Vector<FilePath> Empty ] ] [ Listing.[ list![ Vector<FilePath> ] ] ] []";
    assert_eq!(legacy.refusal().1, Problem::Undeclared("Vector".to_owned()));

    let white = "Library [] [ FilePath.String SyntaxError.⟦ FilePath ⟧ Table.{ ⟦ ⟦ Option<String> ⟧ ⟧ } Tree.{ ⟦ Self ⟧ } Reply.[ Many.⟦ FilePath ⟧ Empty ] ] [ Listing.[ list![ ⟦ FilePath ⟧ ] ] ] []";
    let rust = white.compact();
    assert!(
        rust.contains("pubstructSyntaxError(puballoc::vec::Vec<FilePath>)"),
        "{rust}"
    );
    assert!(
        rust.replace(",>", ">").contains(
            "alloc::vec::Vec<alloc::vec::Vec<core::option::Option<alloc::string::String>>>"
        ),
        "{rust}"
    );
    assert!(rust.contains("Many(alloc::vec::Vec<FilePath>)"), "{rust}");
}

#[test]
fn vector_is_not_a_builtin_name_and_a_type_named_vector_is_declared() {
    assert_eq!(
        "Library [] [ Alias.Vector<String> ] [] []".refusal().1,
        Problem::Undeclared("Vector".to_owned()),
    );
    let rust = "Library [] [ Vector.{ String } Holder.{ Vector ⟦ Vector ⟧ } ] [] []".compact();
    assert!(
        rust.contains("pubstructVector{pubstring:alloc::string::String,}"),
        "{rust}"
    );
    assert!(
        rust.contains("pubvector:Vector,pubvector_vector:alloc::vec::Vec<Vector>,"),
        "{rust}"
    );
}

#[test]
fn white_vectors_keep_their_meaning_when_the_legacy_name_is_imported() {
    let rust = "Library [ :external:Vector ] [ External.Vector<String> BuiltIn.⟦ String ⟧ ] [] []"
        .compact();
    assert!(
        rust.contains("pubstructExternal(pub::external::Vector<alloc::string::String>)"),
        "{rust}"
    );
    assert!(
        rust.contains("pubstructBuiltIn(puballoc::vec::Vec<alloc::string::String>)"),
        "{rust}"
    );
}

#[test]
fn equal_nested_white_vectors_carry_the_same_type_in_two_emissions() {
    let rust =
        "Emission [] [ First.⟦ ⟦ String ⟧ ⟧ Second.⟦⟦String⟧⟧ ] [ FirstResult SecondResult ] []"
            .compact();
    assert!(
        rust.contains(
            "pubstructFirst(puballoc::vec::Vec<alloc::vec::Vec<alloc::string::String>>);"
        ),
        "{rust}"
    );
    assert!(
        rust.contains(
            "pubstructSecond(puballoc::vec::Vec<alloc::vec::Vec<alloc::string::String>>);"
        ),
        "{rust}"
    );
}

#[test]
fn malformed_white_vectors_keep_their_arity_and_a_written_vector_is_undeclared() {
    for (source, problem) in [
        (
            "Library [] [ Alias.Vector<String Integer> ] [] []",
            Problem::Undeclared("Vector".to_owned()),
        ),
        (
            "Library [] [ Alias.⟦ String Integer ⟧ ] [] []",
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 1,
                second_integer: 2,
            }),
        ),
        (
            "Library [] [ Alias.Vector ] [] []",
            Problem::Undeclared("Vector".to_owned()),
        ),
    ] {
        let Err(Error::Conceptual(error)) = Potential::<File>::from(source)
            .actualize()
            .and_then(|file| file.generate())
        else {
            panic!("invalid vector must be refused: {source}");
        };
        assert_eq!(
            (error.integer_vector, error.problem),
            (vec![1, 1, 0, 1], problem),
            "{source}"
        );
    }
}

#[test]
fn a_white_enclosure_holds_exactly_one_type() {
    for (contents, count) in [
        ("", 0),
        ("String Integer", 2),
        ("Option<String> Integer", 2),
    ] {
        let source = format!("Library [] [ Alias.⟦ {contents} ⟧ ] [] []");
        let Err(Error::Conceptual(error)) = Potential::<File>::from(source.as_str()).actualize()
        else {
            panic!("invalid vector arity must be refused: {source}");
        };
        assert_eq!(error.integer_vector, vec![1, 1, 0, 1], "{source}");
        assert_eq!(
            error.problem,
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 1,
                second_integer: count,
            }),
            "{source}"
        );
    }
}

#[test]
fn white_vector_errors_point_to_the_authored_element() {
    let (path, problem) =
        "Library [] [ Record.{ First.⟦ Option<⟦ Missing ⟧> ⟧ String } ] [] []".refusal();
    assert_eq!(problem, Problem::Undeclared("Missing".to_owned()));
    assert_eq!(path, vec![1, 1, 0, 1, 0, 1, 1, 0, 0]);

    for source in [
        "Library ⟦ String ⟧ [] [] []",
        "Library [] [ Reply.[ ⟦ String ⟧ Empty ] ] [] []",
        "Library [] [ Alias.⟦ String ⟧<Integer> ] [] []",
        "Library [] [ Alias.⟦ { String } ⟧ ] [] []",
        "Library [] [] [ Bad<⟦ String ⟧>.[] ] []",
    ] {
        assert!(
            Potential::<File>::from(source)
                .actualize()
                .and_then(|file| file.generate())
                .is_err(),
            "{source}"
        );
    }
}

#[test]
fn a_legacy_emission_is_refused_before_looking_for_colliding_types() {
    let (_, problem) =
        "Emission [] [ First.Vector<String> Second.⟦ String ⟧ ] [ Done Gone ] []".refusal();
    assert_eq!(problem, Problem::Undeclared("Vector".to_owned()));
}

#[test]
fn inline_vector_elements_print_round_trip_and_generate_the_split_types() {
    let source = include_str!("../fixtures/vector-inline.ethos");
    let split = include_str!("../fixtures/vector-split.ethos");
    let file = read(source);
    let printed = file.print();
    assert!(printed.contains("Topics.⟦Topic.String⟧"), "{printed}");
    assert_eq!(read(&printed), file);
    assert_eq!(read(&file.protosize().textualize()), file);
    // The Rust types agree. The authored declarations differ, so their
    // own digest literals must be checked separately rather than compared.
    let projection = |source: &str| {
        let text = generates(source);
        let mut stripped = String::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("::signal::ContractDigest(") {
            let (before, after) = rest.split_at(at + "::signal::ContractDigest(".len());
            stripped.push_str(before);
            let end = after.find("i64)").expect("a digest literal");
            stripped.push_str("<own digest>");
            rest = &after[end..];
        }
        stripped.push_str(rest);
        // Each type bears its digest in the order its declaration is met.
        let mut items: Vec<String> = stripped
            .split("#[rustfmt::skip]")
            .map(String::from)
            .collect();
        items.sort();
        items
    };
    assert_eq!(projection(source), projection(split));
    assert_eq!(
        projection("Library [] [ Nodes.⟦Node.Option<String>⟧ ] [] []"),
        projection("Library [] [ Node.Option<String> Nodes.⟦Node⟧ ] [] []"),
    );
    let signal = generates("Signal [] [ Put.⟦Topic.String⟧ ] [ PutDone.Topic ] []");
    assert!(signal.contains("pub struct Topic("));
    assert!(signal.contains("Put(alloc::vec::Vec<Topic>)"));
    assert!(signal.contains("PutDone(Topic)"));
}

#[test]
fn an_inline_vector_element_is_checked_like_an_ordinary_declaration() {
    let (path, refusal) = "Library [] [ Topic.Integer Topics.⟦Topic.String⟧ ] [] []".refusal();
    assert_eq!(refusal, Problem::Collision("Topic".to_owned()));
    assert_eq!(path, vec![1, 1, 1, 1, 0, 0]);
    let (path, refusal) =
        "Library [] [ Topic.Integer Holder.{ Option<⟦Topic.String⟧> } ] [] []".refusal();
    assert_eq!(refusal, Problem::Collision("Topic".to_owned()));
    assert_eq!(path, vec![1, 1, 1, 1, 1, 0, 0, 0]);
    assert_eq!(
        "Library [] [ Topics.⟦Topic.Bogus⟧ ] [] []".refusal(),
        (
            vec![1, 1, 0, 1, 0, 1],
            Problem::Undeclared("Bogus".to_owned())
        )
    );
    for (source, actual) in [
        ("Library [] [ Topics.⟦Topic.String Integer⟧ ] [] []", 2),
        ("Library [] [ Topics.⟦⟧ ] [] []", 0),
    ] {
        match Potential::<File>::from(source).actualize() {
            Err(Error::Conceptual(data)) => assert_eq!(data.problem, Problem::arity(1, actual)),
            other => panic!("{source} must fail vector arity, got {other:?}"),
        }
    }
    assert_eq!(
        "Library [] [ Work.{ String } Topics.⟦Topic.Work⟧ ] [] []"
            .refusal()
            .1,
        Problem::Wrapper(Wrapper_Data {
            first_string: "Topic".to_owned(),
            second_string: "Work".to_owned(),
        })
    );
}

// ---------------------------------------------------------------------------
// Open enums: a parenthesis declares an enum a datom adds to
// ---------------------------------------------------------------------------

/// The trait whose capability yields where and why a source is refused as
/// it is read, before it is checked.
trait Unreading {
    fn unread(&self) -> (Vec<i64>, Problem);
}

impl Unreading for str {
    fn unread(&self) -> (Vec<i64>, Problem) {
        match Potential::<File>::from(self).actualize() {
            Err(Error::Conceptual(data)) => (data.integer_vector, data.problem),
            Err(Error::Structural(_)) => panic!("{self} must be refused conceptually"),
            Ok(_) => panic!("{self} must be refused as it is read"),
        }
    }
}

const OPEN_ENUM: &str =
    "Library [] [ Domain.( System ) Role.( Direction.Domain Design.Domain ) ] [] []";

#[test]
fn a_parenthesis_declares_an_open_enum_that_prints_back_as_written() {
    let file = read(OPEN_ENUM);
    let compact = file.protosize().compact();
    assert!(compact.contains("Domain.( System )"), "{compact}");
    assert!(
        compact.contains("Role.( Direction.Domain Design.Domain )"),
        "{compact}"
    );
    // The vertical print lays the parenthesis out as a bracket, its
    // variants beneath the head, two spaces in from where it starts.
    let printed = file.protosize().textualize();
    assert!(printed.contains("Domain.( System )"), "{printed}");
    assert!(
        printed.contains("Role.(\n      Direction.Domain\n      Design.Domain )"),
        "{printed}"
    );
    assert_eq!(read(&printed), file);
    assert_eq!(read(&compact), file);
    let rust = file.generate().unwrap_or_else(|_| panic!("generates")).rust;
    assert!(rust.contains("pub enum Role"));
    assert!(rust.contains("Direction(Domain)"));
    assert!(
        rust.contains("Added(datom_codec::OpenEnumAdded<Role, Domain>)"),
        "{rust}"
    );
    assert!(
        rust.contains("Added(datom_codec::OpenEnumAdded<Domain, ()>)"),
        "{rust}"
    );
    assert_eq!(rust.matches("datom_codec::OpenEnum)]").count(), 2, "{rust}");
    // What every open enum shares is Datom Codec's, never written per file.
    assert!(!rust.contains("trait"), "{rust}");
    // The only impls are the digest each type bears.
    assert!(
        rust.split("impl ")
            .skip(1)
            .all(|part| part.starts_with("::signal::Contracted for")),
        "{rust}"
    );
    assert!(!rust.contains("_Added"), "{rust}");
}

#[test]
fn an_open_enum_may_hold_one_fixed_variant_or_none() {
    for source in [
        "Library [] [ Domain.( System ) ] [] []",
        "Library [] [ Domain.( ) ] [] []",
        "Library [] [ Domain.( ) Role.( Direction.Domain ) ] [] []",
    ] {
        assert!(read(source).generate().is_ok(), "{source}");
    }
}

#[test]
fn every_variant_of_an_open_enum_carries_one_type_or_none() {
    for (source, path, variant) in [
        (
            "Library [] [ Domain.( System ) Role.( Direction.Domain Design ) ] [] []",
            vec![1, 1, 1, 1, 1],
            "Design",
        ),
        (
            "Library [] [ Domain.( System ) Role.( Direction Design.Domain ) ] [] []",
            vec![1, 1, 1, 1, 1],
            "Design",
        ),
        (
            "Library [] [ Domain.( System ) Role.( Direction.Domain Design.String ) ] [] []",
            vec![1, 1, 1, 1, 1],
            "Design",
        ),
        (
            "Library [] [ Domain.( System ) Role.( Domain System ) ] [] []",
            vec![1, 1, 1, 1, 1],
            "System",
        ),
    ] {
        assert_eq!(
            source.refusal(),
            (path, Problem::Carrying(variant.to_owned()))
        );
    }
    assert_eq!(
        "Library [] [ Role.( Direction.{ String } ) ] [] []".unread(),
        (vec![1, 1, 0, 1, 0, 1], Problem::Expected(Form::Reference))
    );
}

#[test]
fn an_open_enum_resolves_its_bare_fixed_variant_before_checking_its_shared_payload() {
    let source =
        "Library [] [ Held.( Lock Taken.Lock ) Lock.Integer Words.( String Text.String ) ] [] []";
    let file = read(source);
    let printed = file.print();
    assert!(
        printed.contains("Held.(\n    Lock\n    Taken.Lock )"),
        "{printed}"
    );
    assert_eq!(read(&printed), file);
    let rust = source.compact();
    assert!(
        rust.contains(
            "pubenumHeld{Lock(Lock),Taken(Lock),Added(datom_codec::OpenEnumAdded<Held,Lock>),}"
        ),
        "{rust}"
    );
    assert!(
        rust.contains("pubenumWords{String(alloc::string::String),Text(alloc::string::String),Added(datom_codec::OpenEnumAdded<Words,alloc::string::String>),}"),
        "{rust}"
    );
}

#[test]
fn an_enclosure_ethos_gives_no_meaning_is_refused_at_its_path() {
    // Protos reads five more glyph pairs as enclosures; Ethos gives none of
    // them a meaning, so each is refused where it stands, as any structure
    // Ethos does not know is.
    for (opener, closer) in [("⟨", "⟩"), ("⟬", "⟭"), ("⟪", "⟫"), ("‹", "›"), ("⦅", "⦆")]
    {
        let alias = format!("Library [] [ Alias.{opener} String {closer} ] [] []");
        assert_eq!(
            alias.unread(),
            (vec![1, 1, 0, 1], Problem::Expected(Form::Reference)),
            "{alias}"
        );
        let section = format!("Library {opener} {closer} [] [] []");
        assert_eq!(section.unread().0, vec![1, 0], "{section}");
    }
}

#[test]
fn an_open_variant_is_a_capitalized_word_and_never_the_added_arm() {
    for (source, path, problem) in [
        (
            "Library [] [ Domain.( System system ) ] [] []",
            vec![1, 1, 0, 1, 1],
            Problem::Case("system".to_owned()),
        ),
        (
            "Library [] [ Domain.( System Flow_Zero ) ] [] []",
            vec![1, 1, 0, 1, 1],
            Problem::Case("Flow_Zero".to_owned()),
        ),
        (
            "Library [] [ Domain.( System Added ) ] [] []",
            vec![1, 1, 0, 1, 1],
            Problem::Collision("Added".to_owned()),
        ),
        (
            "Library [] [ Domain.( System System ) ] [] []",
            vec![1, 1, 0, 1, 1],
            Problem::Collision("System".to_owned()),
        ),
    ] {
        assert_eq!(source.refusal(), (path, problem), "{source}");
    }
}

#[test]
fn an_open_enum_generates_no_name_beside_its_own() {
    // The trait, the refusal, the kept words and the added arm are Datom
    // Codec's, so a file declaring an open enum may use their names.
    for source in [
        "Library [] [ Domain.( System ) Domain_Added.String ] [] []",
        "Library [] [ Domain.( System ) OpenEnumVariants.String ] [] []",
        "Library [] [ OpenEnum.String Domain.( System ) ] [] []",
    ] {
        assert!(read(source).generate().is_ok(), "{source}");
    }
}

#[test]
fn an_error_inside_a_parenthesis_is_located_where_it_lies() {
    use ethos_zero::Locating;
    let source =
        "Library\n[]\n[ Domain.( System )\n  Role.( Direction.Domain\n         Design.String ) ]\n";
    let potential = Potential::<File>::from(source);
    let Err(error) = potential
        .actualize()
        .and_then(|file| file.generate().map(|_| ()))
    else {
        panic!("refused");
    };
    let location = potential.locate(&error);
    assert_eq!((location.line.0, location.column.0), (5, 10));
}

#[test]
fn a_map_is_a_btree_map_and_a_named_map_is_a_newtype_over_it() {
    let rust = generates("Library [] [ Locks.⦃ LockName.String LockId.Integer ⦄ ] [] []");
    let rust: String = rust
        .chars()
        .filter(|glyph| !glyph.is_whitespace())
        .collect();
    assert!(
        rust.contains("pubstructLocks(puballoc::collections::BTreeMap<LockName,LockId>);"),
        "{rust}"
    );
    // The key newtype is ordered, and so is its archive; it bears the codec's
    // `Keying` under the datom feature, delegating to what it is a newtype over.
    assert!(rust.contains("#[rkyv(derive(PartialEq,Eq,PartialOrd,Ord))]pubstructLockName(puballoc::string::String);"), "{rust}");
    assert!(
        rust.contains(
            "#[cfg(feature=\"datom\")]#[rustfmt::skip]impldatom_codec::KeyingforLockName{"
        ),
        "{rust}"
    );
    assert!(rust.contains("fnas_word(&self)->&str{datom_codec::Keying::as_word(&self.0)}"));
    assert!(
        rust.contains("fnfrom_word(word:&str)->Self{Self(datom_codec::Keying::from_word(word))}")
    );
    // The value is no key: its newtype has neither.
    assert!(!rust.contains("KeyingforLockId"));
    assert_eq!(rust.matches("#[rkyv(derive").count(), 1, "{rust}");
}

#[test]
fn a_map_held_by_a_field_is_named_type_first() {
    let rust =
        "Library [] [ Port.Integer Record.{ ⦃ String Port ⦄ Option<⦃ String Port ⦄> } ] [] []"
            .compact();
    assert!(
        rust.contains(
            "pubstring_port_map:alloc::collections::BTreeMap<alloc::string::String,Port>,"
        ),
        "{rust}"
    );
    assert!(
        rust.contains("pubstring_port_map_option:core::option::Option<alloc::collections::BTreeMap<alloc::string::String,Port>"),
        "{rust}"
    );
    // A key that is `String` itself is no newtype: nothing bears `Keying`.
    assert!(!rust.contains("datom_codec::Keying"), "{rust}");
}

#[test]
fn every_newtype_a_key_is_a_newtype_over_bears_keying() {
    let rust = "Library [] [ Host.String Site.Host Services.{ ⦃ Site Integer ⦄ } ] [] []".compact();
    for keyed in ["Host", "Site"] {
        assert!(
            rust.contains(&format!("impldatom_codec::Keyingfor{keyed}{{")),
            "{keyed} in {rust}"
        );
    }
    // Declared apart from the map, the key is still found.
    let rust = "Library [] [ Services.{ ⦃ Site Integer ⦄ } Site.Host Host.String ] [] []".compact();
    assert!(rust.contains("impldatom_codec::KeyingforHost{"), "{rust}");
    assert!(rust.contains("impldatom_codec::KeyingforSite{"), "{rust}");
}

#[test]
fn a_map_key_the_file_cannot_see_through_is_left_to_the_rust_bound() {
    // An import is no declaration of this file: no refusal, and a newtype
    // over it delegates its word to it.
    let rust = "Library [ :external:[ Word ] ] [ Table.⦃ Word Integer ⦄ Kept.Word Other.⦃ Kept Integer ⦄ ] [] []"
        .compact();
    assert!(
        rust.contains("pubstructTable(puballoc::collections::BTreeMap<external::Word,i64>)"),
        "{rust}"
    );
    assert!(rust.contains("impldatom_codec::KeyingforKept{"), "{rust}");
    assert!(!rust.contains("KeyingforTable"), "{rust}");
}

#[test]
fn a_map_holds_exactly_a_key_and_a_value() {
    for (contents, count) in [
        ("", 0),
        ("String", 1),
        ("String Integer String", 3),
        ("Option<String> Integer String", 3),
    ] {
        let source = format!("Library [] [ Alias.⦃ {contents} ⦄ ] [] []");
        let Err(Error::Conceptual(error)) = Potential::<File>::from(source.as_str()).actualize()
        else {
            panic!("invalid map arity must be refused: {source}");
        };
        assert_eq!(error.integer_vector, vec![1, 1, 0, 1], "{source}");
        assert_eq!(
            error.problem,
            Problem::Arity(ethos_zero::Arity_Data {
                first_integer: 2,
                second_integer: count,
            }),
            "{source}"
        );
    }
}

#[test]
fn a_key_that_is_no_string_or_newtype_over_one_is_refused_at_the_key() {
    for (source, key) in [
        ("Library [] [ Alias.⦃ Integer String ⦄ ] [] []", "Integer"),
        (
            "Library [] [ Count.Integer Alias.⦃ Count String ⦄ ] [] []",
            "Count",
        ),
        (
            "Library [] [ Alias.⦃ LockName.Integer String ⦄ ] [] []",
            "LockName",
        ),
        ("Library [] [ Alias.⦃ ⟦ String ⟧ String ⦄ ] [] []", "Vector"),
        (
            "Library [] [ Alias.⦃ ⦃ String String ⦄ String ⦄ ] [] []",
            "Map",
        ),
        (
            "Library [] [ Alias.⦃ Option<String> String ⦄ ] [] []",
            "Option",
        ),
        (
            "Library [] [ Record.{ String } Alias.⦃ Record String ⦄ ] [] []",
            "Record",
        ),
        (
            "Library [] [ Choice.[ First Second ] Alias.⦃ Choice String ⦄ ] [] []",
            "Choice",
        ),
        (
            "Library [] [ Names.⟦ String ⟧ Alias.⦃ Names String ⦄ ] [] []",
            "Names",
        ),
        (
            "Library [] [ Open.( First ) Alias.⦃ Open String ⦄ ] [] []",
            "Open",
        ),
    ] {
        let (path, problem) = source.refusal();
        assert_eq!(problem, Problem::MapKey(key.to_owned()), "{source}");
        assert_eq!(path.last(), Some(&0), "{source}: {path:?}");
    }
}

#[test]
fn a_map_key_refusal_lies_at_the_key_and_a_value_error_at_the_value() {
    use ethos_zero::Locating;
    let (path, problem) = "Library [] [ Alias.⦃ Integer String ⦄ ] [] []".refusal();
    assert_eq!(path, vec![1, 1, 0, 1, 0]);
    assert_eq!(problem, Problem::MapKey("Integer".to_owned()));
    let (path, problem) = "Library [] [ Alias.⦃ String Missing ⦄ ] [] []".refusal();
    assert_eq!(path, vec![1, 1, 0, 1, 1]);
    assert_eq!(problem, Problem::Undeclared("Missing".to_owned()));
    // A key with arguments stands two nodes wide, so its value follows at two.
    let (path, problem) = "Library [] [ Alias.⦃ Option<String> Missing ⦄ ] [] []".refusal();
    assert_eq!(path, vec![1, 1, 0, 1, 0]);
    assert_eq!(problem, Problem::MapKey("Option".to_owned()));
    let source = "Library\n[]\n[ Alias.⦃ Integer\n         String ⦄ ]\n";
    let potential = Potential::<File>::from(source);
    let Err(error) = potential
        .actualize()
        .and_then(|file| file.generate().map(|_| ()))
    else {
        panic!("refused");
    };
    let location = potential.locate(&error);
    assert_eq!((location.line.0, location.column.0), (3, 11));
}

#[test]
fn a_map_in_place_of_a_trait_or_a_declaration_is_refused() {
    for source in [
        "Library [] [] [ Bad<⦃ String Integer ⦄>.[] ] []",
        "Library ⦃ String Integer ⦄ [] [] []",
        "Library [] [ Reply.[ ⦃ String Integer ⦄ Empty ] ] [] []",
    ] {
        assert!(
            Potential::<File>::from(source)
                .actualize()
                .and_then(|file| file.generate())
                .is_err(),
            "{source}"
        );
    }
}

#[test]
fn a_map_reaching_its_owner_is_inhabited_and_the_inline_declarations_of_a_map_are_one_namespace() {
    generates("Library [] [ Tree.{ ⦃ String Tree ⦄ } ] [] []");
    let (_, problem) = "Library [] [ Locks.⦃ LockName.String LockName.Integer ⦄ ] [] []".refusal();
    assert_eq!(problem, Problem::Collision("LockName".to_owned()));
}
