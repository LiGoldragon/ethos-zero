//! A Nexus is generated from all its root files at once: the Process root's
//! module holds each process's positions, what it takes, and the enums over
//! them, read from the roots it names.

use ethos_zero::{
    Actualizing, Assembling, Error, File, Module, Nexus, Potential, Problem, UnknownName_Data,
    Validating, Verifying,
};

/// The root files of a fixture Nexus, as the CLI reads them: each module named for its file.
fn fixture(name: &str) -> Nexus {
    let root = env!("CARGO_MANIFEST_DIR");
    let directory = format!("{root}/fixtures/nexus/{name}");
    let mut stems: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&directory).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(stem) = file.strip_suffix(".ethos") {
            stems.push(stem.to_owned());
        }
    }
    stems.sort();
    let mut modules = Vec::new();
    for stem in stems {
        let text = std::fs::read_to_string(format!("{directory}/{stem}.ethos")).unwrap();
        let file = match Potential::<File>::from(text).actualize() {
            Ok(file) => file,
            Err(error) => panic!("{name}/{stem} does not read: {error:?}"),
        };
        modules.push(Module { stem, file });
    }
    Nexus {
        modules,
        beside: vec![],
    }
}

/// A Nexus written in place: each module as its stem and its text.
fn nexus(modules: &[(&str, &str)]) -> Nexus {
    let mut read = Vec::new();
    for (stem, text) in modules {
        let file = match Potential::<File>::from(*text).actualize() {
            Ok(file) => file,
            Err(error) => panic!("{stem} does not read: {error:?}"),
        };
        read.push(Module {
            stem: (*stem).to_owned(),
            file,
        });
    }
    Nexus {
        modules: read,
        beside: vec![],
    }
}

/// What a Nexus is refused as: the place of the module, the path and the problem.
fn refused(nexus: &Nexus) -> (usize, Vec<i64>, Problem) {
    match nexus.verify() {
        Err(refusal) => match refusal.error {
            Error::Conceptual(data) => (refusal.module, data.integer_vector, data.problem),
            Error::Structural_Error(_) => panic!("a conceptual refusal is wanted"),
        },
        Ok(()) => panic!("the Nexus must be refused"),
    }
}

/// The module of a Nexus as it is generated.
fn generated(nexus: &Nexus, stem: &str) -> String {
    match nexus.assemble() {
        Ok(assembled) => {
            for module in assembled {
                if module.stem == stem {
                    return module.rust;
                }
            }
            panic!("no module {stem}")
        }
        Err(refusal) => panic!("the Nexus must generate: {refusal:?}"),
    }
}

/// A generated text with its whitespace gone, to be searched for a shape and not a layout.
fn squeezed(text: &str) -> String {
    let squeezed: String = text
        .chars()
        .filter(|glyph| !glyph.is_whitespace())
        .collect();
    // Where a list is broken across lines it ends in a comma.
    squeezed.replace(",>", ">").replace(",)", ")")
}

#[test]
fn every_module_of_a_nexus_is_generated_under_its_file_name() {
    let nexus = fixture("tally");
    let assembled = nexus.assemble().expect("the Tally Nexus generates");
    let stems: Vec<&str> = assembled
        .iter()
        .map(|module| module.stem.as_str())
        .collect();
    assert_eq!(stems, ["memory", "process", "signal"]);
}

#[test]
fn a_root_alone_generates_as_it_always_did() {
    let alone = Nexus {
        modules: vec![fixture("tally").modules.remove(2)],
        beside: vec![],
    };
    assert_eq!(alone.modules[0].stem, "signal");
    let rust = generated(&alone, "signal");
    assert!(rust.contains("pub enum Input"));
    assert!(alone.verify().is_ok());
}

