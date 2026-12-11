//! The command accepts one generated `Query` and writes its generated module.

use std::process::Command;

use ethos_zero::{Actualizing, File, Potential, Printable};

trait Invoking {
    fn invoke(&self) -> (bool, String);
}

impl Invoking for [&str] {
    fn invoke(&self) -> (bool, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_ethos-zero"))
            .args(self)
            .output()
            .expect("the binary runs");
        (
            output.status.success(),
            String::from_utf8(output.stdout).expect("utf-8 output"),
        )
    }
}

trait Scratching {
    fn scratch(&self) -> String;
}

impl Scratching for str {
    fn scratch(&self) -> String {
        let directory = format!(
            "{}/cli-{}-{}",
            env!("CARGO_TARGET_TMPDIR"),
            self,
            std::process::id()
        );
        let _ = std::fs::remove_dir_all(&directory);
        directory
    }
}

fn opaque(text: &str) -> String {
    format!("«{text}»")
}

fn generate(source: &str, directory: &str) -> String {
    generate_all(&[source], directory)
}

fn generate_all(sources: &[&str], directory: &str) -> String {
    let written: Vec<_> = sources.iter().map(|source| opaque(source)).collect();
    format!(
        "Generate.{{ [ {} ] {} }}",
        written.join(" "),
        opaque(directory)
    )
}

#[test]
fn no_argument_prints_the_crates_own_ethos_ending_with_a_newline() {
    let (success, output) = [].invoke();
    assert!(success);
    // The CLI prints the
    // canonical form of the crate's white-bracket declaration.
    let source = include_str!("../ethos-zero.ethos");
    let file = Potential::<File>::from(source).actualize().unwrap();
    assert_eq!(output, file.print());
    assert!(output.ends_with('\n'));
    assert!(output.contains("Generate.Generation"));
    assert!(output.contains("Check.String"));
    assert!(!output.contains("Vector<"));
}

#[test]
fn generate_writes_a_named_field_module_and_replies_generated() {
    let directory = "generate".scratch();
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/record-types.ethos");
    let argument = generate(source, &directory);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(
        output,
        format!("Generated.[ {directory}/record-types.rs ]\n")
    );
    let written = std::fs::read_to_string(format!("{directory}/record-types.rs")).unwrap();
    assert!(written.contains("pub struct Record"));
    assert!(written.contains("pub string: alloc::string::String"));
    assert!(written.contains("pub integer: i64"));
}

#[test]
fn quoted_inputs_canonicalize_paths_as_bare_strings() {
    let directory = "quoted".scratch();
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/multi-types.ethos");
    let argument = generate(source, &directory);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(
        output,
        format!("Generated.[ {directory}/multi-types.rs ]\n")
    );
}

#[test]
fn malformed_query_and_wrong_shape_are_reported_as_typed_errors() {
    let (success, output) = ["--help"].invoke();
    assert!(!success);
    assert!(output.starts_with("Malformed.{ Composition"), "{output}");
    assert!(output.contains("Query --help"), "{output}");

    let (success, output) = ["Generate.{ /only }"].invoke();
    assert!(!success);
    assert!(output.starts_with("Malformed.{ Composition"), "{output}");
    assert!(output.contains("Arity.{ 2 1 }"), "{output}");
}

#[test]
fn more_than_one_argument_is_refused_with_the_count() {
    let (success, output) = ["Generate.{", "/a", "/b", "}"].invoke();
    assert!(!success);
    assert_eq!(output, "Arguments.4\n");
}

