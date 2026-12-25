//! Compile generated contracts with Datom enabled. The two external crates
//! without a published digest are exercised through owned positive fixtures.

// The Flow Nexus files import `flow:[ FlowId Voice Event ]`; here the crate
// itself is `flow`, re-exporting the generated Flow Library.
extern crate self as flow;
pub use flow_library::{Event, FlowId, Voice};

#[path = "support/types.rs"]
mod support;
pub use support::*;

// The generated contracts' digest API is the real Signal API.  Keep the
// historical stream stand-in in support/types.rs for these fixtures: Signal 17's
// live Stream is backed by an executor and cannot be constructed from the
// fixture vectors.  Re-exporting the digest names (rather than reproducing
// them here) keeps contract identity and handshake behavior on Signal itself.
extern crate self as signal;

pub use signal_wire::{ContractDigest, Contracted, Greeting, Handshake};

/// The hand-written names that `:super:` and `:crate:` fixture imports see.
/// This is an owned test namespace, so its digest includes those declarations
/// and both the Flow and Signal names it re-exports; it is not Signal's digest.
pub const DIGEST: ContractDigest = Handshake::composed(
    Handshake::of_source(include_str!("support/types.rs")).contract_digest,
    &[flow_library::DIGEST, signal_wire::DIGEST],
);

#[test]
fn an_external_import_keeps_its_digest_requirement() {
    // `protos` is deliberately not given a test DIGEST.  Once regenerated,
    // this old fixture must name `protos::DIGEST`; there is no fallback to the
    // crate's own digest or to an invented test namespace.
    assert!(include_str!("generated/scalar-newtypes.rs").contains("protos::DIGEST"));
    assert!(include_str!("generated/processable-traits.rs").contains("serde::DIGEST"));
}

impl Summarizable for sink_associations::Sink {
    fn summarize(&self) -> String {
        self.string.clone()
    }
}
impl Fillable for sink_associations::Sink {}

#[path = "generated/alias-format.rs"]
mod alias_format;
#[path = "generated/answer-input.rs"]
mod answer_input;
#[path = "generated/bare-emission.rs"]
mod bare_emission;
#[path = "generated/capability-traits.rs"]
mod capability_traits;
#[path = "generated/command-emission.rs"]
mod command_emission;
#[path = "generated/composition-types.rs"]
mod composition_types;
#[path = "generated/empty-signal.rs"]
mod empty_signal;
#[path = "generated/entry-memory.rs"]
mod entry_memory;
#[path = "generated/flow-library.rs"]
mod flow_library;
#[path = "generated/flow-memory.rs"]
mod flow_memory;
#[path = "generated/flow-signal.rs"]
mod flow_signal;
#[path = "generated/generic-shadow.rs"]
mod generic_shadow;
#[path = "generated/inline-collision.rs"]
mod inline_collision;
#[path = "generated/launch-newtypes.rs"]
mod launch_newtypes;
#[path = "generated/lock-signal.rs"]
mod lock_signal;

#[test]
fn a_named_variant_uses_the_carried_types_datom_and_a_unit_uses_only_its_name() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use lock_signal::{Held, Lock, LockId, LockName};
    use protos::{Compactable, Protosizable, ReaderBudget};

    let budget = Budget {
        remaining: 1024,
        reader: ReaderBudget::try_from(1024).unwrap(),
        depth: 0,
        maximum_depth: 64,
    };
    for (written, value) in [
        (
            "Lock.{ 42 build }",
            Held::Lock(Lock {
                lock_id: LockId(42),
                lock_name: LockName("build".to_owned()),
            }),
        ),
        ("Free", Held::Free),
        ("Count.7", Held::Count(7)),
        ("String.«a word»", Held::String("a word".to_owned())),
    ] {
        let mut reading = budget;
        let read = Potential::<Held>::from(written)
            .actualize(&mut reading)
            .unwrap();
        assert_eq!(read, value);
        assert_eq!(value.datomize(vec![]).protosize().compact(), written);
    }
    for written in ["Lock", "Lock.Lock.{ 42 build }", "Free.42", "String"] {
        let mut reading = budget;
        assert!(
            Potential::<Held>::from(written)
                .actualize(&mut reading)
                .is_err(),
            "{written}"
        );
    }
}

#[path = "generated/map-locks.rs"]
mod map_locks;
#[path = "generated/multi-types.rs"]
mod multi_types;
#[path = "generated/named-types.rs"]
mod named_types;
#[path = "generated/nested-collision.rs"]
mod nested_collision;
#[path = "generated/orchestrate.rs"]
mod orchestrate;
#[path = "generated/placed-types.rs"]
mod placed_types;
#[path = "generated/compiled/processable-traits.rs"]
mod processable_traits;
#[path = "generated/publishing-trait.rs"]
mod publishing_trait;
#[path = "generated/record-types.rs"]
mod record_types;
#[path = "generated/role-domain.rs"]
mod role_domain;
#[path = "generated/compiled/scalar-newtypes.rs"]
mod scalar_newtypes;
#[path = "generated/self-traits.rs"]
mod self_traits;
#[path = "generated/signal-decimal.rs"]
mod signal_decimal;
#[path = "generated/sink-associations.rs"]
mod sink_associations;
#[path = "generated/stream-signal.rs"]
mod stream_signal;
#[path = "generated/streamable-trait.rs"]
mod streamable_trait;
#[path = "generated/tree-types.rs"]
mod tree_types;
#[path = "generated/vector-inline.rs"]
mod vector_inline;
#[path = "generated/vector-split.rs"]
mod vector_split;

