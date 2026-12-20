use ethos_zero::{
    Actualizing, Assembled, Assembling, DigestBinding, Error, File, Generating, Locating, Module,
    Nexus, Potential, Printable, Problem, Source, Validating, Verifying,
};

fn file(source: &str) -> File {
    Potential::<File>::from(source)
        .actualize()
        .expect("valid fixture")
}

fn module(stem: &str, source: &str) -> Module {
    Module {
        stem: stem.to_owned(),
        file: file(source),
    }
}

fn nexus(modules: &[(&str, &str)]) -> Nexus {
    Nexus {
        modules: modules
            .iter()
            .map(|(stem, source)| module(stem, source))
            .collect(),
        beside: Vec::new(),
    }
}

fn source(source: &str) -> Source {
    Source::try_from(source).expect("valid namespace fixture")
}

fn assembled<'a>(modules: &'a [Assembled], stem: &str) -> &'a Assembled {
    modules
        .iter()
        .find(|module| module.stem == stem)
        .expect("assembled fixture module")
}

/// The digest a generated type bears, squeezed of whitespace: the constant
/// expression of its `Contracted` impl.
fn borne(rust: &str, name: &str) -> String {
    let squeezed: String = rust.chars().filter(|c| !c.is_whitespace()).collect();
    let marker = format!("::signal::Contractedfor{name}{{");
    let (_, after) = squeezed
        .split_once(&marker)
        .unwrap_or_else(|| panic!("{name} bears no digest in {rust}"));
    let (_, expression) = after
        .split_once("::signal::ContractDigest=")
        .expect("a digest constant");
    let end = expression.find(";}").expect("a complete digest constant");
    expression[..end]
        .replace(",]", "]")
        .replace(",)", ")")
        .replace(",>", ">")
}

/// The greeting a Signal's `Input` bears apart, squeezed of whitespace.
fn greeting(rust: &str) -> String {
    let squeezed: String = rust.chars().filter(|c| !c.is_whitespace()).collect();
    let (_, after) = squeezed
        .split_once("impl::signal::GreetingforInput{")
        .unwrap_or_else(|| panic!("no greeting in {rust}"));
    let (_, expression) = after
        .split_once("::signal::ContractDigest=")
        .expect("a greeting constant");
    let end = expression.find(";}").expect("a complete greeting constant");
    expression[..end].replace(",]", "]").replace(",)", ")")
}

fn generated(source: &str) -> String {
    file(source).generate().expect("valid projection").rust
}

fn reference(path: &str) -> String {
    format!("<{path}as::signal::Contracted>::CONTRACT_DIGEST")
}

#[test]
fn each_type_bears_its_digest_composed_with_each_type_it_names_in_order() {
    let rust = generated(
        "Library [ :other:Thing ] [ LockId.Integer Lock.{ LockId Thing ⟦ String ⟧ :more:Kind } ]",
    );
    assert!(borne(&rust, "LockId").ends_with("&[])"), "{rust}");
    let lock = borne(&rust, "Lock");
    let named = [
        reference("LockId"),
        reference("::other::Thing"),
        reference("::more::Kind"),
    ];
    let mut at = 0;
    for name in &named {
        let found = lock[at..]
            .find(name.as_str())
            .unwrap_or_else(|| panic!("{name} after {at} in {lock}"));
        at += found + name.len();
    }
    // A built-in stands in the print alone, and no file digest is left.
    assert!(!lock.contains("String"), "{lock}");
    assert!(!rust.contains("pub const DIGEST"), "{rust}");
}

#[test]
fn a_type_already_entered_is_named_not_entered_again() {
    let rust = generated("Library [] [ Tree.{ String ⟦ Tree ⟧ } ]");
    let tree = borne(&rust, "Tree");
    assert!(!tree.contains("<Tree"), "{tree}");
    assert_eq!(
        tree.matches("::signal::ContractDigest(").count(),
        2,
        "{tree}"
    );
    // Two types that name each other are each entered in the other's digest.
    let rust = generated("Library [] [ A.{ Option<B> } B.{ ⟦ A ⟧ } ]");
    let (a, b) = (borne(&rust, "A"), borne(&rust, "B"));
    assert!(!a.contains("<B") && !a.contains("<A"), "{a}");
    assert!(!b.contains("<A") && !b.contains("<B"), "{b}");
    assert_ne!(a, b);
    // A type reached from outside a cycle reaches it by the digest it bears.
    let rust = generated("Library [] [ A.{ Option<B> } B.{ ⟦ A ⟧ } Outside.{ A } ]");
    assert_eq!(borne(&rust, "Outside").matches(&reference("A")).count(), 1);
}