#[test]
fn the_process_root_of_the_tally_nexus_generates_its_positions_and_its_enums() {
    let rust = squeezed(&generated(&fixture("tally"), "process"));
    // The things given that the module makes: an output over what it carries, and an output that carries nothing.
    assert!(rust.contains("pubstructSummed(pubsuper::signal::Total);"));
    assert!(rust.contains("pubstructOverflowed{}"));
    // A process born of a call holds its caller and the input; one born of a process, what its root writes.
    assert!(rust.contains(
        "pubstructSumProcess{pubcaller:process::Caller,pubinteger_vector:alloc::vec::Vec<i64>,}"
    ));
    assert!(rust.contains("pubstructAddendProcess{pubaddend:Addend,}"));
    // R2: where one kind of thing returns, what a process takes is that type, bare.
    assert!(rust.contains("pubtypeSumTaken=Adding;"));
    assert!(rust.contains(
        "pubtypeAddendTaken=core::result::Result<super::memory::Addition,process::Unremembered>;"
    ));
    assert!(rust.contains("pubenumTaken{Adding(Adding),Addition(core::result::Result<super::memory::Addition,process::Unremembered>),}"));
    // The enums over the processes; an output that carries nothing is a bare variant of Gift.
    assert!(rust.contains("pubenumProcess{Sum(SumProcess),Addend(AddendProcess),}"));
    assert!(rust.contains("pubenumOutcome{Sum(Summing),Addend(Adding),Unwound,}"));
    assert!(rust.contains(
        "pubenumGift{Addend(Addend),Summed(Summed),Overflowed,Add(super::memory::Add),}"
    ));
    // Each thing given says what returns for it.
    assert!(rust.contains("implprocess::GivableforAddend{typeReturned=Adding;}"));
    assert!(rust.contains(
        "implprocess::Givableforsuper::memory::Add{typeReturned=core::result::Result<super::memory::Addition,process::Unremembered>;}"
    ));
    assert!(rust.contains("implprocess::GivableforOverflowed{typeReturned=();}"));
    assert!(rust.contains(
        "implcore::convert::From<Overflowed>forGift{fnfrom(_:Overflowed)->Gift{Gift::Overflowed}}"
    ));
    assert!(rust.contains("implprocess::UnwindableforOutcome"));
}

#[test]
fn a_process_born_of_a_call_is_owned_by_the_signal_process_and_one_born_of_a_record_by_the_memory_process()
 {
    let rust = squeezed(&generated(&fixture("claude-harness"), "process"));
    assert!(rust.contains("Process::Watch(_)=>process::Owner::Memory,"));
    assert!(rust.contains(
        "Process::Report(_)|Process::Subscribe(_)|Process::Configure(_)|Process::Prepare(_)=>process::Owner::Signal,"
    ));
}

#[test]
fn a_record_of_an_imported_type_is_a_record_and_a_change_returns_its_answer_or_unremembered() {
    let rust = squeezed(&generated(&fixture("claude-harness"), "process"));
    // A record kept returns the standard Answer.
    assert!(
        rust.contains("implprocess::Givableforsuper::memory::Watch{typeReturned=process::Answer;}")
    );
    // A change returns the Result of its answer or Unremembered, as an emission returns the Result of its outcome or Unobserved.
    assert!(rust.contains(
        "implprocess::Givableforsuper::memory::Observe{typeReturned=core::result::Result<super::memory::Observation,process::Unremembered>;}"
    ));
    assert!(rust.contains(
        "implprocess::Givableforsuper::emission::Follow_Data{typeReturned=core::result::Result<super::emission::Following_Data,process::Unobserved>;}"
    ));
    // Where two kinds return to a process, its Taken is an enum of them, named for what each returns.
    assert!(rust.contains(
        "pubenumReportTaken{Answer(process::Answer),Observation(core::result::Result<super::memory::Observation,process::Unremembered>),}"
    ));
    // Where one kind returns, bare.
    assert!(rust.contains(
        "pubtypeSubscribeTaken=core::result::Result<super::memory::Recollection,process::Unremembered>;"
    ));
    assert!(rust.contains("pubtypeConfigureTaken=process::Answer;"));
    // A process born of a record holds the record's fields and what is configured into it.
    assert!(rust.contains(
        "pubstructWatchProcess{pubflow_id:flow::FlowId,pubfile_path:harness::FilePath,pubread_from:super::library::ReadFrom,pubrow_count:super::library::RowCount,}"
    ));
    assert!(rust.contains(
        "pubstructPrepareProcess{pubcaller:process::Caller,pubhook_client_option:core::option::Option<super::meta::HookClient>,pubhooks:super::meta::Hooks,}"
    ));
}