#[test]
fn nested_inline_payloads_have_distinct_rust_types() {
    let left = nested_collision::Outer::A(nested_collision::A_Data::X(
        nested_collision::A_Data_X_Data {
            string: String::new(),
        },
    ));
    let right = nested_collision::Outer::B(nested_collision::B_Data::X(
        nested_collision::B_Data_X_Data { integer: 1 },
    ));
    assert!(matches!(left, nested_collision::Outer::A(_)));
    assert!(matches!(right, nested_collision::Outer::B(_)));
}

#[test]
fn colliding_inline_payloads_are_named_for_their_enums() {
    let p = inline_collision::P::X(inline_collision::P_X_Data {
        string: String::new(),
    });
    let nested = inline_collision::P::Y(inline_collision::Y_Data::X(
        inline_collision::Y_Data_X_Data { integer: 2 },
    ));
    let q = inline_collision::Q::X(inline_collision::Q_X_Data { integer: 1 });
    let authored = inline_collision::X_Data(String::new());
    let unique = inline_collision::R::Z(inline_collision::Z_Data { string: authored.0 });
    assert!(matches!(p, inline_collision::P::X(_)));
    assert!(matches!(nested, inline_collision::P::Y(_)));
    assert!(matches!(q, inline_collision::Q::X(_)));
    assert!(matches!(unique, inline_collision::R::Z(_)));
}

#[test]
fn named_fields_and_signal_input_output_compile() {
    let record = record_types::Record {
        string: "Ada".to_owned(),
        integer: 1990,
    };
    assert_eq!(record.integer, 1990);
    let input = orchestrate::Input::Observe(orchestrate::ObserveSelection::Locks(
        orchestrate::Locks(vec![]),
    ));
    let output =
        orchestrate::Output::Observed(orchestrate::Observation::Locks(orchestrate::Locks(vec![])));
    assert!(matches!(input, orchestrate::Input::Observe(_)));
    assert!(matches!(output, orchestrate::Output::Observed(_)));
}

#[test]
fn generated_signal_input_round_trips_as_a_portable_archive() {
    let input = orchestrate::Input::Observe(orchestrate::ObserveSelection::Locks(
        orchestrate::Locks(vec![]),
    ));
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).expect("archive input");
    let restored =
        rkyv::from_bytes::<orchestrate::Input, rkyv::rancor::Error>(&bytes).expect("restore input");
    assert!(matches!(restored, orchestrate::Input::Observe(_)));
}

#[test]
fn generated_decimal_signal_archives_and_bears_datom_derives() {
    let input = signal_decimal::Input::Measure(signal_decimal::Measurement {
        decimal: datom_codec::Decimal::try_from(1.25).expect("1.25 is finite"),
    });
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).expect("archive decimal input");
    let restored = rkyv::from_bytes::<signal_decimal::Input, rkyv::rancor::Error>(&bytes)
        .expect("restore decimal input");
    assert_eq!(restored, input);
}

#[test]
fn recursive_generated_signal_archives_and_restores() {
    use tree_types::{Chain, Input, Node_Data, Output, Tree, Twig, Twin};
    let tree = Tree::Node(Node_Data {
        first_tree: Box::new(Tree::Many(vec![Tree::Leaf(1), Tree::Maybe(None)])),
        second_tree: Box::new(Tree::Maybe(Some(Box::new(Tree::Many(vec![
            Tree::Leaf(2),
            Tree::Many(vec![]),
        ]))))),
    });
    let twin = Twin {
        first_twig: Twig::Grow(Box::new(Twin {
            first_twig: Twig::Tip,
            second_twig: Twig::Tip,
        })),
        second_twig: Twig::Tip,
    };
    let inputs = [Input::Plant(tree.clone()), Input::Twine(twin.clone())];
    for input in inputs {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).expect("archive recursive input");
        let restored = rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes)
            .expect("restore recursive input");
        assert_eq!(restored, input);
    }
    let outputs = [
        Output::Planted(tree_types::Forest(vec![tree, Tree::Leaf(3)])),
        Output::Twined(Twig::Grow(Box::new(twin))),
    ];
    for output in outputs {
        let bytes =
            rkyv::to_bytes::<rkyv::rancor::Error>(&output).expect("archive recursive output");
        let restored = rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes)
            .expect("restore recursive output");
        assert_eq!(restored, output);
    }
    let chain = Chain {
        string: "head".to_owned(),
        chain_option: Some(Box::new(Chain {
            string: "tail".to_owned(),
            chain_option: None,
        })),
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&chain).expect("archive chain");
    let restored = rkyv::from_bytes::<Chain, rkyv::rancor::Error>(&bytes).expect("restore chain");
    assert_eq!(restored, chain);
    let knot = tree_types::Knot::Loop(tree_types::Loop {
        knot: Box::new(tree_types::Knot::Loop(tree_types::Loop {
            knot: Box::new(tree_types::Knot::End),
        })),
    });
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&knot).expect("archive knot");
    let restored =
        rkyv::from_bytes::<tree_types::Knot, rkyv::rancor::Error>(&bytes).expect("restore knot");
    assert_eq!(restored, knot);
}

