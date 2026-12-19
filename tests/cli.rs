//! The command accepts one generated `Query` and writes its generated module.

use std::process::Command;

use ethos_zero::{Actualizing, File, Potential, Printable};

/// The limits the tests configure: what the operator's file holds.
const LIMITS: &str = "{ 4096 4096 4096 }\n";

/// The trait whose capability writes the configuration file of the CLI
/// under a configuration home, and names where it is.
trait Configuring {
    fn configure(&self, text: &str) -> String;
}

impl Configuring for str {
    fn configure(&self, text: &str) -> String {
        let directory = format!("{self}/nexus");
        std::fs::create_dir_all(&directory).unwrap();
        let file = format!("{directory}/ethos-zero.datom");
        std::fs::write(&file, text).unwrap();
        file
    }
}

/// The configuration home the tests share, written once with `LIMITS`.
fn configuration_home() -> &'static str {
    static HOME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let home = format!(
            "{}/cli-configuration-{}",
            env!("CARGO_TARGET_TMPDIR"),
            std::process::id()
        );
        let _ = std::fs::remove_dir_all(&home);
        home.configure(LIMITS);
        home
    })
}

/// What a run of the binary leaves: its code, standard output and standard error.
struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

trait Invoking {
    /// The run under the shared configuration.
    fn invoke(&self) -> (bool, String);
    /// The run with `XDG_CONFIG_HOME` and `HOME` as given: `None` removes the variable.
    fn invoke_under(&self, configuration_home: Option<&str>, home: Option<&str>) -> Ran;
}

impl Invoking for [&str] {
    fn invoke(&self) -> (bool, String) {
        let ran = self.invoke_under(Some(configuration_home()), None);
        (ran.code == Some(0), ran.stdout)
    }

    fn invoke_under(&self, configuration_home: Option<&str>, home: Option<&str>) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ethos-zero"));
        command.args(self);
        match configuration_home {
            Some(directory) => command.env("XDG_CONFIG_HOME", directory),
            None => command.env_remove("XDG_CONFIG_HOME"),
        };
        match home {
            Some(directory) => command.env("HOME", directory),
            None => command.env_remove("HOME"),
        };
        let output = command.output().expect("the binary runs");
        Ran {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("utf-8 output"),
            stderr: String::from_utf8(output.stderr).expect("utf-8 error output"),
        }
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
        format!("Generated.{{ [ {directory}/record-types.rs ] [] }}\n")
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
        format!("Generated.{{ [ {directory}/multi-types.rs ] [] }}\n")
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
fn generate_crate_rejects_a_malformed_digest_inventory() {
    let directory = "generate-crate".scratch();
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/record-types.ethos");
    let argument = format!(
        "GenerateCrate.{{ {{ [ {} ] {} }} [ {{ record-types nope }} ] }}",
        opaque(source),
        opaque(&directory)
    );
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success, "{output}");
    assert!(output.starts_with("InvalidBinding."), "{output}");
}

#[test]
fn both_generation_operations_return_the_source_and_the_handwritten_names() {
    let directory = "reported-generation".scratch();
    std::fs::create_dir_all(&directory).unwrap();
    let root = format!("{directory}/root.ethos");
    let user = format!("{directory}/consumer.ethos");
    std::fs::write(&root, "Library [] [ Native.String ] [] []").unwrap();
    std::fs::write(
        &user,
        "Library [ :crate:[ Native Manual ] ] [ Use.{ Native } ]",
    )
    .unwrap();
    let ordinary = generate_all(&[&root, &user], &directory);
    let (success, out) = [ordinary.as_str()].invoke();
    assert!(success, "{out}");
    assert!(out.contains("Manual") && out.contains("Native"), "{out}");
    let request = format!(
        "GenerateCrate.{{ {{ [ «{root}» «{user}» ] «{directory}» }} [ {{ root «:crate» }} ] }}"
    );
    let (success, out) = [request.as_str()].invoke();
    assert!(success, "{out}");
    assert!(
        out.contains(&user) && out.contains(":crate") && out.contains("Manual"),
        "{out}"
    );
    assert!(!out.contains("Native"), "{out}");
    let rust = std::fs::read_to_string(format!("{directory}/consumer.rs")).unwrap();
    assert!(
        rust.contains("<crate::Native as ::signal::Contracted>::CONTRACT_DIGEST"),
        "{rust}"
    );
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
            "Generated.{{ [ {directory}/signal.rs {directory}/memory.rs {directory}/process.rs ] [] }}\n"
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
        format!("Generated.{{ [ {partial}/signal.rs {partial}/process.rs ] [] }}\n")
    );
    let process = std::fs::read_to_string(format!("{partial}/process.rs")).unwrap();
    assert!(process.contains("super::memory::Add"), "{process}");
    assert!(!std::path::Path::new(&format!("{partial}/memory.rs")).exists());
}