#[test]
fn the_roots_of_a_nexus_are_generated_together_each_into_a_module_of_its_files_name() {
    let directory = "nexus".scratch();
    let root = format!("{}/fixtures/nexus/tally", env!("CARGO_MANIFEST_DIR"));
    let argument = format!(
        "Generate.{{ [ {} {} {} ] {} }}",
        opaque(&format!("{root}/signal.ethos")),
        opaque(&format!("{root}/memory.ethos")),
        opaque(&format!("{root}/process.ethos")),
        opaque(&directory)
    );
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(
        output,
        format!(
            "Generated.[ {directory}/signal.rs {directory}/memory.rs {directory}/process.rs ]\n"
        )
    );
    let process = std::fs::read_to_string(format!("{directory}/process.rs")).unwrap();
    assert!(process.contains("pub enum Process"));
    assert!(process.contains("pub struct SumProcess"));
    // A sibling the set does not hold is read from beside the file that
    // imports it, for its names alone, and is not generated.
    let partial = format!("{directory}/partial");
    let argument = generate_all(
        &[
            &format!("{root}/signal.ethos"),
            &format!("{root}/process.ethos"),
        ],
        &partial,
    );
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(
        output,
        format!("Generated.[ {partial}/signal.rs {partial}/process.rs ]\n")
    );
    let process = std::fs::read_to_string(format!("{partial}/process.rs")).unwrap();
    assert!(process.contains("super::memory::Add"), "{process}");
    assert!(!std::path::Path::new(&format!("{partial}/memory.rs")).exists());
}

#[test]
fn a_refusal_of_a_nexus_names_the_file_it_lies_in() {
    let directory = "refusal".scratch();
    let signal = directory.write_source("signal", "Signal\n[]\n[ Ask ]\n[ Told ]\n[]\n");
    let process = directory.write_source(
        "process",
        "Process\n[ signal:[ Ask Told ] :other:signal:[ Seen ] ]\n[ Ask.{ [] [ Told Seen ] } ]\n[]\n",
    );
    let unwritten = format!("{directory}/out");
    let argument = generate_all(&[&signal, &process], &unwritten);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {process} {{ 3 19 }} Conceptual.{{ [ 1 1 0 1 1 1 ] Ungivable.Seen }} }}\n"
        )
    );
    assert!(!std::path::Path::new(&unwritten).exists());
}

#[test]
fn check_reads_the_sibling_a_file_imports_from_beside_it() {
    let directory = "sibling".scratch();
    directory.write_source(
        "signal",
        "Signal\n[]\n[ Ask ]\n[ Told ]\n[ Total.Integer ]\n",
    );
    let library = directory.write_source(
        "library",
        "Library\n[ signal:[ Input Total ] ]\n[ Exchange.{ Input Total } ]\n[]\n[]\n",
    );
    let argument = check(&library);
    assert_eq!(
        [argument.as_str()].invoke(),
        (true, format!("Checked.[ {library} ]\n"))
    );
    // A name the sibling does not have is refused at that name.
    let unknown =
        directory.write_source("unknown", "Library\n[ signal:[ Input Sum ] ]\n[]\n[]\n[]\n");
    let argument = check(&unknown);
    assert_eq!(
        [argument.as_str()].invoke(),
        (
            false,
            format!(
                "Rejected.{{ {unknown} {{ 2 18 }} Conceptual.{{ [ 1 0 0 1 1 ] UnknownName.{{ signal Sum }} }} }}\n"
            )
        )
    );
}

#[test]
fn check_refuses_a_sibling_not_beside_the_file() {
    let directory = "missing-sibling".scratch();
    let library = directory.write_source(
        "library",
        "Library\n[ signal:[ Input Output ] ]\n[ Exchange.{ Input Output } ]\n[]\n[]\n",
    );
    let argument = check(&library);
    assert_eq!(
        [argument.as_str()].invoke(),
        (
            false,
            format!(
                "Rejected.{{ {library} {{ 2 3 }} Conceptual.{{ [ 1 0 0 0 ] UnknownNamespace.signal }} }}\n"
            )
        )
    );
    // A sibling that does not read is rejected as that file.
    let signal = directory.write_source("signal", "Signal\n[\n");
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert!(
        output.starts_with(&format!("Rejected.{{ {signal} ")),
        "{output}"
    );
}