#[test]
fn a_new_type_over_a_declared_type_reads_writes_and_archives_as_that_type() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use named_types::{
        ForgottenJob, FormerState, Grafted, Grafting, Input, Job, JobName, JobState, LastState,
        Output, Relayed, SiblingJob, Standing, Tree,
    };
    use protos::{Compactable, Protosizable, ReaderBudget};

    /// The value a text reads as and is written as, archived and restored.
    macro_rules! crosses {
        ($type:ty, $value:expr, $text:expr) => {
            let value: $type = $value;
            let read = Potential::<$type>::from($text).actualize(&mut Budget {
                remaining: 1024,
                reader: ReaderBudget::try_from(1024).unwrap(),
                depth: 0,
                maximum_depth: 64,
            });
            assert_eq!(read.as_ref(), Ok(&value));
            assert_eq!(value.datomize(vec![]).protosize().compact(), $text);
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&value).expect("archives");
            let restored =
                rkyv::from_bytes::<$type, rkyv::rancor::Error>(&bytes).expect("restores");
            assert_eq!(restored, value);
        };
    }
    let job = |name: &str| Job {
        job_name: JobName(name.to_owned()),
        integer: 7,
    };
    let leaf = |name: &str| {
        Grafted(Tree {
            job_name: JobName(name.to_owned()),
            grafted_vector: vec![],
            grafted_option: None,
        })
    };
    let grafted = Grafted(Tree {
        job_name: JobName("root".to_owned()),
        grafted_vector: vec![leaf("one"), leaf("two")],
        grafted_option: Some(Box::new(leaf("three"))),
    });
    crosses!(
        Input,
        Input::Forget(ForgottenJob(job("build"))),
        "Forget.{ build 7 }"
    );
    crosses!(
        Relayed,
        Relayed(Input::Forget(ForgottenJob(job("build")))),
        "Forget.{ build 7 }"
    );
    crosses!(
        Output,
        Output::Forgotten(Standing {
            last_state: LastState(JobState::Ended(3)),
            former_state: FormerState(LastState(JobState::Running)),
            sibling_job_vector: vec![SiblingJob(job("sibling"))],
        }),
        "Forgotten.{ Ended.3 Running [ { sibling 7 } ] }"
    );
    let text = "{ root [ { one [] None } { two [] None } ] Some.{ three [] None } }";
    crosses!(Grafted, grafted.clone(), text);
    crosses!(
        Output,
        Output::Regrown(Grafting::Refused(grafted)),
        format!("Regrown.Refused.{text}").as_str()
    );
}

#[test]
fn self_bearing_methods_are_sized_without_sizing_the_trait() {
    fn object_safe(value: &dyn self_traits::Mixed) -> String {
        value.inspect()
    }
    let _ = object_safe;
    let generated = include_str!("generated/self-traits.rs");
    assert!(generated.contains("fn factory(&self) -> Self"));
    assert!(generated.contains("Self: Sized;"));
    assert!(generated.contains("crate::Wrapper<Self>"));
    assert!(!generated.contains("pub trait Mixed: Sized"));
}

#[test]
fn constrained_trait_identity_compiles() {
    assert!(include_str!("generated/processable-traits.rs").contains("pub trait Processable"));
}

#[test]
fn operation_free_signal_shared_record_archives_and_round_trips_as_datom_text() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let shared = empty_signal::Shared {
        name: empty_signal::Name("domain".to_owned()),
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&shared).expect("archive shared record");
    assert_eq!(
        rkyv::from_bytes::<empty_signal::Shared, rkyv::rancor::Error>(&bytes)
            .expect("restore shared record"),
        shared
    );
    let text = shared.clone().datomize(vec![]).protosize().textualize();
    let mut pending = Potential::<empty_signal::Shared>::from(text);
    assert_eq!(
        pending
            .actualize(&mut Budget {
                remaining: 1024,
                reader: ReaderBudget::try_from(1024).unwrap(),
                depth: 0,
                maximum_depth: 1024,
            })
            .expect("restore shared datom"),
        shared
    );
}

#[test]
fn generated_memory_records_round_trip_as_datom_text() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let record = entry_memory::Record {
        string: "root".to_owned(),
        entry_vector: vec![entry_memory::Entry {
            string: "first".to_owned(),
            integer: 1,
        }],
    };
    let text = record.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(text, "{ root\n  [ { first 1 } ] }");
    let mut pending = Potential::<entry_memory::Record>::from(text);
    assert_eq!(
        pending
            .actualize(&mut Budget {
                remaining: 1024,
                reader: ReaderBudget::try_from(1024).unwrap(),
                depth: 0,
                maximum_depth: 1024,
            })
            .expect("restore memory record"),
        record
    );
}

#[test]
fn declared_newtypes_round_trip_as_datom_text() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let short = alias_format::Short("Ada".to_owned());
    let text = short.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(text, "Ada");
    let mut pending = Potential::<alias_format::Short>::from(text);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        })
        .expect("restore declared newtype");
    assert_eq!(restored, short);

    let provider = alias_format::OptionalSpiritGuardianProviderName(Some(
        alias_format::SpiritGuardianProviderName("provider".to_owned()),
    ));
    let tokens = alias_format::OptionalSpiritGuardianMaximumOutputTokens(Some(
        alias_format::SpiritGuardianMaximumOutputTokens(4_096),
    ));
    let nested = alias_format::Nested(vec![Some(Ok(String::new())), Some(Err(1)), None]);
    assert!(provider.0.is_some() && tokens.0.is_some());
    assert_eq!(nested.0.len(), 3);
}

/// A sink bearing the fixture's own capability trait.
struct Buffer {
    lines: Vec<String>,
}