#[test]
fn a_refusal_of_a_nexus_names_the_file_it_lies_in() {
    let directory = "refusal".scratch();
    let signal = directory.write_source("signal", "Signal\n[]\n[ Ask ]\n[ Told ]\n");
    let process = directory.write_source(
        "process",
        "Process\n[ signal:[ Ask Told ] :other:signal:[ Seen ] ]\n[ Ask.{ [] [ Told Seen ] } ]\n",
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
        "Library\n[ signal:[ Input Total ] ]\n[ Exchange.{ Input Total } ]\n",
    );
    let argument = check(&library);
    assert_eq!(
        [argument.as_str()].invoke(),
        (true, format!("Checked.[ {library} ]\n"))
    );
    // A name the sibling does not have is refused at that name.
    let unknown = directory.write_source("unknown", "Library\n[ signal:[ Input Sum ] ]\n");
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
fn a_handwritten_digest_cycle_is_located_in_a_root_or_its_discovered_sibling() {
    let directory = "handwritten-cycle".scratch();
    let chain = directory.write_source(
        "chain",
        "Library\n[ :crate:handwritten:[ Kept ] ]\n[ Chain.{ Option<Kept<Chain>> Tally } Tally.Integer ]\n",
    );
    let root = directory.write_source("library", "Library\n[ chain:[ Chain ] ]\n[ Root.Chain ]\n");
    let unwritten = format!("{directory}/unwritten");
    let expected =
        format!("Rejected.{{ {chain} {{ 3 18 }} Conceptual.{{ [ 1 1 0 1 1 0 ] Cycle.Kept }} }}\n");
    for request in [
        check(&chain),
        check(&root),
        format!("Verify.[ {} {} ]", opaque(&root), opaque(&chain)),
        generate(&root, &unwritten),
    ] {
        assert_eq!(
            [request.as_str()].invoke(),
            (false, expected.clone()),
            "{request}"
        );
    }
    assert!(!std::path::Path::new(&unwritten).exists());
}

#[test]
fn generate_crate_does_not_check_an_explicit_provider_as_handwritten() {
    let directory = "handwritten-provider".scratch();
    // The imported head's Rust arity is not checked here. With a binding,
    // it is a generated provider, not a handwritten head.
    let provider = directory.write_source("provider", "Library [] [ Kept.String ]");
    let consumer = directory.write_source(
        "consumer",
        "Library [ :crate:[ Kept ] ] [ A.{ Option<Kept<A>> } ]",
    );
    let ordinary = generate_all(&[&provider, &consumer], &directory);
    let (success, out) = [ordinary.as_str()].invoke();
    assert!(!success && out.contains("Cycle.Kept"), "{out}");
    let bound = format!(
        "GenerateCrate.{{ {{ [ «{provider}» «{consumer}» ] «{directory}» }} [ {{ provider «:crate» }} ] }}"
    );
    let (success, out) = [bound.as_str()].invoke();
    assert!(success && !out.contains("Kept"), "{out}");
}

#[test]
fn check_refuses_a_sibling_not_beside_the_file() {
    let directory = "missing-sibling".scratch();
    let library = directory.write_source(
        "library",
        "Library\n[ signal:[ Input Output ] ]\n[ Exchange.{ Input Output } ]\n",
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
    let first = first_directory.write_source("first", "Library\n[]\n[ Name.String ]\n");
    let second = second_directory.write_source(
        "second",
        "Library\n[ first:[ Name ] ]\n[ Wrapper.{ Name } ]\n",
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
            format!("Rejected.{{ {second} {{ 1 1 }} Conceptual.{{ [ 0 ] Collision.library }} }}\n")
        )
    );
    assert_eq!(std::fs::read_dir(&first_directory).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(&second_directory).unwrap().count(), 1);
}

#[test]
fn verify_refuses_a_second_process_root() {
    let directory = "verify-processes".scratch();
    let first = directory.write_source("first", "Process\n");
    let second = directory.write_source("second", "Process\n");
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
            && output.contains("Collision.second"),
        "{output}"
    );
}