#[test]
fn a_missing_file_is_unreadable() {
    let argument = generate("/nowhere/missing.ethos", "/nowhere");
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert!(
        output.starts_with("Unreadable.{ /nowhere/missing.ethos "),
        "{output}"
    );
}

/// The trait whose capability writes an ethos source into a scratch directory.
trait Writing {
    fn write_source(&self, name: &str, text: &str) -> String;
}

impl Writing for str {
    fn write_source(&self, name: &str, text: &str) -> String {
        std::fs::create_dir_all(self).unwrap();
        let source = format!("{self}/{name}.ethos");
        std::fs::write(&source, text).unwrap();
        source
    }
}

fn check(source: &str) -> String {
    format!("Check.{}", opaque(source))
}

fn verify(sources: &[&str]) -> String {
    let written: Vec<_> = sources.iter().map(|source| opaque(source)).collect();
    format!("Verify.[ {} ]", written.join(" "))
}

#[test]
fn verify_answers_the_paths_of_a_nexus_of_two_libraries_in_input_order_and_writes_nothing() {
    let directory = "verify-libraries".scratch();
    // Not beside the importer: the import only resolves through the supplied set.
    let first_directory = format!("{directory}/first");
    let second_directory = format!("{directory}/second");
    let first = first_directory.write_source("first", "Library\n[]\n[ Name.String ]\n[]\n[]\n");
    let second = second_directory.write_source(
        "second",
        "Library\n[ first:[ Name ] ]\n[ Wrapper.{ Name } ]\n[]\n[]\n",
    );
    for sources in [[&first, &second], [&second, &first]] {
        let argument = verify(&sources.map(String::as_str));
        assert_eq!(
            [argument.as_str()].invoke(),
            (
                true,
                format!("Verified.[ {} {} ]\n", sources[0], sources[1])
            )
        );
    }
    for path in [&first_directory, &second_directory] {
        assert_eq!(std::fs::read_dir(path).unwrap().count(), 1);
    }
}

#[test]
fn verify_refuses_two_files_of_one_stem_which_two_checks_cannot_see() {
    let first_directory = "verify-stems-first".scratch();
    let second_directory = "verify-stems-second".scratch();
    let first = first_directory.write_source("library", "Library [] [ First.String ] [] []");
    let second = second_directory.write_source("library", "Library [] [ Second.Integer ] [] []");
    for source in [&first, &second] {
        let argument = check(source);
        assert_eq!(
            [argument.as_str()].invoke(),
            (true, format!("Checked.[ {source} ]\n"))
        );
    }
    let argument = verify(&[&first, &second]);
    assert_eq!(
        [argument.as_str()].invoke(),
        (
            false,
            format!("Rejected.{{ {second} {{ 1 1 }} Conceptual.{{ [ 0 ] Duplicate.library }} }}\n")
        )
    );
    assert_eq!(std::fs::read_dir(&first_directory).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(&second_directory).unwrap().count(), 1);
}

#[test]
fn verify_refuses_a_second_process_root() {
    let directory = "verify-processes".scratch();
    let first = directory.write_source("first", "Process\n[]\n[]\n[]\n");
    let second = directory.write_source("second", "Process\n[]\n[]\n[]\n");
    for source in [&first, &second] {
        let argument = check(source);
        assert_eq!(
            [argument.as_str()].invoke(),
            (true, format!("Checked.[ {source} ]\n"))
        );
    }
    let argument = verify(&[&first, &second]);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert!(
        output.starts_with(&format!("Rejected.{{ {second} "))
            && output.contains("Duplicate.second"),
        "{output}"
    );
}

#[test]
fn a_bad_ethos_file_is_rejected_at_its_line_and_column_and_nothing_is_written() {
    let directory = "erroneous".scratch();
    let source = directory.write_source(
        "erroneous",
        "Library\n[]\n[ Record.{ String Bogus } ]\n[]\n[]\n",
    );
    let target = format!("{directory}/out");
    let argument = generate(&source, &target);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 3 19 }} Conceptual.{{ [ 1 1 0 1 1 ] Undeclared.Bogus }} }}\n"
        )
    );
    assert!(!std::path::Path::new(&target).exists());
}

