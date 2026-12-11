use ethos_zero::{
    Actualizing, Assembled, Assembling, DigestBinding, File, Generating, Module, Nexus, Potential,
    Printable, Source,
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

fn digest(rust: &str) -> &str {
    rust.split_once("pub const DIGEST:")
        .expect("generated digest")
        .1
        .split_once(";")
        .expect("complete generated digest")
        .0
}

fn rust_edges(rust: &str) -> Vec<String> {
    let digest = digest(rust);
    let Some((_, slice)) = digest.split_once("&[") else {
        return Vec::new();
    };
    slice
        .split_once(']')
        .expect("complete digest edge slice")
        .0
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(String::from)
        .collect()
}

// Inspect just the generated const's ordered import slice. Ignore rustfmt
// layout and trailing commas, not missing, extra or repeated edges.
fn edges(source: &str) -> Vec<String> {
    let rust = file(source).generate().expect("valid projection").rust;
    rust_edges(&rust)
}

#[test]
fn library_edges_follow_all_authored_sections_and_nested_type_positions() {
    let source = r#"Library
[ :alpha:Known :std:clone:Clone :beta:[ Seen ] :alpha:Again :core:fmt:Debug ]
[ Word.:alias:Atom
  Record.{ :field:Value Nested.⟦ Inline.:inline:Value ⟧ }
  Choices.[ Empty More.[ Left.:nested:Word Right.{ :braced:Word } ] ]
  Groups.⦃ :key:Word Option<:value:State> ⦄
  Role.( A.:role:Carried B.:role:Carried ) ]
[ Readable<[:bound:One :many:Two] :single:Three>.{
    [ :parent:Base ] [ Item<:item:Bound> ] [ LIMIT.:limit:Counter ]
    [ take.{ [ :input:Accepted ] [ :output:Outcome ] } ] }
  Simple.[ item.[ :simple:Result ] ] ]
[ Word.[ :associated:Trait ] ]
"#;
    let expected = [
        "alpha",
        "beta",
        "alias",
        "field",
        "inline",
        "nested",
        "braced",
        "key",
        "value",
        "role",
        "bound",
        "many",
        "single",
        "parent",
        "item",
        "limit",
        "input",
        "output",
        "simple",
        "associated",
    ]
    .map(|name| format!("::{name}::DIGEST"));
    assert_eq!(edges(source), expected);
}

#[test]
fn signal_orders_inputs_then_outputs_then_types_and_distinguishes_siblings_from_crates() {
    let source = "Signal [ :first:Used :std:clone:Clone :core:fmt:Debug ]
        [ Read.{ signal:Key :signal:Id } ] [ ReadBack.⟦ :last:Value ⟧ ]
        [ Item.:last:Child Repeated.signal:Key Local.std:Item ]";
    assert_eq!(
        edges(source),
        [
            "::first::DIGEST",
            "super::signal::DIGEST",
            "::signal::DIGEST",
            "::last::DIGEST",
            "super::std::DIGEST"
        ]
    );
}

fn flow_bindings() -> [DigestBinding; 3] {
    [
        DigestBinding {
            stem: "library".to_owned(),
            namespace: source(":crate"),
            digest: source(":crate:generated:library"),
        },
        DigestBinding {
            stem: "delivery".to_owned(),
            namespace: source(":crate"),
            digest: source(":crate:generated:delivery"),
        },
        DigestBinding {
            stem: "message".to_owned(),
            namespace: source(":crate:message"),
            digest: source(":crate:message"),
        },
    ]
}

const FLOW_LIBRARY: &str =
    "Library [ :crate:[ Delivery Message ] ] [ Request.String FlowId.String ] [] []";
const FLOW_DELIVERY: &str = "Library [ :crate:Request ] [ Delivery.String Message.String ] [] []";
const FLOW_MESSAGE: &str = "Library [ :crate:[ FlowId Delivery ] ]
    [ Request.Integer Message.String Envelope.{ FlowId Delivery } ] [] []";

#[test]
fn crate_names_resolve_to_the_exposed_file_and_a_cycle_has_one_stable_digest() {
    // Request and Message are deliberately declared in two files. The namespace
    // exposure, rather than an arbitrary scan for a matching declaration, decides
    // that root Request is library::Request and root Message is delivery::Message.
    let forward = nexus(&[
        ("library", FLOW_LIBRARY),
        ("delivery", FLOW_DELIVERY),
        ("message", FLOW_MESSAGE),
    ])
    .assemble_in(&flow_bindings())
    .expect("the mutually importing files assemble");
    let reversed = nexus(&[
        ("message", FLOW_MESSAGE),
        ("delivery", FLOW_DELIVERY),
        ("library", FLOW_LIBRARY),
    ])
    .assemble_in(&flow_bindings())
    .expect("input order does not change the digest graph");

    for stem in ["library", "delivery", "message"] {
        assert_eq!(assembled(&forward, stem), assembled(&reversed, stem));
        assert!(assembled(&forward, stem).omitted.is_empty());
    }
    assert_eq!(
        digest(&assembled(&forward, "library").rust),
        digest(&assembled(&forward, "delivery").rust),
        "the strongly connected library and delivery files have one digest"
    );

    let message_edges = rust_edges(&assembled(&forward, "message").rust);
    assert_eq!(message_edges.len(), 1, "one edge reaches the whole cycle");
    assert!(
        message_edges[0].starts_with("crate::generated::"),
        "the downstream file reaches the configured generated namespace: {message_edges:?}"
    );
}

#[test]
fn changing_one_cycle_member_changes_the_cycles_digest_and_its_dependant() {
    let original = nexus(&[
        ("library", FLOW_LIBRARY),
        ("delivery", FLOW_DELIVERY),
        ("message", FLOW_MESSAGE),
    ])
    .assemble_in(&flow_bindings())
    .unwrap();
    let changed_delivery =
        "Library [ :crate:Request ] [ Delivery.String Message.String Added.String ] [] []";
    let changed = nexus(&[
        ("library", FLOW_LIBRARY),
        ("delivery", changed_delivery),
        ("message", FLOW_MESSAGE),
    ])
    .assemble_in(&flow_bindings())
    .unwrap();

    let original_cycle = digest(&assembled(&original, "library").rust);
    let changed_cycle = digest(&assembled(&changed, "library").rust);
    assert_ne!(original_cycle, changed_cycle);
    assert_eq!(changed_cycle, digest(&assembled(&changed, "delivery").rust));
    assert_eq!(
        rust_edges(&assembled(&original, "message").rust),
        rust_edges(&assembled(&changed, "message").rust),
        "the dependant keeps its edge to the cycle, whose value changed transitively"
    );
}

#[test]
fn handwritten_names_are_omitted_once_each_even_in_generated_stem_namespaces() {
    let roots = nexus(&[
        (
            "consumer",
            "Library [ :crate:placement:Missing ]
             [ Alias.:crate:placement:Missing
               Qualified.:crate:placement:deeper:Absent
               Repeated.Option<:crate:placement:Missing>
               Present.:crate:placement:Generated ] [] []",
        ),
        ("placement", "Library [] [ Generated.String ] [] []"),
    ])
    .assemble()
    .expect("missing Ethos declarations are reports, not refusals");
    let omitted = &assembled(&roots, "consumer").omitted;
    let omissions: Vec<(&str, &str)> = omitted
        .iter()
        .map(|item| (item.namespace.as_str(), item.name.as_str()))
        .collect();
    assert_eq!(
        omissions,
        [
            (":crate:placement", "Missing"),
            (":crate:placement:deeper", "Absent"),
        ]
    );
    assert_eq!(
        rust_edges(&assembled(&roots, "consumer").rust),
        ["crate::placement::DIGEST"]
    );
}

#[test]
fn hyphenated_payload_stems_supply_their_rust_namespaces() {
    let files = nexus(&[
        (
            "public-call",
            "Library [ :crate:public_payload:[ Input Output ] ] [ Call.{ Input Output } ] [] []",
        ),
        ("public-payload", "Signal [] [ Read ] [ ReadBack ] []"),
    ]);
    let modules = files.assemble().unwrap();
    assert!(assembled(&modules, "public-call").omitted.is_empty());
    assert_eq!(
        rust_edges(&assembled(&modules, "public-call").rust),
        ["crate::public_payload::DIGEST"]
    );
    // A binding still selects the exact source stem, not the Rust identifier.
    let rebound = files
        .assemble_in(&[DigestBinding {
            stem: "public-payload".into(),
            namespace: source(":crate:public_payload"),
            digest: source(":crate:generated:payload"),
        }])
        .unwrap();
    assert!(assembled(&rebound, "public-call").omitted.is_empty());
    assert_eq!(
        rust_edges(&assembled(&rebound, "public-call").rust),
        ["crate::generated::payload::DIGEST"]
    );
}

#[test]
fn a_crate_named_anatomy_can_supply_the_crate_root_digest() {
    let roots = nexus(&[
        (
            "protos",
            "Library [] [ Protos.String Error.String ReaderBudget.Integer ] [] []",
        ),
        (
            "protos-kinds",
            "Library [ :crate:[ Protos Error ReaderBudget Handwritten ] ]
             [ Bounded.Protos ] [] []",
        ),
    ])
    .assemble_in(&[DigestBinding {
        stem: "protos".to_owned(),
        namespace: source(":crate"),
        digest: source(":crate"),
    }])
    .expect("the crate root is backed by its crate-named anatomy");
    let kinds = assembled(&roots, "protos-kinds");
    assert_eq!(rust_edges(&kinds.rust), ["crate::DIGEST"]);
    assert_eq!(kinds.omitted.len(), 1);
    assert_eq!(kinds.omitted[0].namespace, ":crate");
    assert_eq!(kinds.omitted[0].name, "Handwritten");
}

#[test]
fn omitting_a_crate_name_preserves_external_and_sibling_edge_order() {
    let roots = nexus(&[
        (
            "consumer",
            "Library [ :first:First :crate:hand:Missing sibling:Present :last:Last ]
             [ Alias.:outside:Qualified ] [] []",
        ),
        ("sibling", "Library [] [ Present.String ] [] []"),
        ("hand", "Library [] [ Other.String ] [] []"),
    ])
    .assemble()
    .unwrap();
    assert_eq!(
        rust_edges(&assembled(&roots, "consumer").rust),
        [
            "::first::DIGEST",
            "super::sibling::DIGEST",
            "::last::DIGEST",
            "::outside::DIGEST",
        ]
    );
}

#[test]
fn compiled_cycle_oracle_sources_are_canonical_digest_input() {
    let alpha = include_str!("digest-contract/cycle/alpha.ethos");
    let beta = include_str!("digest-contract/cycle/beta.ethos");
    let downstream = include_str!("digest-contract/cycle/downstream.ethos");
    for source in [alpha, beta, downstream] {
        assert_eq!(file(source).print(), source);
    }
    let revised = alpha.replace("Marker.Integer", "Marker.String");
    assert_eq!(file(&revised).print(), revised);
}