#[test]
fn a_bad_ethos_file_is_rejected_at_its_line_and_column_and_nothing_is_written() {
    let directory = "erroneous".scratch();
    let source = directory.write_source("erroneous", "Library\n[]\n[ Record.{ String Bogus } ]\n");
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
        "; The comment and the sweet form's seam are counted too.\nLibrary\n[]\n[ Record.{ String\n           ⟦ Option<Bogus> ⟧ } ]\n",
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
        "Library\n[]\n[ Holder.{ std:Sync:Mutex String } ]\n",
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
fn check_locates_a_collision_at_its_second_declaration() {
    let directory = "collision".scratch();
    let source = directory.write_source(
        "collision",
        "Library\n[]\n[ Record.{ String }\n  Record.{ Integer } ]\n",
    );
    let argument = check(&source);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {source} {{ 4 3 }} Conceptual.{{ [ 1 1 1 0 ] Collision.Record }} }}\n"
        )
    );
}

#[test]
fn check_locates_an_arity_error_at_the_reference() {
    let directory = "arity".scratch();
    let source = directory.write_source(
        "arity",
        "Library\n[]\n[ Pair.{ Integer\n         Result<String> } ]\n",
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
    let source = directory.write_source("structural", "Library\n[]\n[ Record.{ String ]\n");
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
fn check_locates_a_lone_inline_variant_naming_the_file_and_the_enum() {
    let directory = "single".scratch();
    let refused = directory.write_source(
        "refused",
        "Library\n[]\n[ Reply.[ Accepted\n          Refused.[ Busy ] ] ]\n",
    );
    let argument = check(&refused);
    let (success, output) = [argument.as_str()].invoke();
    assert!(!success);
    assert_eq!(
        output,
        format!(
            "Rejected.{{ {refused} {{ 4 19 }} Conceptual.{{ [ 1 1 0 1 1 1 ] LoneVariant.Refused }} }}\n"
        )
    );
}

#[test]
fn check_and_generate_refuse_a_variant_repeating_its_name_at_the_payload() {
    let directory = "redundant-variant".scratch();
    let source = directory.write_source(
        "held",
        "Library\n[]\n[ Lock.{ Integer }\n  Held.[ Lock.Lock Free ] ]\n",
    );
    let checked = check(&source);
    let generated = generate(&source, &directory);
    for argument in [&checked, &generated] {
        let (success, output) = [argument.as_str()].invoke();
        assert!(!success);
        assert_eq!(
            output,
            format!(
                "Rejected.{{ {source} {{ 4 15 }} Conceptual.{{ [ 1 1 1 1 0 1 ] Expected.Variant }} }}\n"
            )
        );
    }
    assert!(!std::path::Path::new(&directory).join("held.rs").exists());
}

#[test]
fn check_locates_positions_whose_fields_would_meet_naming_the_file_and_the_field() {
    let directory = "fields".scratch();
    let refused = directory.write_source(
        "refused",
        "Library\n[]\n[ FirstString.String\n  Pair.{ String\n         String\n         FirstString } ]\n",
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
        "Library\n[]\n[]\n[ Textualizable.[ textualize.[ String ] ]\n  Resolvable.[ resolve.{ [ Textualizable ]\n                         [ Self ] } ] ]\n",
    );
    let argument = check(&taken);
    let (success, output) = [argument.as_str()].invoke();
    assert!(success, "{output}");
    assert_eq!(output, format!("Checked.[ {taken} ]\n"));

    let typed = directory.write_source(
        "typed",
        "Library\n[]\n[ Rec.String ]\n[ Resolvable.[ resolve.{ [ Rec ]\n                         [ Self ] } ] ]\n",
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

const QUERY: &str = "Check.«/nowhere/missing.ethos»";

#[test]
fn an_absent_configuration_is_refused_naming_its_path_before_the_request_is_read() {
    let home = "absent".scratch();
    std::fs::create_dir_all(&home).unwrap();
    let path = format!("{home}/nexus/ethos-zero.datom");
    for arguments in [vec![QUERY], vec!["--help"], vec![]] {
        let ran = arguments.invoke_under(Some(&home), None);
        assert_eq!(ran.code, Some(2), "{}", ran.stderr);
        assert_eq!(ran.stdout, "");
        assert_eq!(ran.stderr, format!("Missing.{path}\n"));
    }
}

#[test]
fn a_malformed_configuration_is_refused_naming_its_path_and_the_reading_error() {
    for text in ["{ 4096 }\n", "{ 4096 4096 four }\n", "not a datom {\n", ""] {
        let home = "malformed".scratch();
        let path = home.configure(text);
        let ran = [QUERY].invoke_under(Some(&home), None);
        assert_eq!(ran.code, Some(2), "{text:?}: {}", ran.stderr);
        assert_eq!(ran.stdout, "");
        assert!(
            ran.stderr.starts_with(&format!("Invalid.{{ {path} ")),
            "{text:?}: {}",
            ran.stderr
        );
    }
}

#[test]
fn a_configuration_that_cannot_be_opened_is_refused_naming_its_path() {
    let home = "unopened".scratch();
    let path = format!("{home}/nexus/ethos-zero.datom");
    std::fs::create_dir_all(&path).unwrap();
    let ran = [QUERY].invoke_under(Some(&home), None);
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert!(
        ran.stderr.starts_with(&format!("Unopened.{{ {path} ")),
        "{}",
        ran.stderr
    );
}

#[test]
fn neither_variable_set_is_refused_as_unlocated() {
    let ran = [QUERY].invoke_under(None, None);
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert_eq!(ran.stdout, "");
    assert!(ran.stderr.starts_with("Unlocated."), "{}", ran.stderr);
    assert!(
        ran.stderr
            .contains("neither XDG_CONFIG_HOME nor HOME is set"),
        "{}",
        ran.stderr
    );
}

#[test]
fn a_relative_configuration_home_is_refused_as_unlocated() {
    let ran = [QUERY].invoke_under(Some("relative"), None);
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert!(ran.stderr.starts_with("Unlocated."), "{}", ran.stderr);
    assert!(ran.stderr.contains("is not absolute"), "{}", ran.stderr);
}

#[test]
fn the_configuration_is_sought_under_home_when_the_configuration_home_is_unset_or_empty() {
    let home = "home".scratch();
    format!("{home}/.config").configure(LIMITS);
    for configuration_home in [None, Some("")] {
        let ran = [QUERY].invoke_under(configuration_home, Some(&home));
        assert_eq!(ran.code, Some(1), "{}", ran.stderr);
        assert!(
            ran.stdout
                .starts_with("Unreadable.{ /nowhere/missing.ethos "),
            "{}",
            ran.stdout
        );
        assert_eq!(ran.stderr, "");
    }
    let ran = [QUERY].invoke_under(Some(""), Some(&"empty".scratch()));
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.starts_with("Missing."), "{}", ran.stderr);
}

#[test]
fn a_small_limit_in_the_file_is_honoured_as_the_reader_refuses_today() {
    let request = "Generate.{ [ «/a» ] «/b» }";
    for (limits, expected) in [
        (
            "{ 4096 4096 4096 }",
            "Unreadable.{ /a «No such file or directory (os error 2)» }",
        ),
        (
            "{ 2 4096 4096 }",
            "Malformed.{ Composition [ 1 0 ] Budget }",
        ),
        (
            "{ 4096 2 4096 }",
            "Malformed.{ Protos [] Structural.{ { 11 11 } Budget } }",
        ),
        ("{ 4096 4096 1 }", "Malformed.{ Composition [ 1 ] Budget }"),
        ("{ 4096 4096 0 }", "Malformed.{ Composition [] Budget }"),
    ] {
        let home = "limits".scratch();
        home.configure(&format!("{limits}\n"));
        let ran = [request].invoke_under(Some(&home), None);
        assert_eq!(ran.code, Some(1), "{limits}");
        assert_eq!(ran.stderr, "", "{limits}");
        assert_eq!(ran.stdout, format!("{expected}\n"), "{limits}");
    }
}

#[test]
fn a_negative_limit_is_refused_as_out_of_range_naming_the_file_and_the_limits_as_read() {
    for limits in ["{ -1 4096 4096 }", "{ 4096 -1 4096 }", "{ 4096 4096 -1 }"] {
        let home = "negative".scratch();
        let path = home.configure(&format!("{limits}\n"));
        for arguments in [vec![QUERY], vec![]] {
            let ran = arguments.invoke_under(Some(&home), None);
            assert_eq!(ran.code, Some(2), "{limits}: {}", ran.stderr);
            assert_eq!(ran.stdout, "", "{limits}");
            assert_eq!(
                ran.stderr,
                format!("OutOfRange.{{ {path} {limits} }}\n"),
                "{limits}"
            );
        }
    }
}

#[test]
fn the_configuration_home_has_priority_over_home_even_when_home_holds_a_bad_file() {
    let home = "priority-home".scratch();
    format!("{home}/.config").configure("not a datom {\n");
    let ran = [].invoke_under(Some(configuration_home()), Some(&home));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stderr, "");
    assert!(ran.stdout.contains("Generate.Generation"), "{}", ran.stdout);
}

#[test]
fn a_zero_budget_reads_and_prints_the_ethos_but_limits_every_request() {
    let home = "zero".scratch();
    home.configure("{ 0 0 0 }\n");
    let ran = [].invoke_under(Some(&home), None);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stderr, "");
    assert!(ran.stdout.contains("Generate.Generation"), "{}", ran.stdout);
    let ran = ["Check./nothing"].invoke_under(Some(&home), None);
    assert_eq!(ran.code, Some(1), "{}", ran.stderr);
    assert_eq!(ran.stderr, "");
    assert!(ran.stdout.starts_with("Malformed."), "{}", ran.stdout);
}

#[test]
fn a_cycle_across_two_files_is_located_at_the_name_that_names_across() {
    let cases = [
        (
            "Library\n[ beta:[ Beta ] ]\n[ Alpha.{ Option<Beta> } ]\n",
            "Library\n[ first:[ Alpha ] ]\n[ Beta.{ ⟦ Alpha ⟧ } ]\n",
            "{ 3 3 } Conceptual.{ [ 1 1 0 0 ] Cycle.Alpha }",
        ),
        (
            "Signal\n[ beta:[ Beta ] ]\n[ Ask.Beta ]\n[ Told ]\n",
            "Library\n[ first:[ Input ] ]\n[ Beta.{ Option<Input> } ]\n",
            "{ 3 3 } Conceptual.{ [ 1 1 0 0 ] Cycle.Ask }",
        ),
        (
            "Signal\n[ beta:[ Beta ] ]\n[ Ask ]\n[ Told.Beta ]\n",
            "Library\n[ first:[ Output ] ]\n[ Beta.{ Option<Output> } ]\n",
            "{ 4 3 } Conceptual.{ [ 1 2 0 0 ] Cycle.Told }",
        ),
    ];
    for (index, (first, beta, located)) in cases.into_iter().enumerate() {
        let directory = format!("located-cycle-{index}").scratch();
        let first = directory.write_source("first", first);
        let beta = directory.write_source("beta", beta);
        let argument = verify(&[&first, &beta]);
        assert_eq!(
            [argument.as_str()].invoke(),
            (false, format!("Rejected.{{ {first} {located} }}\n"))
        );
    }
}