#[test]
fn a_signals_greeting_is_the_digest_of_its_input_and_its_output() {
    let signal = |git: &str| {
        generated(&format!(
            "Signal [] [ Track.{{ Repository Reference }} ] [ Tracked.Revision Unresolved.Integer ] [ Git.{git} Repository.String Reference.String Revision.String ]"
        ))
    };
    let rust = signal("String");
    // Input bears its own digest, as every type does, and the greeting is
    // the Signal's alone, borne apart.
    let input = borne(&rust, "Input");
    assert!(!input.contains("Output"), "{input}");
    assert!(input.contains(&reference("Repository")), "{input}");
    let output = borne(&rust, "Output");
    assert!(output.contains(&reference("Revision")), "{output}");
    assert!(!output.contains("Input"), "{output}");
    assert_eq!(
        greeting(&rust),
        format!(
            "::signal::Handshake::composed({}, &[{}])",
            reference("Input"),
            reference("Output")
        )
        .replace(' ', "")
    );
    assert!(!rust.contains("GreetingforOutput") && !rust.contains("Greeting for Output"));
    // Git is reached by neither, so changing it moves no greeting.
    let changed = signal("Integer");
    assert_eq!(borne(&changed, "Input"), input);
    assert_eq!(borne(&changed, "Output"), output);
    assert_ne!(borne(&changed, "Git"), borne(&rust, "Git"));
}

#[test]
fn a_type_of_a_layer_below_signal_bears_no_digest_and_its_name_stands_for_it() {
    for (layer, source) in [
        ("protos", "Library [] [ Failure.{ :protos:Error String } ]"),
        (
            "datom_codec",
            "Library [] [ Failure.{ :datom_codec:Error String } ]",
        ),
    ] {
        let rust = generated(source);
        let failure = borne(&rust, "Failure");
        assert!(failure.ends_with("&[])"), "{failure}");
        assert!(!failure.contains(layer), "{failure}");
    }
    // Its name is in the print, so another name is another digest.
    assert_ne!(
        borne(
            &generated("Library [] [ Failure.{ :protos:Error String } ]"),
            "Failure"
        ),
        borne(
            &generated("Library [] [ Failure.{ :datom_codec:Error String } ]"),
            "Failure"
        )
    );
}

#[test]
fn a_type_naming_input_takes_in_inputs_digest_and_never_the_greeting() {
    let roots = nexus(&[
        (
            "signal",
            "Signal [] [ Wrap.Nest ] [ Wrapped ] [ Nest.{ ⟦ Input ⟧ } ]",
        ),
        ("held", "Library [ signal:[ Input ] ] [ Held.{ Input } ]"),
    ])
    .assemble()
    .expect("the pair assembles");
    let held = borne(&assembled(&roots, "held").rust, "Held");
    assert!(held.contains(&reference("super::signal::Input")), "{held}");
    assert!(
        !held.contains("Greeting") && !held.contains("Output"),
        "{held}"
    );
    // Inside Input, Nest names Input, which is already entered: named.
    let signal = &assembled(&roots, "signal").rust;
    let input = borne(signal, "Input");
    assert!(!input.contains("<Input"), "{input}");
    // Flow's Invocation, of a crate apart, takes in Input's own digest.
    let rust = generated("Library [ :signal_flow:[ Input ] ] [ Invocation.{ String Input } ]");
    assert!(
        borne(&rust, "Invocation").contains(&reference("::signal_flow::Input")),
        "{rust}"
    );
}

#[test]
fn a_type_brought_in_from_a_sibling_bears_its_own_digest() {
    let roots = nexus(&[
        (
            "signal",
            "Signal [] [ Track.Repository ] [ Tracked ] [ Git.String Repository.String ]",
        ),
        (
            "meta",
            "Signal [ signal:[ Git ] ] [ Configure.Git ] [ Configured.Git ]",
        ),
    ])
    .assemble()
    .expect("the pair assembles");
    let meta = &assembled(&roots, "meta").rust;
    assert!(
        borne(meta, "Input").contains(&reference("super::signal::Git")),
        "{meta}"
    );
    assert!(!assembled(&roots, "signal").rust.contains("Configure"));
}

