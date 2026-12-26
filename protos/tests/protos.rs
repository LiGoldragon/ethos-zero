//! Text becomes structures, and structures the same text.

use std::collections::BTreeMap;

use protos::{Composable, Datomizable, Problem, Shape, Shaped, Structuring, Textualizable};

#[test]
fn a_structure_is_told_by_its_shape() {
    for (text, shape) in [
        ("Milliseconds", Shape::BareName),
        ("clock", Shape::BareWord),
        ("1990", Shape::BareWord),
        ("Label.String", Shape::Named),
        ("spend![ Boolean ]", Shape::Exclaimed),
        ("read:[ Self ]", Shape::Coloned),
        ("Option<Year>", Shape::Applied),
        ("{ Ada 1990 }", Shape::Enveloped(protos::Envelope::Sculpted)),
        ("⟦Mark⟧", Shape::Enveloped(protos::Envelope::Pillared)),
        ("{}.Struct", Shape::Named),
        ("«12 Rue de la Paix»", Shape::Feathered),
    ] {
        let structure = text.structure().unwrap();
        assert_eq!(structure.shape(), shape, "{text}");
        assert_eq!(structure.textualize(), text);
    }
}

#[test]
fn the_print_hangs_what_has_a_next_layer() {
    let text = "Types.⦃
  Milliseconds.Integer
  Timer.{
    Milliseconds
    Label.String }
  Marks.⟦Mark⟧
  Ending.[ TimedOut Lost ] ⦄";
    assert_eq!(text.structure().unwrap().textualize(), text);
    let nested =
        "{ Ada\n  { «12 Rue de la Paix» Paris 75002 }\n  [ Author\n    Reviewer.{ 2024 17 } ] }";
    assert_eq!(nested.structure().unwrap().textualize(), nested);
}

#[test]
fn what_is_wrong_is_said_at_its_place() {
    for (text, problem, start) in [
        ("", "Missing", 0),
        ("a b", "Several", 2),
        ("{ a [ b }", "Unclosed", 4),
        ("a )", "Several", 2),
        (")", "Unexpected", 0),
        ("{ a", "Unclosed", 0),
        ("«a", "Unclosed", 0),
    ] {
        let error = text.structure().unwrap_err();
        assert!(
            error.problem.datom().starts_with(problem),
            "{text}: {}",
            error.problem.datom()
        );
        assert_eq!(error.extent.start, start, "{text}");
    }
}

#[test]
fn a_string_is_bare_where_it_can_be() {
    for (string, text) in [
        ("Ada", "Ada"),
        ("clock/0.1.0.md", "clock/0.1.0.md"),
        ("../a:b.", "../a:b."),
        ("12 Rue", "«12 Rue»"),
        ("", "«»"),
        ("a » b «c» \\", "«a \\» b «c» \\\\»"),
    ] {
        assert_eq!(string.to_owned().datom(), text);
        assert_eq!(String::read(text).unwrap(), string);
    }
    let refused = String::read("«Ada»").unwrap_err();
    assert_eq!(refused.problem.datom(), "Feathers.Ada");
}

#[test]
fn a_map_keeps_a_key_whole() {
    let map = BTreeMap::from([
        ("a.b".to_owned(), 1),
        ("c".to_owned(), 2),
        ("d e".to_owned(), 3),
    ]);
    let text = "⦃ «a.b».1\n  c.2\n  «d e».3 ⦄";
    assert_eq!(map.datom(), text);
    assert_eq!(BTreeMap::read(text).unwrap(), map);
    let twice = BTreeMap::<String, i64>::read("⦃ a.1 a.2 ⦄").unwrap_err();
    assert_eq!(twice.problem.datom(), "Twice.a");
}

#[test]
fn a_problem_is_read_back() {
    let problem = Problem::read("Arity.{ 2 3 }").unwrap();
    assert_eq!(problem.datom(), "Arity.{ 2 3 }");
}
