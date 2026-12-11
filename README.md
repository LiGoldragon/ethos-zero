# ethos-zero

The ethos schema language, version zero. Ethos specifies the types,
datom fills them with data, and ethos generates the Rust.

## Anatomy

`src/lib.rs` is the ontology: the layers, the traits, the declaration
types. Each pass is a module named for it.

| pass | trait | from | to |
|---|---|---|---|
| canonicalization | `Canonicalizable` | sweet text | `Canonical`, the braced form, with its seam |
| protosization (protos) | `Protosizable` | canonical text | `protos::Protos` |
| conception | `Ethosizable<File>` | `protos::Protos` | `File`, checked whole |
| checking | `Resolving`, `Checkable` | `File` | names resolved, duplicates and undeclared names refused |
| generation | `Generating` | `File` | Rust text, or a whole-file error |
| datomization | | each declared type | its `datom_codec::Datomizable` and `datom_codec::Compositional` derives |
| nexus | `Verifying`, `Assembling`, `Neighbouring` | the `File`s of one directory, each named for its file | each module's Rust, a Process root's with the enums over its processes, or a refusal naming the file |
| ascent | `Protosizable`, `Textualizable` | `File` | canonical text on one line (cannot err) |
| printing | `Printable` | `File` or `protos::Protos` | the sweet form, each section in protos' vertical print (cannot err) |
| actualization | `Actualizing<File>` on `Potential<File>` | text | `File`, or an `Error` |

Every error carries the Protos path of the structure in error, from the
file's root: a headed form puts its head at child zero and body at child
one, qualified head arguments remain below the head, and a reference's
arguments are the angled enclosure beside it in its list
(`Option<Bogus>` at index 0 puts `Bogus` at `[ 1 0 ]`). `Locating`
follows that path down the source's structure and carries the node's
start back across the sweet form's seam, so every error is situated as a
line and a column in the text as written. Every method
call lives under a trait; there are no free functions, no inherent impls,
no closures beyond what std forces, and no lookup tables: the enums are
walked variant by variant.

The compiler's own two modules, `src/error.rs` and `src/ethos-zero.rs`,
are checked against the released 39.0.0 generator during the digest
bootstrap. The current generator checks the fixtures in `tests/generated/`.
See [UPGRADES](UPGRADES.md) for when the bootstrap ends.

## The built-ins