#[test]
fn the_process_enum_dispatches_each_begin_and_take_to_the_body_of_its_process() {
    let rust = squeezed(&generated(&fixture("claude-harness"), "process"));
    assert!(rust.contains(
        "Process::Report(report)=>{process::Processable::begin(report,giving).map(Outcome::Report)}"
    ));
    assert!(
        rust.contains("process::Processable::begin(subscribe,giving).map(|()|Outcome::Subscribe)")
    );
    // Where a process takes two kinds, the thing taken is handed over as the process's own Taken.
    assert!(rust.contains("(Process::Watch(watch),Taken::Following(carried))=>{process::Processable::take(watch,WatchTaken::Following(carried),giving).map(Outcome::Watch)}"));
    // Where it takes one kind, as that kind, bare.
    assert!(rust.contains("(Process::Configure(configure),Taken::Answer(carried))=>{process::Processable::take(configure,carried,giving).map(Outcome::Configure)}"));
    // A thing taken that no process takes is let go.
    assert!(rust.contains("_=>core::option::Option::None,"));
}

#[test]
fn a_name_imported_from_a_sibling_is_written_from_the_module_beside() {
    let tally = fixture("tally");
    let memory = squeezed(&generated(&tally, "memory"));
    assert!(memory.contains("pubstructTally{pubtotal:super::signal::Total,"));
    assert!(memory.contains("Added(super::signal::Total)"));
    // A name the sibling's root generates, its Input, is one it gives.
    let input = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "library",
            "Library [ signal:[ Input Output ] ] [ Exchange.{ Input Output } ] [] []",
        ),
    ]);
    assert!(squeezed(&generated(&input, "library")).contains(
        "pubstructExchange{pubinput:super::signal::Input,puboutput:super::signal::Output,}"
    ));
}

#[test]
fn a_sibling_named_where_the_type_is_used_is_resolved_too() {
    let signal = ("signal", "Signal [] [ Ask ] [ Told ] [ Total.Integer ]");
    let used = nexus(&[
        signal,
        (
            "library",
            "Library [] [ Topic:signal:Total Holder.{ signal:Total String } ] [] []",
        ),
    ]);
    let rust = squeezed(&generated(&used, "library"));
    assert!(rust.contains("pubstructTopic(pubsuper::signal::Total);"));
    assert!(rust.contains("pubstructHolder{pubtotal:super::signal::Total,"));
    let unknown = nexus(&[
        signal,
        (
            "library",
            "Library [] [ Holder.{ signal:Sum String } ] [] []",
        ),
    ]);
    let (module, path, problem) = refused(&unknown);
    assert_eq!((module, path), (1, vec![1, 1, 0, 1, 0, 1]));
    assert_eq!(
        problem,
        Problem::UnknownName(UnknownName_Data {
            first_string: "signal".to_owned(),
            second_string: "Sum".to_owned(),
        })
    );
}

#[test]
fn an_import_from_no_file_beside_is_an_unknown_namespace() {
    let unknown = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "process",
            "Process [ signal:[ Ask Told ] other:[ Seen ] ] [ Ask.{ [] [ Told ] } ] []",
        ),
    ]);
    let (module, path, problem) = refused(&unknown);
    assert_eq!((module, path), (1, vec![1, 0, 1, 0]));
    assert_eq!(problem, Problem::UnknownNamespace("other".to_owned()));
}

#[test]
fn a_name_the_sibling_does_not_have_is_an_unknown_name() {
    let unknown = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "process",
            "Process [ signal:[ Ask Told Textualisable ] ] [ Ask.{ [] [ Told ] } ] []",
        ),
    ]);
    let (module, path, problem) = refused(&unknown);
    assert_eq!((module, path), (1, vec![1, 0, 0, 1, 2]));
    assert_eq!(
        problem,
        Problem::UnknownName(UnknownName_Data {
            first_string: "signal".to_owned(),
            second_string: "Textualisable".to_owned(),
        })
    );
}

#[test]
fn an_emission_provides_emitted_but_only_provides_emittable_if_declared() {
    let imports = (
        "reader",
        "Library [ emission:[ Emitted Emittable ] ] [] [] []",
    );
    let unknown = nexus(&[("emission", "Emission [] [ Go ] [ Done ] []"), imports]);
    let (module, path, problem) = refused(&unknown);
    assert_eq!((module, path), (1, vec![1, 0, 0, 1, 1]));
    assert_eq!(
        problem,
        Problem::UnknownName(UnknownName_Data {
            first_string: "emission".to_owned(),
            second_string: "Emittable".to_owned(),
        })
    );

    let declared = nexus(&[
        ("emission", "Emission [] [ Emittable ] [ Done ] []"),
        imports,
    ]);
    let rust = squeezed(&generated(&declared, "emission"));
    assert!(rust.contains("pubstructEmittable{}"), "{rust}");
    assert!(!rust.contains("traitEmittable"), "{rust}");
}