/// A line of text, which summarizes as itself.
struct Line(&'static str);

impl capability_traits::Summarizable for Line {
    fn summarize(&self) -> String {
        self.0.to_owned()
    }
}

impl capability_traits::Fillable for Buffer {
    fn push<N: capability_traits::Summarizable>(&mut self, input: N) -> Result<i64, SinkError> {
        if self.lines.len() > 1 {
            return Err(SinkError::Full);
        }
        self.lines.push(input.summarize());
        Ok(self.lines.len() as i64)
    }
    fn drain(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }
    fn create() -> Self {
        Self { lines: Vec::new() }
    }
}

impl capability_traits::Summarizable for Buffer {
    fn summarize(&self) -> String {
        self.lines.join(" ")
    }
}

#[test]
fn capability_traits_are_implementable_traits() {
    use capability_traits::{Fillable, Summarizable};
    let mut buffer = Buffer::create();
    assert_eq!(buffer.push(Line("a")).ok(), Some(1));
    assert_eq!(buffer.push(Line("b")).ok(), Some(2));
    assert!(matches!(buffer.push(Line("c")), Err(SinkError::Full)));
    assert_eq!(buffer.summarize(), "a b");
    // Any Summarizable is taken, another Buffer among them.
    let mut outer = Buffer::create();
    assert_eq!(outer.push(buffer).ok(), Some(1));
    assert_eq!(outer.summarize(), "a b");
    assert_eq!(outer.drain().len(), 1);
    assert!(!matches!(SinkError::Closed, SinkError::Full));
}

#[test]
fn declared_container_names_do_not_capture_the_generated_containers() {
    let tree = composition_types::Tree {
        tree_option: Some(std::boxed::Box::new(composition_types::Tree {
            tree_option: None,
            vec_integer_result: Err(1),
        })),
        vec_integer_result: Ok(composition_types::Vec {
            string: String::new(),
        }),
    };
    let nested = composition_types::Nested::Choice(composition_types::Choice_Data::Item(
        composition_types::Choice_Data_Item_Data {
            vec: composition_types::Vec {
                string: String::new(),
            },
            integer: 0,
        },
    ));
    assert!(tree.tree_option.is_some());
    assert!(matches!(nested, composition_types::Nested::Choice(_)));
}

#[test]
fn a_declared_single_letter_type_is_not_shadowed() {
    let holder = generic_shadow::Holder {
        string: String::new(),
        a: generic_shadow::A {
            string: "a".to_owned(),
        },
    };
    assert_eq!(holder.a.string, "a");
}

#[test]
fn several_declarations_generate_side_by_side() {
    let record = multi_types::Record {
        string: String::new(),
        integer: 1,
    };
    let report = multi_types::Report {
        string: String::new(),
        integer_vector: vec![record.integer],
    };
    let id = multi_types::LockId(7);
    assert_eq!(report.integer_vector, vec![1]);
    assert!(matches!(
        multi_types::SinkError::Closed,
        multi_types::SinkError::Closed
    ));
    assert_eq!(id.0, 7);
}

#[test]
fn every_scalar_intrinsic_has_a_position() {
    let placed = placed_types::Placed {
        integer_option: None,
        integer: 0,
    };
    let score = placed_types::Score {
        decimal: datom_codec::Decimal::try_from(0.5).expect("0.5 is finite"),
        boolean: true,
        string: String::new(),
    };
    assert!(placed.integer_option.is_none());
    assert!(score.boolean);
}

#[test]
fn an_association_asserts_the_traits_a_type_bears() {
    let sink = sink_associations::Sink {
        string: "sunk".to_owned(),
        string_vector: vec![],
    };
    assert_eq!(sink.summarize(), "sunk");
    assert!(matches!(
        sink_associations::SinkError::Full,
        sink_associations::SinkError::Full
    ));
}

/// A stream bearing the fixture's complex trait.
struct Counter {
    count: i64,
}

impl Serializable for i64 {}
impl Fillable for Counter {}

impl streamable_trait::Streamable for Counter {
    type Item = i64;
    const CAPACITY: i64 = 2;
    fn next(&mut self) -> Option<i64> {
        if self.count >= Self::CAPACITY {
            return None;
        }
        self.count += 1;
        Some(self.count)
    }
}

#[test]
fn a_complex_trait_carries_its_supertrait_type_and_constant() {
    use streamable_trait::Streamable;
    let mut counter = Counter { count: 0 };
    assert_eq!(counter.next(), Some(1));
    assert_eq!(counter.next(), Some(2));
    assert_eq!(counter.next(), None);
}

/// The consumer writes the shared contract's impl. The generated pairing
/// supplies its associated type; the call reads its input from the emission.
impl translator_contract::Emittable for command_emission::Command_Data {
    type Outcome = <Self as command_emission::Emitted>::Outcome;

    fn emit(&self) -> Self::Outcome {
        match self.verb {
            command_emission::Verb::List => Self::Outcome::Done,
            command_emission::Verb::Show => Self::Outcome::Refused(2),
        }
    }
}

#[test]
fn an_emission_yields_the_outcome_its_position_binds() {
    use command_emission::{Argument, Command_Data, Emitted, Outcome_Data, Verb};
    use translator_contract::Emittable;
    let command = Command_Data {
        verb: Verb::Show,
        argument_vector: vec![Argument::Name("pane".to_owned()), Argument::Quiet],
    };
    let outcome: <Command_Data as Emitted>::Outcome = command.emit();
    assert_eq!(outcome, Outcome_Data::Refused(2));
    assert!(matches!(
        command_emission::Outcome::Outcome(outcome),
        command_emission::Outcome::Outcome(Outcome_Data::Refused(2))
    ));
}

impl translator_contract::Emittable for bare_emission::Probe {
    type Outcome = <Self as bare_emission::Emitted>::Outcome;

    fn emit(&self) -> Self::Outcome {
        Self::Outcome::Observed(7)
    }
}

impl translator_contract::Emittable for bare_emission::Ping {
    type Outcome = <Self as bare_emission::Emitted>::Outcome;

    fn emit(&self) {}
}

#[test]
fn a_bare_emission_carries_its_unit_and_yields_the_outcome_its_position_binds() {
    use bare_emission::{Emission, Emitted, Ping, Probe, Probed_Data};
    use translator_contract::Emittable;
    let outcome: <Probe as Emitted>::Outcome = Probe {}.emit();
    assert_eq!(outcome, Probed_Data::Observed(7));
    let (): <Ping as Emitted>::Outcome = Ping {}.emit();
    let emissions = [Emission::Probe, Emission::Ping];
    assert!(matches!(emissions[0], Emission::Probe));
    assert!(matches!(emissions[1], Emission::Ping));
}

/// A Flow Nexus that launches every voice but one, as flow 7, and takes
/// every report.
struct Launcher(Voice);

/// The capabilities a Signal leaves to its consumer: each input's own,
/// borrowing what the input carries; the input's generated `answer`
/// dispatches to them.
impl flow_signal::Answering for Launcher {
    fn launch(&self, launch: &flow_signal::Launch_Data) -> Result<FlowId, flow_signal::Output> {
        if launch.voice == self.0 {
            return Err(flow_signal::Output::Refused(
                flow_signal::Refused_Data::VoiceBusy(launch.voice.clone()),
            ));
        }
        Ok(FlowId(7))
    }

    fn report(&self, _report: &flow_signal::Report_Data) -> Result<(), flow_signal::Output> {
        Ok(())
    }
}

#[test]
fn a_signal_answers_each_input_by_its_capability_and_the_output_its_position_pairs() {
    use flow_signal::{Answerable, Brief, Input, Launch_Data, Output, Refused_Data, Report_Data};
    let busy = Voice::Mind(flow_library::Rank::Primary);
    let launcher = Launcher(busy.clone());
    let launch = |voice: Voice| {
        Input::Launch(Launch_Data {
            voice,
            brief: Brief("work".to_owned()),
        })
    };
    assert_eq!(
        launch(Voice::Psyche(flow_library::Rank::Secondary)).answer(&launcher),
        Output::Launched(FlowId(7))
    );
    assert_eq!(
        launch(busy.clone()).answer(&launcher),
        Output::Refused(Refused_Data::VoiceBusy(busy))
    );
    assert_eq!(
        Input::Report(Report_Data {
            flow_id: FlowId(7),
            event: Event::Stopped,
        })
        .answer(&launcher),
        Output::Reported
    );
}

/// A Nexus whose Signal has an input named `Answer`: its capability is
/// `answer`, which the dispatch, the input's own `answer`, leaves free.
struct Oracle;

impl answer_input::Answering for Oracle {
    fn answer(
        &self,
        question: &answer_input::Question,
    ) -> Result<answer_input::Reply, answer_input::Output> {
        Ok(answer_input::Reply(format!("{} answered", question.0)))
    }

    fn wake(&self, nexus: &answer_input::Nexus) -> Result<(), answer_input::Output> {
        if nexus.0.is_empty() {
            return Err(answer_input::Output::Woken);
        }
        Ok(())
    }
}

#[test]
fn an_input_named_answer_is_answered_by_its_own_capability() {
    use answer_input::{Answerable, Input, Nexus, Output, Question, Reply};
    assert_eq!(
        Input::Answer(Question("why".to_owned())).answer(&Oracle),
        Output::Answered(Reply("why answered".to_owned()))
    );
    assert_eq!(
        Input::Wake(Nexus("flow".to_owned())).answer(&Oracle),
        Output::Woken
    );
}

#[test]
fn the_flow_nexus_matrix_compiles_and_round_trips_as_datom_text() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    let budget = || Budget {
        remaining: 1024,
        reader: ReaderBudget::try_from(1024).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let memory = flow_memory::Flow {
        flow_id: FlowId(7),
        voice: Voice::Psyche(flow_library::Rank::Secondary),
        state: flow_memory::State::Running,
        event_vector: vec![
            Event::Started,
            Event::ToolUsed("Bash".to_owned()),
            Event::Stopped,
        ],
    };
    let text = memory.datomize(vec![]).protosize().textualize();
    let mut pending = Potential::<flow_memory::Flow>::from(text);
    assert_eq!(
        pending.actualize(&mut budget()).expect("restore memory"),
        memory
    );
    let _: FlowId = memory.flow_id;
}

#[test]
fn generated_launch_parses_the_supplied_newtype_form() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use launch_newtypes::{Address, Aspect, Brief, Input, Launch_Data, Layer, Remembering, Topic};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let text = "Launch.{ { Mind flowNexus Tertiary } «» «Report that this test flow started.» }";
    let actual = Potential::<Input>::from(text)
        .actualize(&mut Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 128,
        })
        .expect("the supplied Launch form composes through generated newtypes");
    assert_eq!(
        actual,
        Input::Launch(Launch_Data {
            address: Address {
                aspect: Aspect::Mind,
                topic: Topic("flowNexus".into()),
                layer: Layer::Tertiary
            },
            remembering: Remembering(String::new()),
            brief: Brief("Report that this test flow started.".into()),
        })
    );
    assert_eq!(actual.datomize(vec![]).protosize().compact(), text);
}