#[test]
fn types_that_reach_each_other_across_two_files_are_refused_when_read_together() {
    let alpha = "Library [ beta:[ B ] ] [ A.{ Option<B> } ]";
    let beta = "Library [ alpha:[ A ] ] [ B.{ ⟦ A ⟧ } ]";
    for (order, first) in [
        ([("alpha", alpha), ("beta", beta)], "A"),
        ([("beta", beta), ("alpha", alpha)], "B"),
    ] {
        let refusal = match nexus(&order).assemble() {
            Ok(_) => panic!("a cycle across two files assembles"),
            Err(refusal) => refusal,
        };
        assert_eq!(refusal.module, 0);
        let Error::Conceptual(conceptual) = refusal.error else {
            panic!("a conceptual refusal");
        };
        assert_eq!(conceptual.problem, Problem::Cycle(first.to_owned()));
        assert_eq!(conceptual.integer_vector, vec![1, 1, 0, 0]);
        // Verify, which writes nothing, reads them together and refuses too.
        assert!(nexus(&order).verify().is_err());
    }
    // A cycle through a Signal's implied Input is refused at the input that
    // names across, by its own name, not at the file's head.
    let signal = "Signal [ beta:[ Beta ] ] [ Ask.Beta ] [ Told ]";
    let beta = "Library [ signal:[ Input ] ] [ Beta.{ Option<Input> } ]";
    for (order, first) in [
        ([("signal", signal), ("beta", beta)], "Ask"),
        ([("beta", beta), ("signal", signal)], "Beta"),
    ] {
        let refusal = match nexus(&order).assemble() {
            Ok(_) => panic!("a cycle through Input across two files assembles"),
            Err(refusal) => refusal,
        };
        assert_eq!(refusal.module, 0);
        let Error::Conceptual(conceptual) = refusal.error else {
            panic!("a conceptual refusal");
        };
        assert_eq!(conceptual.problem, Problem::Cycle(first.to_owned()));
        assert_eq!(conceptual.integer_vector, vec![1, 1, 0, 0]);
    }
    // In one file, the cycle is seen whole and closed.
    let one = "Library [] [ A.{ Option<B> } B.{ ⟦ A ⟧ } ]";
    nexus(&[("alpha", one)])
        .assemble()
        .expect("a cycle in one file assembles");
    // Two files that import each other without a cycle of types are read.
    nexus(&[
        ("alpha", "Library [ beta:[ B ] ] [ A.{ B } C.Integer ]"),
        ("beta", "Library [ alpha:[ C ] ] [ B.{ C } ]"),
    ])
    .assemble()
    .expect("imports both ways without a cycle of types assemble");
}

#[test]
fn a_cycle_through_a_handwritten_application_is_refused_at_that_reference() {
    for (text, head, token) in [
        (
            "Library [ :crate:handwritten:[ Kept ] ] [ Chain.{ Option<Kept<Chain>> Tally } Tally.Integer ]",
            "Kept",
            "Kept<",
        ),
        (
            "Library [ :external:[ Wrapped.Kept ] ] [ A.{ Option<Wrapped<B>> } B.{ ⟦ A ⟧ } ]",
            "Wrapped",
            "Wrapped<",
        ),
        (
            "Signal [ :crate:handwritten:[ Kept ] ] [ First.Result<String String> Ask.⟦ Kept<Input> ⟧ ] [ FirstDone Told ]",
            "Kept",
            "Kept<",
        ),
        (
            "Library [] [ A.{ Option<:external:Kept<Self>> } ]",
            "Kept",
            ":external:Kept<",
        ),
    ] {
        let potential = Potential::<File>::from(text);
        let file = file(text);
        let error = file
            .generate()
            .expect_err("a handwritten head enters its argument");
        assert_eq!(file.validate().unwrap_err(), error, "{text}");
        let location = potential.locate(&error);
        let Error::Conceptual(conceptual) = error else {
            panic!("expected a conceptual refusal");
        };
        assert_eq!(conceptual.problem, Problem::Cycle(head.to_owned()));
        assert_eq!(
            (location.line.0, location.column.0),
            (
                1,
                text[..text.find(token).unwrap()].chars().count() as i64 + 1
            ),
            "{text}",
        );
    }
}