#[test]
fn an_import_of_two_words_is_refused_even_read_alone() {
    let source = "Process [ tally:signal:[ Ask ] ] [] []";
    let chained = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        ("process", source),
    ]);
    let (module, path, problem) = refused(&chained);
    assert_eq!((module, path), (1, vec![1, 0, 0, 0]));
    assert_eq!(
        problem,
        Problem::UnknownNamespace("tally:signal".to_owned())
    );
    // Read from text alone, with no file beside it, the refusal is the same.
    let file = Potential::<File>::from(source).actualize().unwrap();
    match file.validate() {
        Err(Error::Conceptual(data)) => {
            assert_eq!(data.integer_vector, vec![1, 0, 0, 0]);
            assert_eq!(
                data.problem,
                Problem::UnknownNamespace("tally:signal".to_owned())
            );
        }
        other => panic!("two words are refused: {other:?}"),
    }
    // A sibling of one word read alone is left unresolved.
    let alone = Potential::<File>::from("Process [ other:[ Seen ] ] [] []")
        .actualize()
        .unwrap();
    assert!(alone.validate().is_ok());
}

#[test]
fn what_a_process_names_from_a_crate_is_not_the_nexus_to_give() {
    let foreign = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "process",
            "Process [ signal:[ Ask Told ] :other:signal:[ Seen ] ] [ Ask.{ [] [ Told Seen ] } ] []",
        ),
    ]);
    let (module, path, problem) = refused(&foreign);
    assert_eq!((module, path), (1, vec![1, 1, 0, 1, 1, 1]));
    assert_eq!(problem, Problem::Ungivable("Seen".to_owned()));
}

#[test]
fn a_process_is_born_of_an_input_or_a_record_or_a_process_that_gives_it() {
    let unborn = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "process",
            "Process [ signal:[ Ask Told ] ] [ Told.{ [] [] } ] []",
        ),
    ]);
    let (_, path, problem) = refused(&unborn);
    assert_eq!(path, vec![1, 1, 0, 0]);
    assert_eq!(problem, Problem::Unborn("Told".to_owned()));
}

#[test]
fn what_cannot_leave_a_process_is_ungivable() {
    let ungivable = nexus(&[
        ("signal", "Signal [] [ Ask Tell ] [ Told Said ] []"),
        (
            "process",
            "Process [ signal:[ Ask Tell Told ] ] [ Ask.{ [] [ Tell Told ] } ] []",
        ),
    ]);
    let (_, path, problem) = refused(&ungivable);
    assert_eq!(path, vec![1, 1, 0, 1, 1, 0]);
    assert_eq!(problem, Problem::Ungivable("Tell".to_owned()));
}

#[test]
fn a_change_is_answered_by_the_answer_of_its_place() {
    let unpaired = nexus(&[(
        "memory",
        "Matrix [] [] [ Add.Integer Take.Integer ] [ Added.Integer ] []",
    )]);
    let (module, path, problem) = refused(&unpaired);
    assert_eq!((module, path), (0, vec![1, 2, 1]));
    assert_eq!(problem, Problem::Unpaired("Take".to_owned()));
}

#[test]
fn two_kinds_of_return_under_one_name_are_refused() {
    // A record returns Answer, and so does a change whose answer is the Answer: two types under one name.
    let twice = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        (
            "memory",
            "Matrix [ :process:[ Answer ] ] [ Note.Integer ] [ Add.Integer ] [ Answer ] []",
        ),
        (
            "process",
            "Process [ signal:[ Ask ] memory:[ Note Add ] ] [ Ask.{ [] [ Note Add ] } ] []",
        ),
    ]);
    let (module, path, problem) = refused(&twice);
    assert_eq!((module, path), (2, vec![1, 1, 0, 1, 1, 1]));
    assert_eq!(problem, Problem::Collision("Answer".to_owned()));
}