#[test]
fn a_scalar_newtype_derives_what_its_scalar_supports() {
    use scalar_newtypes::{Alias, Enabled, ExchangeId, Host, Port, Weight};
    fn copyable<T: Copy + Ord + std::hash::Hash>() {}
    fn ordered<T: Ord + std::hash::Hash>() {}
    // Integer, Boolean and Decimal newtypes, direct and chained: Copy and Ord.
    copyable::<ExchangeId>();
    copyable::<Port>();
    copyable::<Enabled>();
    copyable::<Weight>();
    // String newtypes, direct and chained: Ord without Copy.
    ordered::<Host>();
    ordered::<Alias>();
    let first = ExchangeId(0);
    let copy = first;
    assert!(first < ExchangeId(1) && copy == first);
    assert!(Port(ExchangeId(1)) > Port(first));
    assert!(Host("a".into()) < Host("b".into()));
}

/// The derive list the generated text carries for a declared type.
fn derives_of(declaration: &str) -> &'static str {
    let text = include_str!("generated/scalar-newtypes.rs");
    let marker = format!("pub struct {declaration}");
    let before = text.split(&marker).next().unwrap();
    let list = before.rsplit("#[derive(").next().unwrap();
    list.split(")]").next().unwrap().to_owned().leak()
}

#[test]
fn the_capability_matrix_adds_only_what_the_scalar_supports() {
    let supported = |name: &str, copy: bool, ordering: bool| {
        let derives = derives_of(name);
        let has = |word: &str| derives.split(", ").any(|derived| derived == word);
        assert_eq!(has("Copy"), copy, "{name}: Copy");
        assert_eq!(has("PartialOrd"), ordering, "{name}: PartialOrd");
        assert_eq!(has("Ord"), ordering, "{name}: Ord");
        assert!(has("Eq") && has("Hash"), "{name}: Eq and Hash stay");
        for arithmetic in ["Add", "Sub", "Mul", "Div", "Default"] {
            assert!(!has(arithmetic), "{name}: {arithmetic} is never derived");
        }
    };
    for name in ["ExchangeId", "Port", "Enabled", "Weight"] {
        supported(name, true, true);
    }
    for name in ["Host", "Alias"] {
        supported(name, false, true);
    }
    // A container and an imported name establish no order.
    for name in ["Names", "Failure", "Record"] {
        supported(name, false, false);
    }
}