#[test]
fn a_handwritten_head_cannot_enter_an_argument_that_reaches_its_namer() {
    let source = "Library\n[ :crate:handwritten:[ Kept ] ]\n[ A.{ Kept<B> } B.{ Option<A> } ]\n";
    let error = file(source)
        .validate()
        .expect_err("B reaches A through Option");
    let location = Potential::<File>::from(source).locate(&error);
    let Error::Conceptual(data) = error else {
        panic!("expected a conceptual refusal");
    };
    assert_eq!(data.problem, Problem::Cycle("Kept".into()));
    assert_eq!(data.integer_vector, [1, 1, 0, 1, 0]);
    assert_eq!((location.line.0, location.column.0), (3, 7));
}

#[test]
fn a_handwritten_head_refuses_below_signal_paths_at_the_argument() {
    for (source, at, name) in [
        (
            "Library [ :crate:handwritten:[ Kept ] ] [ A.{ Kept<:protos:Error> } ]",
            ":protos:Error",
            "Error",
        ),
        (
            "Library [ :crate:handwritten:[ Kept ] ] [ A.{ Kept<:protos:Integer> } ]",
            ":protos:Integer",
            "Integer",
        ),
        (
            "Library [ :crate:handwritten:[ Kept ] :datom_codec:[ Lower.Error ] ]
             [ A.{ Kept<⦃ String Option<Lower> ⦄> } ]",
            "Lower",
            "Lower",
        ),
        (
            "Library [ :nexus:[ Kept ] ] [ A.{ Kept<Kept<:core:option:Option<Integer>>> } ]",
            ":core:option:Option",
            "Option",
        ),
    ] {
        let potential = Potential::<File>::from(source);
        let file = potential.actualize().expect("valid fixture syntax");
        let error = file.generate().expect_err("a below-Signal argument");
        assert_eq!(file.validate().unwrap_err(), error, "{source}");
        let location = potential.locate(&error);
        let offset = source.rfind(at).expect("argument in fixture");
        let before = &source[..offset];
        assert_eq!(location.line.0, before.lines().count() as i64, "{source}");
        assert_eq!(
            location.column.0,
            before.rsplit('\n').next().unwrap().chars().count() as i64 + 1,
            "{source}",
        );
        let Error::Conceptual(data) = error else {
            panic!("expected a conceptual refusal");
        };
        assert_eq!(
            data.problem,
            Problem::Placement(name.to_owned()),
            "{source}"
        );
    }
}

#[test]
fn a_named_argument_supplies_its_digest_without_reopening_its_declaration() {
    let rust = generated(
        "Library [ :crate:handwritten:[ Kept ] ]
         [ A.{ Kept<Leaf> } Leaf.:protos:Error Bare.{ Kept<Integer> } ]",
    );
    let named = borne(&rust, "A");
    in_order(&named, &[reference("crate::handwritten::Kept<Leaf>")]);
    assert_eq!(named.matches("CONTRACT_DIGEST").count(), 1, "{named}");
    let bare = borne(&rust, "Bare");
    in_order(&bare, &[reference("crate::handwritten::Kept<i64>")]);
    assert_eq!(bare.matches("CONTRACT_DIGEST").count(), 1, "{bare}");
    assert!(borne(&rust, "Leaf").ends_with("&[])"), "{rust}");
}

#[test]
fn ordinary_recursion_does_not_taint_an_unrelated_handwritten_application() {
    let rust = generated(
        "Library [ :crate:handwritten:[ Kept ] ] [ A.{ Kept<Leaf> Option<A> } Leaf.Integer ]",
    );
    let digest = borne(&rust, "A");
    in_order(&digest, &[reference("crate::handwritten::Kept<Leaf>")]);
    assert_eq!(digest.matches("CONTRACT_DIGEST").count(), 1, "{digest}");
}