#[test]
fn two_roots_of_one_name_are_refused() {
    let twice = nexus(&[
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
        ("signal", "Signal [] [ Ask ] [ Told ] []"),
    ]);
    let (module, _, problem) = refused(&twice);
    assert_eq!(module, 1);
    assert_eq!(problem, Problem::Collision("signal".to_owned()));
}

#[test]
fn the_committed_modules_are_what_the_nexus_generates() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["tally", "claude-harness", "keyed-locks"] {
        let nexus = fixture(name);
        for module in nexus.assemble().expect("the fixture Nexus generates") {
            let committed = std::fs::read_to_string(format!(
                "{root}/tests/generated/nexus/{name}/{}.rs",
                module.stem
            ))
            .unwrap_or_else(|_| panic!("{name}/{} is not committed", module.stem));
            assert_eq!(
                module.rust, committed,
                "tests/generated/nexus/{name}/{}.rs is stale; regenerate from fixtures/nexus/{name}",
                module.stem
            );
        }
    }
}

/// A Nexus whose Signal gives a record and an enum declared in place, and an output
/// named for a declared type. Its Matrix and Process use them as types.
fn imported_payloads() -> Nexus {
    nexus(&[
        (
            "signal",
            "Signal [] [ Ask ] [ Changed.{ Integer Integer } Marked.[ Seen Unseen ] Plain ] [ Plain.{ Integer } ]",
        ),
        (
            "memory",
            "Matrix [ signal:[ Changed Noted.Marked Plain ] ] [ Held.{ Changed ⟦ Changed ⟧ Option<Changed> Noted Plain } Latest.Changed ] [] [] []",
        ),
        (
            "process",
            "Process [ signal:[ Ask Changed ] memory:[ Held ] ] [ Ask.{ [ Changed ] [ Changed ] } Held.{ [] [ Changed ] } ] []",
        ),
    ])
}

#[test]
fn an_imported_name_that_declares_its_payload_in_place_is_written_as_the_payload_everywhere() {
    let rust = squeezed(&generated(&imported_payloads(), "memory"));
    // A field, a vector and an option each write the payload's derived name.
    assert!(rust.contains(
        "pubstructHeld{pubchanged:super::signal::Changed_Data,pubchanged_vector:alloc::vec::Vec<super::signal::Changed_Data>,pubchanged_option:core::option::Option<super::signal::Changed_Data>,"
    ));
    // A newtype too.
    assert!(rust.contains("pubstructLatest(pubsuper::signal::Changed_Data);"));
    // An aliased enum keeps the authored field name, and a declared type keeps its Rust name.
    assert!(rust.contains("pubnoted:super::signal::Marked_Data,pubplain:super::signal::Plain,"));
    assert!(!rust.contains("super::signal::Changed,"));
    assert!(!rust.contains("super::signal::Changed>"));
}

#[test]
fn a_record_held_from_the_process_root_writes_the_payload_its_name_resolved_to() {
    let rust = squeezed(&generated(&imported_payloads(), "process"));
    assert!(rust.contains("pubstructHeldProcess{pubchanged:super::signal::Changed_Data,"));
    assert!(rust.contains(
        "pubstructAskProcess{pubcaller:process::Caller,pubchanged:super::signal::Changed_Data,"
    ));
    assert!(rust.contains("Changed(super::signal::Changed_Data)"));
    assert!(!rust.contains("super::signal::Changed,"));
}

#[test]
fn a_nexus_holds_several_libraries_one_importing_a_name_of_another_as_a_sibling() {
    let several = nexus(&[
        ("shapes", "Library [] [ Width.Integer ] [] []"),
        (
            "measures",
            "Library [ shapes:[ Width ] ] [ Frame.{ Width } ] [] []",
        ),
    ]);
    assert!(several.verify().is_ok());
    assert!(squeezed(&generated(&several, "shapes")).contains("pubstructWidth"));
    assert!(
        squeezed(&generated(&several, "measures"))
            .contains("pubstructFrame{pubwidth:super::shapes::Width,}")
    );
}