/// A Nexus that launches every request as flow 7, streams the panes it
/// holds, and refuses to stream another's.
struct Publisher;

impl stream_signal::Answering for Publisher {
    fn launch(
        &self,
        _launch_request: &stream_signal::LaunchRequest,
    ) -> Result<stream_signal::FlowId, stream_signal::Output> {
        Ok(stream_signal::FlowId(7))
    }

    fn watch(
        &self,
        selection: &stream_signal::Selection,
    ) -> Result<Stream<Vec<stream_signal::Pane>, stream_signal::Changed>, stream_signal::Output>
    {
        use stream_signal::{Changed, Pane, Selection};
        match selection {
            Selection::All => {
                let pane = Pane {
                    string: "editor".to_owned(),
                    integer: 1,
                };
                Ok(Stream(
                    vec![
                        Frame::Opened(vec![pane.clone()]),
                        Frame::Changed(Changed::Opened(pane)),
                        Frame::Changed(Changed::Closed(1)),
                        Frame::Ended(Ending::Closed),
                    ]
                    .into_iter(),
                ))
            }
            Selection::Mine => Err(stream_signal::Output::Refused("none held".to_owned())),
        }
    }

    fn subscribe(
        &self,
    ) -> Result<Stream<stream_signal::FlowId, stream_signal::Changed>, stream_signal::Output> {
        Ok(Stream(
            vec![
                Frame::Opened(stream_signal::FlowId(7)),
                Frame::Lagged(stream_signal::FlowId(8)),
            ]
            .into_iter(),
        ))
    }
}

#[test]
fn a_streaming_signal_answers_once_or_with_a_stream_whose_every_frame_is_one_output() {
    use stream_signal::{Answer, Answerable, FlowId, Input, LaunchRequest, Output, Selection};
    let launched = Input::Launch(LaunchRequest {
        string: "work".to_owned(),
    })
    .answer(&Publisher);
    assert!(matches!(
        launched,
        Answer::Once(Output::Launched(FlowId(7)))
    ));
    let refused = Input::Watch(Selection::Mine).answer(&Publisher);
    assert!(matches!(refused, Answer::Once(Output::Refused(_))));
    let Answer::Watched(stream) = Input::Watch(Selection::All).answer(&Publisher) else {
        panic!("watching every pane is answered with a stream");
    };
    let mut frames = 0;
    for frame in stream {
        let output = Output::Watched(frame);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).expect("archive a frame");
        let restored =
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).expect("restore a frame");
        assert_eq!(restored, output);
        frames += 1;
    }
    assert_eq!(frames, 4);
    let Answer::Subscribed(stream) = Input::Subscribe.answer(&Publisher) else {
        panic!("subscribing is answered with a stream");
    };
    let outputs: Vec<Output> = stream.map(Output::Subscribed).collect();
    assert_eq!(
        outputs,
        vec![
            Output::Subscribed(Frame::Opened(FlowId(7))),
            Output::Subscribed(Frame::Lagged(FlowId(8))),
        ]
    );
}

#[test]
fn a_frame_round_trips_as_datom_text() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    let output = stream_signal::Output::Watched(Frame::Changed(stream_signal::Changed::Closed(3)));
    let text = output.datomize(vec![]).protosize().textualize();
    let mut pending = Potential::<stream_signal::Output>::from(text);
    assert_eq!(
        pending
            .actualize(&mut Budget {
                remaining: 1024,
                reader: ReaderBudget::try_from(1024).unwrap(),
                depth: 0,
                maximum_depth: 1024,
            })
            .expect("restore a frame"),
        output
    );
}

/// A publisher of a count, bearing the capability that opens a stream of
/// the trait's own state and change.
struct Count(i64);

impl publishing_trait::Publishing for Count {
    type State = i64;
    type Change = i64;

    fn open(&self, input: i64) -> Stream<i64, i64> {
        Stream(vec![Frame::Opened(input), Frame::Changed(self.0)].into_iter())
    }
}

