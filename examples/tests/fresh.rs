//! The Rust that stands in the tree is what the Ethos beside it becomes.

use std::fs;

use ethos::command::Load;
use ethos::file::Loading;
use ethos::rust::Generating;
use ethos::specify::Specifying;
use protos::Composable;

#[test]
fn what_is_generated_is_fresh() {
    let examples = "ethos.datom";
    let language = "../ethos.datom";
    for (manifest, environment, module, path) in [
        (examples, "main", "alarm", "src/alarm.rs"),
        (examples, "main", "bell", "src/bell.rs"),
        (examples, "main", "call", "src/call.rs"),
        (examples, "main", "clock", "src/clock.rs"),
        (examples, "main", "codon", "src/codon.rs"),
        (examples, "main", "herdr", "src/herdr.rs"),
        (examples, "main", "job", "src/job.rs"),
        (examples, "main", "kinds", "src/kinds.rs"),
        (examples, "main", "lock", "src/lock.rs"),
        (examples, "main", "memory", "src/memory.rs"),
        (examples, "main", "number", "src/number.rs"),
        (examples, "main", "shape", "src/shape.rs"),
        (examples, "main", "sink", "src/sink.rs"),
        (examples, "main", "week", "src/week.rs"),
        (examples, "redesign", "alarm", "src/redesign/alarm.rs"),
        (examples, "redesign", "clock", "src/redesign/clock.rs"),
        // The same module, its variant written out in one file.
        (examples, "written", "clock", "src/clock.rs"),
        // The language itself, in Ethos.
        (language, "main", "command", "../ethos/src/command.rs"),
        (language, "main", "prelude", "../ethos/src/prelude.rs"),
        (language, "main", "problem", "../protos/src/problem.rs"),
        (language, "main", "registry", "../ethos/src/registry.rs"),
        (language, "main", "runtime", "../ethos/src/runtime.rs"),
        (language, "main", "structure", "../ethos/src/structure.rs"),
        (language, "main", "syntax", "../ethos/src/syntax.rs"),
    ] {
        let load =
            format!("{{ ../ethos/language/prelude.datom {manifest} {environment} {module} }}");
        let load = Load::read(&load).unwrap();
        let loaded = load.environment().unwrap();
        let rust = loaded
            .specify(&load.module_name)
            .unwrap()
            .rust(&loaded.prelude);
        assert_eq!(
            rust,
            fs::read_to_string(path).unwrap(),
            "{environment} {module}"
        );
    }
}
