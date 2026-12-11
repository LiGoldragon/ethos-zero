use ethos_zero::{Actualizing, File, Generating, Potential};

// Inspect just the generated const's ordered import slice. Ignore rustfmt
// layout and trailing commas, not missing, extra or repeated edges.
fn edges(source: &str) -> Vec<String> {
    let rust = Potential::<File>::from(source)
        .actualize()
        .expect("valid fixture")
        .generate()
        .expect("valid projection");
    let (_, digest) = rust.split_once("pub const DIGEST:").unwrap();
    let (_, slice) = digest.split_once("&[").unwrap();
    slice
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(String::from)
        .collect()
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