#[test]
fn a_capability_yields_a_stream_of_its_associated_types() {
    use publishing_trait::Publishing;
    let frames: Vec<Frame<i64, i64>> = Count(2).open(1).collect();
    assert_eq!(frames, vec![Frame::Opened(1), Frame::Changed(2)]);
    assert_ne!(
        Frame::<i64, i64>::Ended(Ending::Refused),
        Frame::Ended(Ending::Closed)
    );
}

#[test]
fn split_and_inline_vectors_share_datom_and_archive_values() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    let budget = || Budget {
        remaining: 1024,
        reader: ReaderBudget::try_from(1024).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let text = "[ ethos datom nexus ]";
    let inline = Potential::<vector_inline::Topics>::from(text)
        .actualize(&mut budget())
        .expect("inline vector datom reads");
    let split = Potential::<vector_split::Topics>::from(text)
        .actualize(&mut budget())
        .expect("split vector datom reads");
    assert_eq!(inline.0[1], vector_inline::Topic("datom".to_owned()));
    assert_eq!(inline.datomize(vec![]).protosize().textualize(), text);
    assert_eq!(split.datomize(vec![]).protosize().textualize(), text);

    type ArchiveError = rkyv::rancor::Error;
    let inline_bytes = rkyv::to_bytes::<ArchiveError>(&inline).expect("inline archives");
    let split_bytes = rkyv::to_bytes::<ArchiveError>(&split).expect("split archives");
    assert_eq!(&inline_bytes[..], &split_bytes[..]);
    assert_eq!(
        rkyv::from_bytes::<vector_inline::Topics, ArchiveError>(&split_bytes).unwrap(),
        inline,
    );
    assert_eq!(
        rkyv::from_bytes::<vector_split::Topics, ArchiveError>(&inline_bytes).unwrap(),
        split,
    );
}

#[test]
fn the_visions_map_round_trips_through_the_generated_crate_and_archives() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget, Textualizable};
    use std::collections::BTreeMap;
    let budget = || Budget {
        remaining: 1024,
        reader: ReaderBudget::try_from(1024).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let text = "⦃ build.42 deploy.43 ⦄";
    let locks = Potential::<map_locks::Locks>::from(text)
        .actualize(&mut budget())
        .expect("the vision's map reads");
    assert_eq!(
        locks.0,
        BTreeMap::from([
            (
                map_locks::LockName("deploy".to_owned()),
                map_locks::LockId(43)
            ),
            (
                map_locks::LockName("build".to_owned()),
                map_locks::LockId(42)
            ),
        ])
    );
    let protos = locks.clone().datomize(vec![]).protosize();
    assert_eq!(protos.compact(), text);
    let printed = protos.textualize();
    assert_eq!(printed, "⦃ build.42\n  deploy.43 ⦄");
    assert_eq!(
        Potential::<map_locks::Locks>::from(printed)
            .actualize(&mut budget())
            .expect("the canonical print reads back"),
        locks
    );

    type ArchiveError = rkyv::rancor::Error;
    let bytes = rkyv::to_bytes::<ArchiveError>(&locks).expect("a map archives");
    assert_eq!(
        rkyv::from_bytes::<map_locks::Locks, ArchiveError>(&bytes).expect("a map restores"),
        locks
    );
}

#[test]
fn maps_held_by_fields_are_keyed_by_a_string_or_a_chain_of_newtypes() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let budget = || Budget {
        remaining: 1024,
        reader: ReaderBudget::try_from(1024).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let text = "{ ⦃ a.1 b.2 ⦄ ⦃ ci.⦃ build.42 ⦄ ⦄ Some.⦃ x.3 ⦄ }";
    let services = Potential::<map_locks::Services>::from(text)
        .actualize(&mut budget())
        .expect("maps held by fields read");
    let site = map_locks::Site(map_locks::Host("a".to_owned()));
    assert_eq!(services.site_port_map[&site], map_locks::Port(1));
    assert_eq!(services.string_locks_map["ci"].0.len(), 1);
    assert_eq!(services.datomize(vec![]).protosize().compact(), text);

    let nested = "{ ⦃ trunk.{ ⦃ leaf.{ ⦃⦄ } ⦄ } ⦄ }";
    let branches = Potential::<map_locks::Branches>::from(nested)
        .actualize(&mut budget())
        .expect("a map holding its owner reads");
    assert_eq!(branches.host_branches_map.len(), 1);
    assert_eq!(
        branches.clone().datomize(vec![]).protosize().compact(),
        nested
    );
    type ArchiveError = rkyv::rancor::Error;
    let bytes = rkyv::to_bytes::<ArchiveError>(&branches).expect("a recursive map archives");
    assert_eq!(
        rkyv::from_bytes::<map_locks::Branches, ArchiveError>(&bytes).expect("it restores"),
        branches
    );
}

#[test]
fn an_open_enum_names_fixed_words_as_fixed_variants_and_others_as_added() {
    use datom_codec::{OpenEnum, OpenEnumMinting, OpenEnumRefusal};
    use role_domain::{Domain, Role};
    let system = Domain::named("System", ()).unwrap();
    assert_eq!(system, Domain::System);
    let heartbeat = Domain::named("heartbeat", ()).unwrap();
    assert!(matches!(heartbeat, Domain::Added(_)));
    assert_eq!(heartbeat.variant_name(), "heartbeat");
    let role = Role::named("Design", Domain::System).unwrap();
    assert_eq!(role, Role::Design(Domain::System));
    assert_eq!(role.carried(), &Domain::System);
    assert_eq!(
        Role::FIXED,
        ["Direction", "Design", "Code", "Audit", "Operation"]
    );
    assert_eq!(Domain::MINTING, OpenEnumMinting::Bare);
    assert_eq!(Role::MINTING, OpenEnumMinting::Unformed);
    // An open enum that carries a type mints no word.
    assert_eq!(
        Role::named("gather", heartbeat),
        Err(OpenEnumRefusal::CarriedMintHasNoForm("gather".to_owned()))
    );
    assert_eq!(Domain::named("", ()), Err(OpenEnumRefusal::Empty));
    assert_eq!(
        Domain::named("Heartbeat", ()),
        Err(OpenEnumRefusal::InitialNotLowercase("Heartbeat".to_owned()))
    );
    assert_eq!(
        Domain::named("flow-zero", ()),
        Err(OpenEnumRefusal::NotLetterOrDigit("flow-zero".to_owned()))
    );
}