#[test]
fn handwritten_names_are_listed_once_each_and_bear_their_digest_by_hand() {
    let roots = nexus(&[
        (
            "consumer",
            "Library [ :crate:placement:Missing ]
             [ Alias.:crate:placement:Missing
               Qualified.:crate:placement:deeper:Absent
               Repeated.Option<:crate:placement:Missing>
               Present.:crate:placement:Generated ]",
        ),
        ("placement", "Library [] [ Generated.String ]"),
    ])
    .assemble()
    .expect("missing Ethos declarations are reports, not refusals");
    let consumer = assembled(&roots, "consumer");
    let handwritten: Vec<(&str, &str)> = consumer
        .handwritten
        .iter()
        .map(|item| (item.namespace.as_str(), item.name.as_str()))
        .collect();
    assert_eq!(
        handwritten,
        [
            (":crate:placement", "Missing"),
            (":crate:placement:deeper", "Absent"),
        ]
    );
    // A type written by hand bears its digest by hand, of this crate as of
    // another: it is reached by the digest it bears, and does not build where
    // it bears none.
    assert!(borne(&consumer.rust, "Alias").contains(&reference("crate::placement::Missing")));
    assert!(
        borne(&consumer.rust, "Qualified").contains(&reference("crate::placement::deeper::Absent"))
    );
    assert!(borne(&consumer.rust, "Present").contains(&reference("crate::placement::Generated")));
}

/// The digests an expression takes in, in the order given, each after the one
/// before it.
fn in_order(expression: &str, names: &[String]) {
    let mut at = 0;
    for name in names {
        let found = expression[at..]
            .find(name.as_str())
            .unwrap_or_else(|| panic!("{name} after {at} in {expression}"));
        at += found + name.len();
    }
}

#[test]
fn an_applied_handwritten_head_gives_one_digest_with_its_arguments_inside() {
    // The probe of hoa5's finding 1: a head of another crate, applied.
    let rust = generated(
        "Matrix [ :nexus:[ ConfigurationState ] ]
         [ Metadata.ConfigurationState<Settings>
           Other.{ ConfigurationState<Settings> String } ]
         [] [] [ Settings.Option<Count> Count.Integer ]",
    );
    let head = reference("::nexus::ConfigurationState<Settings>");
    for name in ["Metadata", "Other"] {
        let borne = borne(&rust, name);
        in_order(&borne, std::slice::from_ref(&head));
        assert_eq!(borne.matches("CONTRACT_DIGEST").count(), 1, "{borne}");
    }
    // A head built in stands in the print alone.
    let settings = borne(&rust, "Settings");
    assert!(!settings.contains("Option"), "{settings}");
    assert_eq!(settings.matches("CONTRACT_DIGEST").count(), 1, "{settings}");
    in_order(&settings, &[reference("Count")]);
}

#[test]
fn an_applied_head_written_by_hand_in_this_crate_is_listed_and_gives_the_digest_it_bears() {
    let roots = nexus(&[(
        "user",
        "Library [ :crate:kept:Kept ]
         [ Metadata.{ Kept<Count> Kept<Label> }
           Count.Integer
           Label.String ]",
    )])
    .assemble()
    .expect("a head no Ethos file declares is a report, not a refusal");
    let user = assembled(&roots, "user");
    let metadata = borne(&user.rust, "Metadata");
    in_order(
        &metadata,
        &[
            reference("crate::kept::Kept<Count>"),
            reference("crate::kept::Kept<Label>"),
        ],
    );
    assert_eq!(metadata.matches("CONTRACT_DIGEST").count(), 2, "{metadata}");
    // It bears its digest by hand, so the generated code needs it: listed.
    let handwritten: Vec<(&str, &str)> = user
        .handwritten
        .iter()
        .map(|item| (item.namespace.as_str(), item.name.as_str()))
        .collect();
    assert_eq!(handwritten, [(":crate:kept", "Kept")]);
}