#[test]
fn check_validates_two_bare_paths_in_separate_calls_without_writing() {
    let directory = "check-one".scratch();
    let first = directory.write_source("first", "Library [] [ First.String ] [] []");
    let second = directory.write_source("second", "Library [] [ Second.Integer ] [] []");
    for source in [&first, &second] {
        let argument = format!("Check.{source}");
        assert_eq!(
            [argument.as_str()].invoke(),
            (true, format!("Checked.[ {source} ]\n"))
        );
    }
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 2);
}

#[test]
fn check_refuses_vectors_and_structs_as_malformed_paths() {
    for (argument, form) in [
        ("Check.[]", "Vector"),
        ("Check.[ /abs/file.ethos ]", "Vector"),
        ("Check.[ /abs/first.ethos /abs/second.ethos ]", "Vector"),
        ("Check.{ /abs/file.ethos }", "Struct"),
    ] {
        let (success, output) = [argument].invoke();
        assert!(!success, "{output}");
        assert!(output.starts_with("Malformed.{ Composition"), "{output}");
        assert!(
            output.contains(&format!("Form.{{ String {form} }}")),
            "{output}"
        );
    }
}

#[test]
fn check_locates_an_undeclared_name_below_a_comment() {
    let directory = "undeclared".scratch();
    let source = directory.write_source(
        "undeclared",
        "; The comment and the sweet form's seam are counted too.\nLibrary\n[]\n[ Record.{ String\n           ⟦ Option<Bogus> ⟧ } ]\n[]\n[]\n",
    );
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 5 21 }} Conceptual.{{ [ 1 1 0 1 1 1 0 ] Undeclared.Bogus }} }}\n"
        )
    );
}

#[test]
fn check_and_generate_refuse_the_same_undeclared_vector_at_its_name() {
    let directory = "undeclared-vector".scratch();
    let source = directory.write_source("legacy", "Library [] [ Alias.Vector<String> ] [] []");
    let outputs = format!("{directory}/unwritten");
    let expected = format!(
        "Rejected.{{ {source} {{ 1 20 }} Conceptual.{{ [ 1 1 0 1 ] Undeclared.Vector }} }}\n"
    );
    for request in [check(&source), generate(&source, &outputs)] {
        assert_eq!([request.as_str()].invoke(), (false, expected.clone()));
    }
    assert!(!std::path::Path::new(&outputs).exists());
}

#[test]
fn check_refuses_a_capitalized_inner_segment_at_its_name() {
    let directory = "inline-source".scratch();
    let source = directory.write_source(
        "inline-source",
        // A source opening with a word reads every segment, `std:sync:Mutex`,
        // before two words are refused; a capitalized one, `Sync`, is the
        // refusal, at that segment.
        "Library\n[]\n[ Holder.{ std:Sync:Mutex String } ]\n[]\n[]\n",
    );
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 3 16 }} Conceptual.{{ [ 1 1 0 1 0 1 0 ] Name.Sync }} }}\n"
        )
    );
}

#[test]
fn check_locates_a_duplicate_at_its_second_declaration() {
    let directory = "duplicate".scratch();
    let source = directory.write_source(
        "duplicate",
        "Library\n[]\n[ Record.{ String }\n  Record.{ Integer } ]\n[]\n[]\n",
    );
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 4 3 }} Conceptual.{{ [ 1 1 1 0 ] Duplicate.Record }} }}\n"
        )
    );
}

#[test]
fn check_locates_an_arity_error_at_the_reference() {
    let directory = "arity".scratch();
    let source = directory.write_source(
        "arity",
        "Library\n[]\n[ Pair.{ Integer\n         Result<String> } ]\n[]\n[]\n",
    );
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 4 10 }} Conceptual.{{ [ 1 1 0 1 1 ] Arity.{{ 2 1 }} }} }}\n"
        )
    );
}

