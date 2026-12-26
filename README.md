# Ethos, second edition: a sketch that runs

What some of the second edition's concepts look like in implementation. It
stands beside the first edition, uses none of its code, and nothing uses it.

| Read | to see |
|---|---|
| `examples/ethos/`, `examples/vision/` | Ethos, as it is written |
| `examples/src/` | the Rust it becomes |
| `ethos/language/syntax.Types` | the text of Ethos, in Ethos: its reader is generated from this file |
| `ethos/language/runtime.Types` | the third dialect: the runtime, fully specified |
| `ethos/language/prelude.datom` | what every module has, and all that is Rust's in it |
| `ethos/src/` | `file` → `join` → `specify` → `rust`, one module for each step |
| `protos/src/` | `reading` and `writing`, structures; `datom`, the dialect for data |

`contracts/used.md` is the new Ethos used: the contracts of maker and of the
Listener beside the old ones, in one document that is itself the source.

One command, one request, one answer. Each request shows one layer:

```sh
ethos 'WriteOut.{ ethos/language/prelude.datom examples/ethos.datom main clock }'
ethos 'Parse.{ ethos/language/prelude.datom examples/ethos.datom main clock }'
ethos 'Specify.{ ethos/language/prelude.datom examples/ethos.datom main clock }'
ethos 'Generate.{ { ethos/language/prelude.datom examples/ethos.datom main clock } clock.rs }'
```

What reads and writes a type's text is generated with it, under the feature
`datom` of the crate it stands in: who builds the crate chooses. A Nexus builds
it without, and links no Protos:

```sh
cargo build -p examples --no-default-features
```

`cargo build -p ethos` builds the command. `redesign` in the place of `main` is
another environment: there `clock` is a document, and `alarm`, whose file is the
same, becomes something else.

`./try.sh cargo test --features contracts/datom` runs the tests on Prometheus. `./regenerate.sh` generates
the language and the examples again there; a test says when that is due.