The names known in every file without import are the variants of the
declaration `Builtin` in `builtins.ethos`, the vision's file: `String`,
`Integer`, `Decimal`, `Boolean`, `Option`, `Result`, `Stream`, `Self` and
`Sized`. The crate embeds the file with `include_str!` and reads it once,
through its own reader, into a `File`; in that one file the built-ins are
not in scope, so it is conceived and not checked, its names only variants
carrying nothing. `Intrinsic::identify` answers an intrinsic for a name the
file declares, and the enum keeps each built-in's Rust path, arity and
role (`Itself` answers to the file's `Self`). `Vector` is an `Intrinsic`
for the `⟦T⟧` sugar's Rust (`alloc::vec::Vec`) and arity alone, and `Map` one
for the `⦃ K V ⦄` sugar's (`alloc::collections::BTreeMap`, arity two); the file
declares neither, so `Vector` and `Map` are not names in scope: a written
`Vector<T>` is an undeclared name, and a type, trait or unit may be named
`Vector` or `Map`.

## File variants

Five roots: Library, Signal, Matrix, Emission, Process. Signal declares
what a Nexus says; Matrix what it remembers; Emission what it sends into
the world, each emission one external call and its outcome what the translator observed;
Process what it is doing, each thing being done one object from its birth to
its end (Process.4); Library what they share.

```
Library    [ imports ] [ types ] [ traits ] [ associations ]
Signal     [ imports ] [ inputs ] [ outputs ] [ types ]       ; Input and Output implied
Matrix     [ imports ] [ records ] [ changes ] [ answers ] [ types ]
Emission   [ imports ] [ emissions ] [ outcomes ] [ types ]    ; Emission and Outcome implied
Process    [ imports ] [ processes ] [ types ]                 ; Process, Gift, Taken and Outcome held
```

The roots of one Nexus are generated together: see Nexus below.

Every Library and Signal exports a `pub const DIGEST: ::signal::ContractDigest`.
The name `DIGEST` is therefore reserved in those two roots.
Its own part is the FNV-1a digest of the parsed, authored file's canonical
`File::print()` bytes, before sibling resolution. It is composed with
the `DIGEST` of each namespace named by an import **or a qualified use**,
once, in first source order. For literal rooted `:crate:` names the
provider is the Ethos file that declares the source name in that namespace.
If none does, the name stays in the canonical text and appears in the
typed omission list, not the digest slice. Mutually importing local files
share one digest covering all their canonical sources and outgoing edges.
See [the 41.0.0 migration](UPGRADES.md) for crate-root and glob exports.
Rooted `:std:` and `:core:` paths contribute
no edge. For example, a field written `signal:Total` adds
`super::signal::DIGEST` even with an empty import section. Changing
`Total` thus changes the importing file's digest and the greeting of a
Signal that imports that file. Comments and formatting alone do not.

A Signal that generates an `Input` also implements `::signal::Contracted`
for it, with `CONTRACT_DIGEST = DIGEST`. An operation-free Signal still
exports the constant, but has no `Input` to implement the trait for.
These items do not require the `datom` feature; the emitted Rust uses
Signal 14's const API, not the compiler, to compose the imports.

A Signal generates `pub enum Input` and `pub enum Output` from its
first two sections, so those two names are the ones a Signal may not
also declare (`Query` and `Response` are ordinary names). An Emission
generates `pub enum Emission` and `pub enum Outcome`, each variant carrying
its declared payload. A Matrix generates only its declared types and
reserves no name; a Matrix record may be named `Record`. Files headed
`Memory` or `Sema` are refused as `Conceptual.{ [ 0 ] Renamed.Matrix }`.
`Operation` is not a root.

A Signal pairs its sections by position: the n-th output answers the
n-th input, and an output past the last input answers none, a refusal or a
reaction. An input left without an output is refused as
`Unpaired.<input>` at its path. A Signal with inputs generates
`Answering`: one capability per input, the variant in snake case,
borrowing what the input carries (taking nothing where it carries nothing)
and yielding what its output carries (`()` where it carries nothing) or
the refusal, any `Output`, and nothing else. The input is `Answerable`: the
file generates `impl Answerable for Input`, whose associated type `Answer`
is what an answer is, and whose one capability `answer` borrows the bearer
of `Answering` and yields the `Answer`, holding the dispatch. A Signal with
no stream output answers each input once, so its `Answer` is the `Output`.
The dispatch lends each capability the payload it matched, bound as
`carried`. A Nexus answers an input with `input.answer(&nexus)`:

```rust
pub trait Answering {
    fn launch(&self, launch_request: &LaunchRequest) -> core::result::Result<FlowId, Output>;
    fn report(&self, report: &Report_Data) -> core::result::Result<(), Output>;
}
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Launch(carried) => nexus.launch(carried).map_or_else(|refusal| refusal, Output::Launched),
            Input::Report(carried) => nexus.report(carried).map_or_else(|refusal| refusal, |()| Output::Reported),
        }
    }
}
```

A capability's parameter is named as a field of its type is
(`launch_request`), or for the variant where the payload is declared in
place (`report`); a keyword is written raw. An input may be named `Answer`:
its capability is `answer`, on `Answering`, and the dispatch is the input's
own (`fixtures/answer-input.ethos`). An input whose capability would be
named as another input's is refused as `Collision.<capability>`, and
`Answering`, `Answerable` and `Answer` are names a Signal may not declare. No
standard library crate holds the root-implied traits yet, so `Answerable`
is generated into every Signal's file. `Answering` carries
`#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]`:
the refusal is the wire's `Output`, answered whole, however large its
largest variant, and a capability borrows exactly the type its input
carries, `&String`, `&Vec<_>` or `&Box<_>` among them.

An Emission pairs its sections by position: the n-th outcome is the n-th
emission's, and an outcome past the last emission pairs with none. An
emission left without an outcome is refused as `Unpaired.<emission>` at its
path (`Emission [] [ Go Stop ] [ Gone ] []` is
`Conceptual.{ [ 1 1 1 ] Unpaired.Stop }`). The generated `Emitted` trait binds the
emission's carried type to its outcome. The call itself belongs to the
shared `translator_contract::Emittable` trait, not the generated module.

Generated from `fixtures/command-emission.ethos`:

```rust
pub trait Emitted { type Outcome; }
impl Emitted for Command_Data { type Outcome = Outcome_Data; }
```

Written by hand in the crate that owns the emission type (here, the scripted
call in the generator's compiled fixture):

```rust
impl translator_contract::Emittable for Command_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Self::Outcome {
        match self.verb {
            Verb::List => Self::Outcome::Done,
            Verb::Show => Self::Outcome::Refused(2),
        }
    }
}
```

The caller imports the shared trait and calls `command.emit()`. An
outcome carrying nothing binds `()`. Two emissions
carrying the same type would bind it twice and are refused as
`Collision.<type>` at the second.

An emission may carry nothing, as an input may. A bare emission whose
name the file neither declares nor imports is a unit of its own, a
struct of no fields named as the emission is and generated beside the
file's types, so it can bear the shared trait and binds the n-th outcome.
Its variant in `Emission` carries nothing, so its datom is written bare, `Ping`, as a bare output's is (`fixtures/bare-emission.ethos`):

```rust
pub struct Probe {}                                          // from the bare emission Probe
pub enum Emission { Probe, Consume(Consume_Data), Ping }
impl Emitted for Probe { type Outcome = Probed_Data; }        // Probed.[ … ], the first outcome
impl Emitted for Ping { type Outcome = (); }                  // Pong, carrying nothing
```

A bare emission naming a declared or imported type carries that type, as
any bare variant does, and has no unit. The unit is the emission's alone:
an outcome of the same name carries nothing. The unit is a declaration of
the file at its emission, so its name is one a type may take: a bare
emission named `Emission`, `Outcome`, `Emitted` or a derived
name is refused as `Collision.<name>`, and one named as an intrinsic,
`String`, as `Intrinsic.String`. `Emittable` itself is no longer reserved.
`fixtures/command-emission.ethos` is the vision's example, its import
written rooted.

## Open enums

A parenthesis in place of an enum's bracket declares an open enum: an enum
that takes a variant added while the system runs. Protos reads `( )` as the
`Yielding` enclosure of structures, and its children are the variants, read as
a bracket's are; an error inside is located by its path. (Of the
other enclosure pairs Protos reads, `⦃ ⦄` is the map, below; `⟨ ⟩`, `⟬ ⟭`,
`⟪ ⟫`, `‹ ›` and `⦅ ⦆` have no meaning in Ethos and are refused at their path.) The variants in the
parenthesis are held from the start; every variant, a fixed one or an added
one, carries the same one type or nothing; and each fixed variant is an ASCII
capital, then ASCII letters and digits. A word added while the system runs is
a Datom Codec `CamelId`, an uncapitalized word (`weaving`, `ethosOne`), so it
never equals a fixed one. `Added` names the arm every added variant is held in,
so it is never a fixed one.

```
Library
[]
[ Domain.( System )
  Role.( Direction.Domain Design.Domain Code.Domain Audit.Domain Operation.Domain ) ]
[]
[]
```

An open enum only declares and derives. `Role` generates an enum of its fixed
variants and an `Added` arm holding a `datom_codec::OpenEnumAdded`, and Datom
Codec's `OpenEnum` derive gives it its behaviour:

```rust
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash, datom_codec::OpenEnum)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Role { Direction(Domain), Design(Domain), Code(Domain), Audit(Domain), Operation(Domain), Added(datom_codec::OpenEnumAdded<Role, Domain>) }
```

What every open enum shares is Datom Codec's and is never written into a
generated file: the `OpenEnum` trait, `OpenEnumRefusal`, and
`OpenEnumVariants<E>`, the words a Nexus added to one enum, bearing
`OpenEnumRegistering<E>`. `Role::named("Design", Domain::System)` is
`Role::Design(Domain::System)`, a fixed word always its fixed variant, and any
other word an added one; an enum that carries nothing carries `()`. A fixed
value is written as a variant of a closed enum is, `Design.System`. An enum
that carries nothing writes and reads an added word bare, `weaving`, and a
capitalized word that is not a fixed variant is refused. An enum whose
variants carry a type mints no word, since a minted word has no written form
yet: making or reading its added arm is refused
(`OpenEnumRefusal::CarriedMintHasNoForm`). Reading checks the word's form
alone. A crate that declares an open enum depends on
datom-codec with its `rkyv` feature, whether or not its `datom` feature is on.
Ordinary enums are unchanged.

## Matrix

A Matrix has five sections: its imports, the records it keeps, the changes it
makes, the answers to them in the order of the changes, and the types they
carry. Each entry of the records, the changes and the answers declares a type
in place, `Watch.{ FlowId FilePath }`, or names one the file imports or
declares in its types, a bare `Observed`: a record may be of an imported type,
and a change may be answered by one, such as the standard `:process:[ Answer ]`.
A change left without an answer is refused as `Unpaired.<change>`, as an
emission is without its outcome.

```
Matrix
[ :harness:[ Event Observed ]
  :flow:[ FlowId ] ]
[ Watch.{ FlowId FilePath }
  Observed ]
[ Observe.{ FlowId ⟦Event⟧ }
  Recall.{} ]
[ Observation.⟦Changed⟧
  Recollection.⟦Observed⟧ ]
[]
```

What returns for a record kept is the standard `Answer`; what returns for a
change is the `Result` of its answer or `Unremembered`, as what returns for an
emission is the `Result` of its outcome or `Unobserved`. A Matrix of two
sections is refused as `Arity.{ 5 2 }`.

## Process

A Process declares each process as what it is born of, a call, a record or a
process given, whose name it bears and which the file imports or declares; then a
brace of the configured values moved into it at its birth, what it gives, and
what it ends in. A process that ends one way declares no outcome:

```
Process
[ signal:[ Report Reported Changed ]
  memory:[ Watch Observe ]
  library:[ RowCount ]
  emission:[ Follow ] ]
[ Report.{
    []
    [ Reported Watch Observe Changed ]
    Reporting }
  Watch.{
    [ RowCount ]
    [ Follow Observe Changed ]
    Watching } ]
[ Reporting.[ Observed Unremembered ]
  Watching.[ Forgotten Unfollowed ] ]
```

A file alone checks every name it resolves, two processes of one name as
`Collision`, and a brace of fewer than two brackets or more than one outcome as
`Arity`; its module is the types its outcomes carry. `Process`, `Gift`, `Taken` and
`Outcome` are held for the enums over the processes: they, and each process's
positions, are generated when the roots of the Nexus are read together.

## Nexus

`ethos-zero` generates a Nexus from all its root files at once: signal, meta,
memory, emission, any number of libraries and one process, each a module named for
its file, the roots naming each other as siblings, by the stem of the file:
`signal:[ Total ]` is a name of the module `signal`, `library:[ Add ]` a name of
the Library of that stem. A file is its own namespace, so two Libraries of one Nexus
may declare one name: each is its own module, and a Nexus is refused only for two
files of one stem or for a second Process root. Each name is
written from the module beside the importing one, `super::signal::Total` and
`super::library::Add`. A crate holding the modules includes each one a sibling
imports under its stem, beside the others. What a sibling gives is what it
declares (a type, a trait, a variant of an input, an output, an emission or an
outcome, or a record named) and what its root generates (a Signal's `Input` and
`Output`, an Emission's `Emission` and `Outcome`, a Process's `Process`, `Gift`,
`Taken`, `Outcome` and each process's positions). A Process root that names
something no sibling gives, a name imported from a crate, is `Unborn.<name>` or
`Ungivable.<name>` for it. What is imported from outside the Nexus, a contract it
serves beside its own, is declared in a root of the Nexus until imports resolve
across crates.

A process is born of a **call**, a **record** or a **process that gives it**:

| born of | named for | holds | owned by |
|---|---|---|---|
| a call | an input of a Signal, the Nexus's or its meta | `caller: process::Caller`, the input's payload (a struct variant's positions spread), the configured values | the signal process |
| a record | a record of the Matrix | the record's positions spread, or the record as it is where it is not a struct, then the configured values | the memory process |
| a process | a type the Process root declares in its types | that type's positions spread, or the type, then the configured values | the signal process, below its giver |

A name the file declares in its types and also names a process is born of a
process, and nothing else declares it. Anything else is `Unborn.<name>`.

A thing a process gives is an output, a record, a change, an emission or a
process; any other is `Ungivable.<name>`. Each is `Givable`, and what returns
for it is its `Returned`:

| given | its type | returns |
|---|---|---|
| an output | a type the Process module makes: a newtype over what it carries, `pub struct Summed(pub Total)`, or a struct of no fields where it carries nothing; the payload an output declares in place is its own | nothing |
| a record | the record's type | `process::Answer` |
| a change | the change's type | `Result<its answer, process::Unremembered>` |
| an emission | the type it carries (`Follow_Data`, a unit of its own, a carried type) | `Result<its outcome, process::Unobserved>` |
| a process | the type its root declares | its outcome at its end, nothing where it declares none |

The Process root's module then holds, beyond the types it declares: the struct of
each process's positions, `SumProcess`; what each takes, `SumTaken`; and the enums
over the Nexus's processes:

```rust
pub struct SumProcess { pub caller: process::Caller, pub integer_vector: alloc::vec::Vec<i64> }
pub type SumTaken = Adding;
pub struct AddendProcess { pub addend: Addend }
pub type AddendTaken = core::result::Result<super::memory::Addition, process::Unremembered>;
pub enum Process { Sum(SumProcess), Addend(AddendProcess) }
pub enum Outcome { Sum(Summing), Addend(Adding), Unwound }
pub enum Gift { Addend(Addend), Summed(Summed), Overflowed, Add(super::memory::Add) }
pub enum Taken { Adding(Adding), Addition(core::result::Result<super::memory::Addition, process::Unremembered>) }
```

Where one kind of thing returns to a process, what it takes is that type, bare
(`SumTaken`): an enum of one variant is refused, and a wrapper of one type is that
type. Where more than one returns, it is an enum, each variant named for what
returns, the answer or the outcome. The Nexus's `Taken` is the same of all its
processes, and two different types returning under one name are `Collision`. An
output that carries nothing is a bare variant of `Gift`. `Outcome` has a variant
for each process, named for it, carrying its outcome where it declares one, and
`Unwound`, the end of a process with its owner. The module also generates
`Givable` and `From<_> for Gift` for each thing given, `Unwindable` for `Outcome`,
`Ownable` for `Process`, and `Processable` for `Process`, which hands each begin and
take to the `Processable` of its own process, written by hand with
`type Taken = SumTaken`, `type Gift = Gift` and its own outcome (`()` where it
declares none). The Process root's imports that name an input or an output are read
as no type, so an outcome's bare variant named for one, `Configuring.[ Configured
Unremembered ]` beside the output `Configured`, carries nothing.

A module a sibling imports is included under its stem, since the sibling writes
its names as `super::<stem>::<Name>`. A Process root generated as a module named
`process`, which no sibling imports, cannot stand at a crate's root beside the
dependency named `process`, so the crate includes it under another name:
`#[path = "generated/process.rs"] pub mod processes;`.

The standard names the module writes are `process::Caller`, `process::Answer`,
`process::Unremembered`, `process::Unobserved`, and the traits `process::Processable`,
`process::Giving`, `process::Givable`, `process::Unwindable` and `process::Ownable`
with `process::Owner`: the process library holds them (no_std and alloc), and a
Nexus's processes crate depends on it under the name `process`.

Every root's types archive (rkyv) and gate their datom derives behind the
`datom` feature, a Library's and a Matrix's as a Signal's:
any type can cross a wire, and a Nexus compiles its whole contract without
datom-codec. A crate holding generated Rust declares a `datom` feature and
enables it where it textualizes (its CLI); it depends on rkyv always, and on
datom-codec only under that feature (or with datom-codec's `rkyv` feature
where a position holds a `Decimal` or a datom-codec `Error`).
The `flow-contract` test compiles the Flow Nexus's three modules together in
a separate package, with and without `datom`, and sends a value of each root
through rkyv.

A struct position may declare its type in place: `Brief.String`,
`State.[ Running Ended ]`, `Capsule.{ Home.String Login.⟦String⟧ }`.
The type is named by its own name, shares the file's namespace (a second
`Brief` anywhere in the file is a `Collision`), and the position holds it
by name, so its field is `brief: Brief`. It is declared outside any
enclosing identity, and emitted before the struct that holds it.

A head over one type declares a newtype. `LockId.Integer` emits the tuple
struct `pub struct LockId(pub i64)`, with the same archive and optional
datom derives as every other declared type. The name is therefore its own
Rust type rather than another spelling of the type it holds.

An import from a crate starts with a colon, then the uncapitalized namespace
segments, each followed by a colon, then the capitalized name:
`:flow_ethos:message:Type` imports one name, `:protos:[ String Integer ]`
a group (the bare `:protos:` and the bracket beside it), and
`:std:clone:Clonable.Clone` names it `Clonable` where the source calls it
`Clone`. The generated Rust writes the name fully qualified,
`flow_ethos::message::Type`. A crate is trusted as it is written until a
registry of namespaces exists.

An import opening with a word is from a sibling: one segment, the stem of a
file in the importing file's own directory. From the file `signal.ethos` beside
this one:

```
Library
[ signal:[ Input Output ] ]
[ Exchange.{ Input Output } ]
[]
[]
```

The generated Rust writes the name from the module beside the importing one,
`super::signal::Input`. The name is resolved when the file is checked among its
siblings: each must be one the sibling declares or its root generates. A
sibling not beside the file is refused as `UnknownNamespace.<stem>` at its
segment, and a name it does not give as `UnknownName.{ <stem> <Name> }` at that
name, `UnknownName.{ signal Textualisable }`; a name imported twice is a
`Collision`. A source opening with a word of more than one segment,
`tally:signal:[ Total ]`, is refused as `UnknownNamespace.«tally:signal»` even
read alone. In a Nexus the sibling is the module of that stem; `Check`, `Verify`
and `Generate` through the CLI read a sibling the set does not hold from
`<stem>.ethos` beside the file that imports it, for its names alone. A file
actualized from text alone (`Potential<File>`) has no directory: `validate`
and `generate` leave its sibling names unresolved, and `validate_among`
(`Neighbouring`) resolves them against a `Nexus`.

An import may stand where the type is used instead, resolved as one in the
imports is. In a declaration the colon replaces the period: `Topic:custom:Name`
declares `Topic` over the sibling's `super::custom::Name`, in the types section
or in place in a struct; over a crate's name the period stays before the rooted
source, `Topic.:protos:Error`. A field takes a crate's import with its leading
colon: `Failure.{ :protos:Error String }`. A capitalized name before a colon
declares; an uncapitalized one is a source, so `Holder.{ custom:Name }` is a
field of `super::custom::Name`. A position is boxed only
where it closes a by-value cycle: it names, through aliases, `Option` and
`Result` but not `Vector`, a type declared no later than its owner that
reaches the owner by value; in `Twin.{ Twig Twig }  Twig.[ Tip  Grow.Twin ]`
only `Grow` is boxed. Every position that reaches its owner by
any path, `Vector` included, carries `#[rkyv(omit_bounds)]`, and its type
states the serializer, deserializer and validator bounds once, so a
recursive contract archives and restores. The generated Rust writes
every standard name by its core or alloc path, `alloc::string::String`,
`alloc::vec::Vec`, `core::option::Option`, `core::result::Result` and
`alloc::boxed::Box`, so a declaration cannot capture those names and the
module builds with no operating system under it as well as with std: each
generated module opens with `extern crate alloc;`. A variant `Name.{ T1 T2 }` carries a generated
struct `Name_Data` with one field per position.

A field is named for its type alone, in snake case, and never for the
namespace the type comes from: `:protos:Error` gives `error`,
`:nexus:ConfigurationState<OrchestrateNexusConfiguration>` gives
`orchestrate_nexus_configuration_configuration_state`. A constructed type
is named type-first, `⟦String⟧` as `string_vector`, `Option<Lock>` as
`lock_option`, and a map by its key and value, `⦃ Site Port ⦄` as
`site_port_map`. Positions whose names are the same are told apart as first
and second, `Generation.{ String String }` giving `first_string` and
`second_string`, and `Errors.{ :a:Error :b:Error }` giving `first_error`
and `second_error`. Where a field so named still meets another,
`Pair.{ String String FirstString }` giving `first_string` twice, the
later position is refused as `DuplicateField.first_string` at its path; a
head naming the position, `Brief.String`, tells the two apart.

A type or trait declaration is refused when its name is a built-in's, one
`builtins.ethos` declares (`Intrinsic.Result`: the declaration would shadow the intrinsic for every
later reference), or does not begin with a capital (`Case.a`). A declared
type with no finite value, one that reaches itself with no `Vector`,
`Option` or other variant to stop at, such as `S.{ Self }`, is refused as
a `Cycle`. Every generated item carries `#[rustfmt::skip]`, an inline
payload's as much as its enum's.

An enum has two variants or more. An enum of one variant or none is
refused as `LoneVariant.<enum>` at its variants, a declared enum named by
its declaration and an enum a variant declares in place named by that
variant: `Reply.[ Accepted ]` is refused as `LoneVariant.Reply`,
`Never.[]` as `LoneVariant.Never`, and
`Reply.[ Accepted Refused.[ Busy ] ]` as `LoneVariant.Refused`, in every
section's types alike. A root's sections, a Signal's inputs and outputs,
an Emission's emissions and
outcomes, are counted as the root's and may hold one or none; a section
with none generates no enum.

A bare variant whose name is a type the file declares or imports carries
that type: `Failure.[ SyntaxError Unwritable ]` with `SyntaxError` declared
gives `SyntaxError(SyntaxError)`, and with `[ :sema:Block ]` imported,
`Part.[ Block Text.String ]` gives `Block(sema::Block)`. The rule is a bare variant's
alone. A variant with a payload of its own is a variant of that name
carrying that payload, whatever types the file declares, since a Rust
variant and a Rust type are two names: the input `Lock.LockRequest` beside
a declared `Lock` gives `Input::Lock(LockRequest)`, and `Code.String`,
`Code.Code` or `Code.{ … }` in an enum beside a declared `Code` gives
`Code(String)`, `Code(Code)` or `Code(Code_Data)`, in every section alike
(`fixtures/lock-signal.ethos`). A name a root implies, a Signal's `Input`,
is generated beside the file's own names, and no bare variant carries it.

A variant that declares its payload in place names a derived type:
`X.{ … }` or `X.[ … ]` in an enum gives `X_Data`. Derived names are unique
across the whole file: where two enums each declare an `X` in place, each
payload is named for its enum instead (`P_X_Data`, `Q_X_Data`), and a payload
declared inside a derived enum carries that enum's name as its stem
(`Y_Data_X_Data`). An authored name equal to a derived name is refused as a
`Collision` at the authored declaration.
Generated generic parameters similarly move from `A`, `B`, and so on only
when one would capture an authored type reference.

## Stream

`Stream` is a built-in, declared in `builtins.ethos` and known without import, and takes
exactly two types: the state a stream opens with and the change it then
carries, `Stream<⟦Pane⟧ Changed>`. It is answered as a stream: one
subscription, then frames. The signal library holds its two Rust types,
`signal::Frame<State, Change>`, an archived and datomizable enum
`Opened(State) | Changed(Change) | Lagged(State) | Ended(Ending)`, and
`signal::Stream<State, Change>`, the live stream of frames, never archived.
A crate holding a Signal with a stream output depends on that library under
the name `signal`.

A `Stream` stands in two places. One is the whole payload of a Signal's
output: `Signal [] [ Subscribe ] [ Subscribed.Stream<⟦Pane⟧ Changed> ] [ … ]`.
The `Output` holds one frame of it,
`Subscribed(signal::Frame<alloc::vec::Vec<Pane>, Changed>)`, with the derives
every `Output` bears, so each frame on the wire is one `Output`. The other is a trait capability's yield, where its
types may be the trait's associated types:
`Publishing.{ [] [ State Change ] [] [ open.{ [ State ] [ Stream<State Change> ] } ] }`
gives `fn open(&self, input: Self::State) -> signal::Stream<Self::State, Self::Change>`
(`fixtures/publishing-trait.ethos`). A `Stream` anywhere else is refused as
`Placement.Stream` at its path: in a field, an alias, a variant's payload in
any root's types or in an Emission's sections, a Signal's
input, and inside another type's arguments, `⟦Stream<…>⟧`,
`Option<Stream<…>>` and a `Stream` among a `Stream`'s own arguments among
them; an output's payload declared in place, `Watched.{ Stream<…> }`, holds
it as a field and is refused too. `Stream<String>` is refused as
`Arity.{ 2 1 }`. The retired block form `Name.Stream.( … )` is no type: it
is refused as it is read, `Expected.Reference` at `Stream.( … )`.

Where an output answering an input is a `Stream`, that input's capability
yields the live stream or the refusal, and the file generates `Answer`, an
enum deriving nothing: `Once(Output)` for every answer given once, a refusal
among them, and one variant per stream output answering an input, named as
that output and holding its stream (`fixtures/stream-signal.ethos`):

```rust
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<alloc::vec::Vec<Pane>, Changed>),
}
pub trait Answering {
    fn launch(&self, launch_request: &LaunchRequest) -> core::result::Result<FlowId, Output>;
    fn subscribe(&self) -> core::result::Result<signal::Stream<alloc::vec::Vec<Pane>, Changed>, Output>;
}
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Launch(carried) => Answer::Once(nexus.launch(carried).map_or_else(|refusal| refusal, Output::Launched)),
            Input::Subscribe => nexus.subscribe().map_or_else(Answer::Once, Answer::Subscribed),
        }
    }
}
```

`Answer` carries `#[allow(clippy::large_enum_variant)]`: an answer given
once is the wire's `Output`, held whole. A stream output that answers an
input and is named `Once` would meet `Answer::Once` and is refused as
`Collision.Once` at its name; one named `Answer` gives `Answer::Answer`. A
stream output past the last input is a reaction: its frame is an `Output`
as any stream output's is, and no `Answer` variant holds it.

## Traits

A trait is the bearer of capabilities: `Name.[ capabilities ]`, or
`Name.{ [ supertraits ] [ associated types ] [ CONSTANTS ] [ capabilities ] }`.
A capability's separator says who is called: `.` takes `&self`, `!` takes
`&mut self`, `:` takes no self. `name.[ Yield ]` yields alone;
`name.{ [ inputs ] [ Yield ] }` takes inputs; an empty yield bracket, `name.[]`
or `name.{ [ inputs ] [] }`, yields nothing, and the method returns unit
(`after!{ [ Event ] [] }` gives `fn after(&mut self, input: Event);`).

A capability speaks in `Self`, its trait's parameters, other traits and, for
now, concrete types.
A declared trait in an input becomes a parameter of the generated method,
bounded by that trait; an imported name in an input is assumed to be a
trait. A concrete type in an input is taken as that type. Parameters are
lettered from `N`:

```
Resolvable.[ resolve.{ [ Textualizable ] [ Self ] } ]
; -> fn resolve<N: Textualizable>(&self, input: N) -> Self where Self: Sized;
```

Where an associated type of the trait is already bounded by that trait
(`Streamable.{ [] [ Item<Textualizable> ] [] [ push!{ [ Textualizable ] [ Self ] } ] }`),
the input is that associated type, `Self::Item`. `Self`, a parameter of the
trait's head, and an associated type named directly stay as they are. A
concrete type in an input (`String`, `⟦Self⟧`, a declared type) is
written as that type (`resolve.{ [ Rec ] [ Self ] }` gives
`fn resolve(&self, input: Rec) -> Self`). An imported name says nothing of
its role, so in an input it is taken as a trait. A yield may name a concrete type; a
declared trait in a yield is a method parameter too (`make:[ Textualizable ]`
gives `fn make<N: Textualizable>() -> N`).

The flat declaration budget applies to a Library's types section: it refuses
more than 512 type declarations. The other roots retain their structural reader
bounds and are not counted against it.

## Maps

A map is `⦃ Key Value ⦄`, in Protos's `Ceremonial` enclosure, sorted by key and
holding each key once. Where a type is used it is written bare; `Name.⦃ Key Value ⦄`
declares a map type, which generates a newtype over the Rust map as a named
vector does. Each of `Key` and `Value` is a type reference, or a declaration in
place, declared as it is where a vector's element or a struct's position is
(`Locks.⦃ LockName.String LockId.Integer ⦄`). Exactly two are held; any other
count is refused as `Arity.{ 2 <count> }` at the enclosure, `⦃ ⦄` among them.
The generated Rust is `alloc::collections::BTreeMap<Key, Value>`; its datom,
which Datom Codec writes, is each key's one word headed on its value,
`⦃ build.42 deploy.43 ⦄`.

```
Library [] [ Locks.⦃ LockName.String LockId.Integer ⦄ ] [] []
```

```rust
pub struct Locks(pub alloc::collections::BTreeMap<LockName, LockId>);
```

A key is a type whose datom form is one bare word: `String`, or a newtype over
it, through any number of newtypes the file declares. Ethos Zero checks what it
can see: a key that resolves to anything else, an `Integer`, a vector or a map,
a struct, an enum, an open enum, or a type with arguments, is refused as
`MapKey.<type>` at the key (`⦃ Integer String ⦄` is `MapKey.Integer`). A key it
cannot see through, a name imported from a crate or a parameter, is left to the
Rust bound, `datom_codec::Keying` on the key.

Every newtype over `String`, directly or through other newtypes, gets what a
map needs of its key, whether or not a map in its own file uses it, so a map in
another crate can be keyed by it: its archive is ordered, as an archived map
asks of a key, and under the `datom` feature, with the datom derives, it bears
Datom Codec's `Keying`, its word delegated to the type it is a newtype over. A
newtype over an opaque imported type gets the same only where a map in its file
keys by it, in a declaration or in a trait's capability inputs and yields or
associated constants, its newtype chain followed down to the import: that use is the only
evidence its type is a key. Since `Keying` is `Ord`, that newtype also derives
the native orderings (`PartialOrd`, `Ord`, and no `Copy`), which rest on the
imported type's own. A numeric newtype and a newtype over any other
imported wrapper get neither.

```rust
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LockName(pub alloc::string::String);
#[cfg(feature = "datom")]
impl datom_codec::Keying for LockName {
    fn as_word(&self) -> &str { datom_codec::Keying::as_word(&self.0) }
    fn from_word(word: &str) -> Self { Self(datom_codec::Keying::from_word(word)) }
}
```

A key that is `String` itself is no newtype and bears nothing more. A map
prints as it reads, its spaces kept inside the enclosure (`⦃ String Integer ⦄`);
with headed elements, as `LockName.String` is, Protos's print hangs them like
a brace's. `fixtures/map-locks.ethos` generates into `tests/generated/`, where
its datom round-trips and archives, and the `map-without-datom` Nix check
builds it with no datom-codec in the graph. `fixtures/nexus/keyed-locks` holds
four Libraries: `keys` declaring `LockName.String` and no map, `locks`
declaring a map keyed by it from `keys`, `wrapped` a local newtype over it that
a declared map keys by, and `lookup` one that only a trait capability's yielded
map keys by; the `keyed-contract` Nix checks build
them together, with no datom-codec and with `datom`, where the map reads
from datom text and archives.

## Print

Write a vector as `⟦T⟧`. `Vector` is not a built-in name, so a written
`Vector<T>` is refused as `Undeclared.Vector` like any undeclared name,
unless the file declares or imports a `Vector` of its own, which keeps its
name and angled arguments. Other angled arguments stay tight against
the name they qualify, as in `Option<Event>`. Actualization reads the
authored structure without checking; unchecked printing is not a syntax
migration.

A white bracket in a data definition may declare its one element in place:
`Topics.⟦Topic.String⟧` is the same declaration as
`Topic.String` followed by `Topics.⟦Topic⟧`. The element is a file-wide
type, not an anonymous payload, and reserves its name just as the split
form does. The emitted Rust types, Datom and archive layout agree.

Braces and ordinary or white square brackets expand vertically when they
have multiple elements and at least one element is headed or is itself a
non-empty enclosure of those three shapes. Under a head, the opener stays on
the head's line and the elements follow on the lines beneath, two spaces in
from the column where the head starts; without a head they align under the
first. The closer ends the last element's line. Leaves stay on one line,
one space apart. Empty enclosures are tight. A file prints in the sweet
form, its root's head on the first line and each section on its own line.
Comments are not printed.

```
Matrix
[ flow:[ FlowId Voice Event ] ]
[ Flow.{
    FlowId
    Voice
    State.[ Running Ended ]
    ⟦Event⟧ } ]
[]
[]
[]
```

The layout is Protos's canonical print (`protos::Textualizable`).
`Printable::print` lays out an authored `File` or `protos::Protos`
without validating it. A valid file's built-in vectors are already white.
The four Flow Nexus fixtures under `fixtures/print/` round-trip
byte-for-byte through the structural print. The no-argument CLI prints
its own white-bracket `ethos-zero.ethos`.

File ascent projects the File directly into its `protos::Protos`
structure; it does not textualize and parse the result again.

## CLI

```
ethos-zero 'Generate.{ [ /abs/signal.ethos /abs/memory.ethos /abs/process.ethos ] /abs/out-dir }'
# -> Generated.{ [ /abs/out-dir/signal.rs /abs/out-dir/memory.rs /abs/out-dir/process.rs ] [] }
ethos-zero 'Verify.[ /abs/signal.ethos /abs/memory.ethos /abs/process.ethos ]'
# -> Verified.[ /abs/signal.ethos /abs/memory.ethos /abs/process.ethos ]
ethos-zero 'Check./abs/file.ethos'
# -> Checked.[ /abs/file.ethos ]
# -> Rejected.{ /abs/file.ethos { 4 19 } Conceptual.{ [ 1 1 0 1 1 ] Undeclared.Bogus } }
ethos-zero 'Check./abs/other.ethos'
# -> Checked.[ /abs/other.ethos ]
```

`Generate` takes the root files of one directory together and writes a module
for each, named for its file stem with `.rs`, in the order the files were given.
`Verify` takes the same root files of one Nexus and reads them exactly as
`Generate` does, then verifies the Nexus once, as `Generate` does before it
assembles: duplicate stems, the one Process root, the Process `describe` and
the siblings across the set. It assembles and writes nothing, takes no
directory, and answers `Verified` with the paths in the order given, or the
same `Rejected` naming the failing file. `Check` validates exactly one file,
deliberately, and writes nothing. A sibling a file imports that the query does
not name is read from `<stem>.ethos` beside that file, for its names alone, and
neither checked whole nor written; a sibling that is not there is
`UnknownNamespace.<stem>`, and one that does not read is rejected naming its own
file. Check several files with separate calls, not a vector; the `Checked` reply
keeps its existing vector shape. A rejection from any of the queries names the
file, the line and column of the error (counted from one), and the error. A
rejected `Generate` creates no directory.

When repinning callers from older versions, replace `Check.[ /abs/file.ethos ]`
with `Check./abs/file.ethos`. In particular, the Protos and Datom Codec
checked-anatomy scripts need this change if their generator pin is updated.

One inline datom value, no flags; every reply is a value of the
contract's `Response`, written on one line. With no argument, `ethos-zero` prints its own
ethos in the canonical print.

### The configuration

The operator's limits are not the caller's to choose, and the CLI holds no
default. Every run, the zero-argument one too, first reads one `InputLimits`
datom, before it reads the request, from

```
<XDG_CONFIG_HOME, else $HOME/.config>/nexus/ethos-zero.datom
```

found as the Nexus clients find theirs: an empty `XDG_CONFIG_HOME` is an unset
one, and the configuration home must be absolute. The file is one datom of
three integers, in this order, the contract's `InputLimits`:

```
{ 4096 4096 4096 }
; request nodes, reader nodes, maximum depth
```

The request may hold that many nodes (`datom_codec::Budget.remaining`), the
reader may visit that many structural nodes (`protos::ReaderBudget`), and the
request may nest that deep (`Budget.maximum_depth`); a request over a limit is
answered `Malformed`, as before. A limit is a count, so a negative one is
refused. These limits
bind the request argument alone; the files `Generate`, `Check` and `Verify`
read are bounded by Protos and Datom Codec. The file itself is read within its
own length, since a datom has no more nodes, and nests no deeper, than it has
bytes, so no bound is chosen for it. CriomOS-home seeds the file with
`{ 4096 4096 4096 }`.

A configuration that cannot be used is refused as a `ConfigurationRefusal`,
written on one line to standard error with exit code 2, as the Nexus clients
write theirs; nothing is written to standard output, and the request is not
read:

| refusal | when |
|---|---|
| `Missing.<path>` | the file is absent |
| `Invalid.{ <path> <datom_codec::Error> }` | the file does not read as `{ Integer Integer Integer }` |
| `OutOfRange.{ <path> <InputLimits> }` | a limit in the file is negative, or more than this machine can count |
| `Unopened.{ <path> «<io error>» }` | the file is there and cannot be read (a directory, a permission) |
| `Unlocated.«<reason>»` | neither `XDG_CONFIG_HOME` nor `HOME` is set, or the configuration home is not absolute |

The replies of a request stay on standard output, with exit code 1 on a
failure. The library, and a `build.rs` that uses it, read no configuration.

## Gates

`cargo test` locally; `nix flake check` is the durable gate (build,
test, fmt, clippy, doc, the no-free-functions and no-inherent-methods
guards, and the dependency ethos declarations read by the built tool). A
derivation has `HOME=/homeless-shelter` and no `XDG_CONFIG_HOME`, so each check
that runs the CLI sets `XDG_CONFIG_HOME` to `checks/configuration`, which holds
the committed `nexus/ethos-zero.datom`; the CLI tests write their own file into
a temporary directory.
Each Nix derivation applies an 8 GiB virtual-memory limit inside its
builder.
