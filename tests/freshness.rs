//! Freshness: every committed generated module equals a fresh generation
//! by the library. Ordinary fixture and Nexus output is compared byte-for-byte
//! with its committed projection. The two compiler modules are intentionally
//! checked by the pinned 39 bootstrap check instead; the current generator's
//! digest output is covered below without mutating those files.

use ethos_zero::{Actualizing, File, Generating, Potential};

/// The trait whose capability asserts a committed generation is fresh.
trait Fresh {
    fn fresh(&self, generated: &str);
}

impl Fresh for str {
    fn fresh(&self, generated: &str) {
        let root = env!("CARGO_MANIFEST_DIR");
        let source = std::fs::read_to_string(format!("{root}/{self}")).expect(self);
        let committed = std::fs::read_to_string(format!("{root}/{generated}")).expect(generated);
        let file = match Potential::<File>::from(source).actualize() {
            Ok(file) => file,
            Err(_) => panic!("{self} does not read"),
        };
        assert_eq!(
            match file.generate() {
                Ok(rust) => rust.rust,
                Err(_) => panic!("checked source generates"),
            },
            committed,
            "{generated} is stale; regenerate from {self}"
        );
    }
}

#[test]
fn compiler_sources_generate_digest_items() {
    // Protos and the Datom Codec are layers below signal: a type of theirs
    // bears no digest, and its name stands for it in its namer's print.
    let layers: [(&str, &[&str]); 2] = [
        ("error.ethos", &["<::protos::"]),
        ("ethos-zero.ethos", &["<::datom_codec::"]),
    ];
    for (source_name, layers) in layers {
        let root = env!("CARGO_MANIFEST_DIR");
        let source = std::fs::read_to_string(format!("{root}/{source_name}")).expect(source_name);
        let file = Potential::<File>::from(source)
            .actualize()
            .unwrap_or_else(|_| panic!("{source_name} does not read"));
        let rust: String = file
            .generate()
            .unwrap_or_else(|_| panic!("{source_name} generates"))
            .rust
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        assert!(
            rust.contains("impl::signal::Contractedfor"),
            "{source_name} output bears no digest"
        );
        assert!(!rust.contains("pubconstDIGEST"), "{source_name}");
        for layer in layers {
            assert!(
                !rust.contains(layer),
                "{source_name} output reaches a digest of {layer}"
            );
        }
    }
}

#[test]
fn every_fixture_module_is_fresh() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut fixtures: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(format!("{root}/fixtures")).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".ethos") {
            fixtures.push(stem.to_owned());
        }
    }
    fixtures.sort();
    assert_eq!(fixtures.len(), 30);
    for stem in fixtures {
        format!("fixtures/{stem}.ethos").fresh(&format!("tests/generated/{stem}.rs"));
    }
}

#[test]
fn positive_compiled_fixture_modules_are_fresh() {
    for stem in ["scalar-newtypes", "processable-traits"] {
        format!("fixtures/compiled/{stem}.ethos")
            .fresh(&format!("tests/generated/compiled/{stem}.rs"));
    }
}

#[test]
fn the_flow_nexus_modules_are_fresh() {
    for stem in ["flow-library", "flow-signal", "flow-memory"] {
        format!("fixtures/print/{stem}.ethos").fresh(&format!("tests/generated/{stem}.rs"));
    }
}

#[test]
fn every_nexus_module_is_fresh() {
    use ethos_zero::{Assembling, Module, Nexus};

    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["tally", "claude-harness", "keyed-locks"] {
        let directory = format!("{root}/fixtures/nexus/{name}");
        let mut modules = Vec::new();
        for entry in std::fs::read_dir(&directory).expect("fixture directory") {
            let path = entry.expect("fixture entry").path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("ethos") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("fixture source");
            let file = Potential::<File>::from(source)
                .actualize()
                .unwrap_or_else(|_| panic!("{} does not read", path.display()));
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("fixture stem")
                .to_owned();
            modules.push(Module { stem, file });
        }
        modules.sort_by(|left, right| left.stem.cmp(&right.stem));
        let assembled = Nexus {
            modules,
            beside: Vec::new(),
        }
        .assemble()
        .unwrap_or_else(|refusal| panic!("{name} generates: {refusal:?}"));
        for module in assembled {
            let generated = format!("tests/generated/nexus/{name}/{}.rs", module.stem);
            let committed =
                std::fs::read_to_string(format!("{root}/{generated}")).expect(&generated);
            assert_eq!(module.rust, committed, "{generated} is stale");
        }
    }
}