#[test]
fn a_string_newtype_bears_keying_where_its_own_library_declares_no_map() {
    let keyed = fixture("keyed-locks");
    let keys = squeezed(&generated(&keyed, "keys"));
    // The producer declares no map; its word newtype is a complete key for a
    // map another crate declares.
    assert!(keys.contains("#[rkyv(derive(PartialEq,Eq,PartialOrd,Ord))]"));
    assert!(keys.contains("impldatom_codec::KeyingforLockName"));
    assert!(
        squeezed(&generated(&keyed, "locks")).contains(
            "pubstructLocks(puballoc::collections::BTreeMap<super::keys::LockName,i64>);"
        )
    );
}

#[test]
fn a_word_newtype_chain_bears_keying_whether_or_not_a_map_keys_by_it() {
    let rust = squeezed(&generated(
        &nexus(&[(
            "words",
            "Library [] [ Word.String Alias.Word Count.Integer ] [] []",
        )]),
        "words",
    ));
    for expected in [
        "impldatom_codec::KeyingforWord",
        "impldatom_codec::KeyingforAlias",
    ] {
        assert!(rust.contains(expected), "{expected} in {rust}");
    }
    assert!(!rust.contains("KeyingforCount"), "{rust}");
}

#[test]
fn an_opaque_import_newtype_bears_keying_only_where_a_map_keys_by_it() {
    let unused = squeezed(&generated(
        &nexus(&[("opaque", "Library [ :external:Key ] [ Local.Key ] [] []")]),
        "opaque",
    ));
    assert!(!unused.contains("Keying"), "{unused}");
    let keyed = squeezed(&generated(
        &nexus(&[(
            "opaque",
            "Library [ :external:Key ] [ Local.Key Held.⦃ Local Integer ⦄ ] [] []",
        )]),
        "opaque",
    ));
    assert!(keyed.contains("impldatom_codec::KeyingforLocal"), "{keyed}");
    // `Keying` is `Ord`: the wrapper derives the native orderings with it, and
    // nothing more of the scalar kind (no `Copy`).
    assert!(
        keyed.contains("#[derive(rkyv::Archive,rkyv::Serialize,rkyv::Deserialize,Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]"),
        "{keyed}"
    );
    assert!(!keyed.contains("Copy"), "{keyed}");
    assert!(!unused.contains("Ord"), "{unused}");
}

#[test]
fn an_opaque_import_newtype_bears_keying_where_only_a_trait_capability_keys_by_it() {
    let keyed = fixture("keyed-locks");
    let lookup = squeezed(&generated(&keyed, "lookup"));
    assert!(lookup.contains("impldatom_codec::KeyingforTag"), "{lookup}");
    assert!(
        lookup.contains("PartialEq,Eq,PartialOrd,Ord,Hash)]"),
        "{lookup}"
    );
    assert!(
        lookup.contains("fnlist(&self)->alloc::collections::BTreeMap<Tag,i64>;"),
        "{lookup}"
    );
    // The input of a capability and the type of an associated constant count the
    // same; a map nowhere in the file leaves the wrapper unkeyed.
    for (source, wrapper) in [
        (
            "Library [ :external:Key ] [ Local.Key ] [ Fill.[ put!{ [ ⦃ Local Integer ⦄ ] [] } ] ] []",
            "Local",
        ),
        (
            "Library [ :external:Key ] [ Local.Key ] [ Fill.{ [] [] [ HELD.⦃ Local Integer ⦄ ] [] } ] []",
            "Local",
        ),
    ] {
        let rust = squeezed(&generated(&nexus(&[("opaque", source)]), "opaque"));
        assert!(
            rust.contains(&format!("impldatom_codec::Keyingfor{wrapper}")),
            "{rust}"
        );
    }
}

#[test]
fn two_libraries_declaring_one_name_both_generate() {
    let twice = nexus(&[
        ("first", "Library [] [ Width.Integer ] [] []"),
        ("second", "Library [] [ Width.Integer ] [] []"),
    ]);
    assert!(twice.verify().is_ok());
    assert!(squeezed(&generated(&twice, "first")).contains("pubstructWidth"));
    assert!(squeezed(&generated(&twice, "second")).contains("pubstructWidth"));
}

#[test]
fn a_second_process_root_is_still_refused() {
    let process = "Process [] [] []";
    let twice = nexus(&[("first", process), ("second", process)]);
    let (module, _, problem) = refused(&twice);
    assert_eq!(module, 1);
    assert_eq!(problem, Problem::Collision("second".to_owned()));
}