#[test]
fn check_locates_a_structural_error_at_its_extent() {
    let directory = "structural".scratch();
    let source = directory.write_source("structural", "Library\n[]\n[ Record.{ String ]\n[]\n[]\n");
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert!(
        output.starts_with(&format!("Rejected.{{ {source} {{ 3 19 }} Structural.")),
        "{output}"
    );
}

#[test]
fn check_of_a_missing_file_is_unreadable() {
    let (success, output) = [check("/nowhere/missing.ethos").as_str()].invoke();
    assert!(!success);
    assert!(
        output.starts_with("Unreadable.{ /nowhere/missing.ethos "),
        "{output}"
    );
}

#[test]
fn check_takes_a_variant_named_as_a_defined_type_declaring_a_payload() {
    let directory = "payload".scratch();
    let taken = directory.write_source(
        "taken",
        "Signal\n[]\n[ Lock.LockRequest ]\n[ Locked.Lock ]\n[ LockRequest.String\n  Lock.Integer ]\n",
    );
    let argument = check(&taken);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(output, format!("Checked.[ {taken} ]\n"));
}

#[test]
fn check_locates_an_inline_enum_of_too_few_variants_naming_the_file_and_the_enum() {
    let directory = "single".scratch();
    let refused = directory.write_source(
        "refused",
        "Library\n[]\n[ Reply.[ Accepted\n          Refused.[ Busy ] ] ]\n[]\n[]\n",
    );
    let argument = check(&refused);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {refused} {{ 4 19 }} Conceptual.{{ [ 1 1 0 1 1 1 ] TooFewVariants.Refused }} }}\n"
        )
    );
}

#[test]
fn check_locates_positions_whose_fields_would_meet_naming_the_file_and_the_field() {
    let directory = "fields".scratch();
    let refused = directory.write_source(
        "refused",
        "Library\n[]\n[ FirstString.String\n  Pair.{ String\n         String\n         FirstString } ]\n[]\n[]\n",
    );
    let argument = check(&refused);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {refused} {{ 6 10 }} Conceptual.{{ [ 1 1 1 1 2 ] DuplicateField.first_string }} }}\n"
        )
    );
}

#[test]
fn check_takes_a_trait_and_a_concrete_type_in_an_input() {
    let directory = "traits".scratch();
    let taken = directory.write_source(
        "taken",
        "Library\n[]\n[]\n[ Textualizable.[ textualize.[ String ] ]\n  Resolvable.[ resolve.{ [ Textualizable ]\n                         [ Self ] } ] ]\n[]\n",
    );
    let argument = check(&taken);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(output, format!("Checked.[ {taken} ]\n"));

    let typed = directory.write_source(
        "typed",
        "Library\n[]\n[ Rec.String ]\n[ Resolvable.[ resolve.{ [ Rec ]\n                         [ Self ] } ] ]\n[]\n",
    );
    let argument = check(&typed);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(output, format!("Checked.[ {typed} ]\n"));
}

#[test]
fn a_file_headed_sema_is_rejected_naming_matrix() {
    let directory = "sema".scratch();
    let source = directory.write_source("sema", "Sema\n[]\n[ Record.{ String } ]\n");
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!("Rejected.{{ {source} {{ 1 1 }} Conceptual.{{ [ 0 ] Renamed.Matrix }} }}\n")
    );
}

#[test]
fn the_flow_nexus_fixtures_check() {
    for name in ["flow-library", "flow-signal", "flow-memory"] {
        let source = format!("{}/fixtures/print/{name}.ethos", env!("CARGO_MANIFEST_DIR"));
        let argument = check(&source);
        let (success, output) = [argument.as_str()].invoke();
        assert!(success, "{output}");
        assert_eq!(output, format!("Checked.[ {source} ]\n"));
    }
}