#[test]
fn an_open_enum_admits_fixed_and_added_words_alone() {
    use datom_codec::{OpenEnum, OpenEnumRefusal, OpenEnumRegistering, OpenEnumVariants};
    use role_domain::{Domain, Role};
    let mut domains = OpenEnumVariants::<Domain>::default();
    let mut roles = OpenEnumVariants::<Role>::default();
    let heartbeat = Domain::named("heartbeat", ()).unwrap();
    assert_eq!(domains.admits(&Domain::System), Ok(()));
    assert_eq!(
        domains.admits(&heartbeat),
        Err(OpenEnumRefusal::NeverAdded("heartbeat".to_owned()))
    );
    domains.add("heartbeat").unwrap();
    assert_eq!(domains.admits(&heartbeat), Ok(()));
    assert_eq!(
        domains.add("System"),
        Err(OpenEnumRefusal::InitialNotLowercase("System".to_owned()))
    );
    assert_eq!(
        domains.add("heartbeat"),
        Err(OpenEnumRefusal::AlreadyAdded("heartbeat".to_owned()))
    );
    assert_eq!(
        domains.add("Heart"),
        Err(OpenEnumRefusal::InitialNotLowercase("Heart".to_owned()))
    );
    // A role carries a domain, so no word is minted into the roles.
    assert_eq!(
        roles.add("research"),
        Err(OpenEnumRefusal::CarriedMintHasNoForm("research".to_owned()))
    );
    let design = Role::named("Design", Domain::System).unwrap();
    assert_eq!(roles.admits(&design), Ok(()));
    let added: Vec<&str> = domains.added().iter().map(AsRef::as_ref).collect();
    assert_eq!(added, ["heartbeat"]);
    // A role's word is checked against the roles alone; its domain against the domains.
    assert_eq!(domains.admits(design.carried()), Ok(()));
}

#[test]
fn an_open_enum_round_trips_through_its_archive() {
    use datom_codec::{OpenEnum, OpenEnumRegistering, OpenEnumVariants};
    use role_domain::{Domain, Faculty, Model, Role};
    let faculty = Faculty {
        role: Role::named("Design", Domain::named("loom", ()).unwrap()).unwrap(),
        model: Model::Sol,
        domain_option: Some(Domain::System),
    };
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&faculty).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Faculty, rkyv::rancor::Error>(&archive).unwrap(),
        faculty
    );
    let mut domains = OpenEnumVariants::<Domain>::default();
    domains.add("loom").unwrap();
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&domains).unwrap();
    assert_eq!(
        rkyv::from_bytes::<OpenEnumVariants<Domain>, rkyv::rancor::Error>(&archive).unwrap(),
        domains
    );
}

#[test]
fn an_open_enum_is_read_and_written_as_a_variant() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    use role_domain::{Domain, Faculty, Model, Role};
    fn budget() -> Budget {
        Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 64,
        }
    }
    for text in [
        "{ Direction.System Opus None }",
        "{ Design.ethosOne Sol Some.criomOS2 }",
        "{ Direction.weaving Sol None }",
    ] {
        let faculty = Potential::<Faculty>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(faculty.datomize(vec![]).protosize().compact(), text);
    }
    let faculty = Potential::<Faculty>::from("{ Direction.System Opus None }")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(faculty.role, Role::Direction(Domain::System));
    assert_eq!(faculty.model, Model::Opus);
    for text in [
        "{ direction.System Opus None }",
        "{ Direction.Unknown Opus None }",
        "{ Direction Opus None }",
        "{ gather.System Sol Some.System }",
        "{ Gather.System Sol Some.System }",
        "{ Direction.System.Extra Opus None }",
        "{ Direction.System Opus Some.Flow_Zero }",
    ] {
        assert!(
            Potential::<Faculty>::from(text)
                .actualize(&mut budget())
                .is_err(),
            "{text} was read"
        );
    }
}

#[test]
fn a_minted_word_of_an_open_enum_that_carries_nothing_round_trips_bare() {
    use datom_codec::{Actualizing, Budget, Datomizable, OpenEnum, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    use role_domain::Domain;
    fn budget() -> Budget {
        Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 64,
        }
    }
    for text in ["weaving", "ethosOne", "criomOS2"] {
        let domain = Potential::<Domain>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert!(matches!(domain, Domain::Added(_)), "{text}");
        assert_eq!(domain.variant_name(), text);
        assert_eq!(domain.datomize(vec![]).protosize().compact(), text);
    }
    let fixed = Potential::<Domain>::from("System")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(fixed, Domain::System);
    assert_eq!(fixed.datomize(vec![]).protosize().compact(), "System");
    for text in ["Weaving", "weaving.System", "wea_ving"] {
        assert!(
            Potential::<Domain>::from(text)
                .actualize(&mut budget())
                .is_err(),
            "{text} was read"
        );
    }
}