#[test]
fn an_applied_head_under_a_built_in_or_in_an_implied_variant_gives_its_digest() {
    let rust = generated(
        "Signal [ :nexus:[ ConfigurationState NestedState.ConfigurationState ] ]
         [ Tell ]
         [ Told.ConfigurationState<Settings> ]
         [ Settings.Integer
           Wrapped.Option<ConfigurationState<Settings>>
           Nested.ConfigurationState<:nexus:ConfigurationState<NestedState<Settings>>>
           Lower.:core:option:Option<Settings> ]",
    );
    let head = reference("::nexus::ConfigurationState<Settings>");
    // Under a built-in: the built-in stands in the print, then the applied
    // head alone supplies its digest.
    let wrapped = borne(&rust, "Wrapped");
    assert!(!wrapped.contains("Option"), "{wrapped}");
    in_order(&wrapped, std::slice::from_ref(&head));
    assert_eq!(wrapped.matches("CONTRACT_DIGEST").count(), 1, "{wrapped}");
    // Every external applied head is rooted, both in the field and in the
    // instantiated digest binding: imported, literal, and imported by alias.
    let path = "::nexus::ConfigurationState<::nexus::ConfigurationState<::nexus::ConfigurationState<Settings>>>";
    let nested = borne(&rust, "Nested");
    in_order(&nested, &[reference(path)]);
    assert_eq!(nested.matches("CONTRACT_DIGEST").count(), 1, "{nested}");
    let squeezed: String = rust.chars().filter(|c| !c.is_whitespace()).collect();
    let squeezed = squeezed.replace(",>", ">").replace(",)", ")");
    assert!(
        squeezed.contains(&format!("pubstructNested(pub{path});")),
        "{rust}"
    );
    // Below Signal, the declaration still takes in the head's argument.
    let lower = borne(&rust, "Lower");
    in_order(&lower, &[reference("Settings")]);
    assert_eq!(lower.matches("CONTRACT_DIGEST").count(), 1, "{lower}");
    // In an implied enum's variant, the greeting reaches the head via Output.
    let output = borne(&rust, "Output");
    in_order(&output, &[head]);
    assert_eq!(output.matches("CONTRACT_DIGEST").count(), 1, "{output}");
}

#[test]
fn an_applied_head_given_a_siblings_type_is_reached_by_it_as_the_field_writes_it() {
    let roots = nexus(&[
        ("signal", "Signal [] [] [] [ Settings.Integer ]"),
        (
            "matrix",
            "Matrix [ signal:[ Settings ] :nexus:[ ConfigurationState ] ]
             [ Metadata.ConfigurationState<Settings> ]",
        ),
    ])
    .assemble()
    .expect("the pair assembles");
    let metadata = borne(&assembled(&roots, "matrix").rust, "Metadata");
    in_order(
        &metadata,
        &[reference(
            "::nexus::ConfigurationState<super::signal::Settings>",
        )],
    );
    assert_eq!(metadata.matches("CONTRACT_DIGEST").count(), 1, "{metadata}");
}

#[test]
fn hyphenated_payload_stems_supply_their_rust_namespaces() {
    let files = nexus(&[
        (
            "public-call",
            "Library [ :crate:public_payload:[ Input Output ] ] [ Call.{ Input Output } ]",
        ),
        ("public-payload", "Signal [] [ Read ] [ ReadBack ]"),
    ]);
    let modules = files.assemble().unwrap();
    let call = assembled(&modules, "public-call");
    assert!(call.handwritten.is_empty());
    assert!(
        borne(&call.rust, "Call").contains(&reference("crate::public_payload::Output")),
        "{}",
        call.rust
    );
    // A binding still selects the exact source stem, not the Rust identifier.
    let rebound = files
        .assemble_in(&[DigestBinding {
            stem: "public-payload".into(),
            namespace: source(":crate:public_payload"),
        }])
        .unwrap();
    assert!(assembled(&rebound, "public-call").handwritten.is_empty());
}

#[test]
fn a_crate_named_anatomy_can_supply_the_crate_root() {
    let roots = nexus(&[
        (
            "protos",
            "Library [] [ Protos.String Error.String ReaderBudget.Integer ]",
        ),
        (
            "protos-kinds",
            "Library [ :crate:[ Protos Error ReaderBudget Handwritten ] ]
             [ Bounded.Protos ]",
        ),
    ])
    .assemble_in(&[DigestBinding {
        stem: "protos".to_owned(),
        namespace: source(":crate"),
    }])
    .expect("the crate root is backed by its crate-named anatomy");
    let kinds = assembled(&roots, "protos-kinds");
    assert!(borne(&kinds.rust, "Bounded").contains(&reference("crate::Protos")));
    assert_eq!(kinds.handwritten.len(), 1);
    assert_eq!(kinds.handwritten[0].namespace, ":crate");
    assert_eq!(kinds.handwritten[0].name, "Handwritten");
}

#[test]
fn compiled_cycle_oracle_sources_are_canonical_digest_input() {
    let alpha = include_str!("digest-contract/cycle/alpha.ethos");
    let downstream = include_str!("digest-contract/cycle/downstream.ethos");
    for source in [alpha, downstream] {
        assert_eq!(file(source).print(), source);
    }
    let revised = alpha.replace("Marker.Integer", "Marker.String");
    assert_eq!(file(&revised).print(), revised);
}
