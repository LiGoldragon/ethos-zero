# Upgrades

How to deploy each breaking change of ethos-zero.

## 52.0.8: an applied handwritten head enters once

A type that names `ConfigurationState<Settings>` takes in the digest of that
application alone. The handwritten head takes in the digests of its wire
arguments; the namer no longer takes them in a second time. Heads built in or
below Signal still stand in the print, and their arguments enter as before.
The separate handwritten-argument cycle check is unchanged.

When repinning, bring any handwritten applied head's `Contracted` impl into
this form in the same move. Regeneration can change the namer's digest, a
greeting which reaches it, or the digest heading a signal file. A Nexus
whose Matrix digest moves must carry its Matrix upgrade. Ethos Zero has no
Matrix of its own.

## 52.0.7: nothing to upgrade

The cycle check records separately what a handwritten head enters through its
arguments. That check does not depend on the separate argument entry in the
generated digest. Generated Rust is unchanged.

## 52.0.6: a visible digest cycle through a handwritten head is refused

An application such as `Kept<Chain>` in `Chain` is rejected before generation,
at `Kept`. Cycles visible only to Rust are still left to Rust. Generated
digests for admitted contracts are unchanged.

A handwritten applied type includes its wire arguments' digests in its own
digest, as the 52.0.5 fixture shows. The fixed-head guidance in 52.0.2 below is
historical. This release still took in the arguments separately; 52.0.8
removes that duplicate entry.

## 52.0.5: nothing to upgrade

The compiled digest fixture gives `Kept<C>` a digest of its Library declaration
with `C`'s digest inside, following Design Ethos's applied-type-digest 0.3.0.
Ethos Zero's generated composition has not changed.

## 52.0.4: nothing to upgrade

The generated Rust is 52.0.2's. The compiled digest check writes each digest
borne by hand from a source in the form a generated declaration is digested
in, the one type of a Library: `of_source("Library\n[]\n[ Kept<Kept>.{ Kept } ]\n")`
(applied-type-digest 0.2.0). A consumer that bears a digest by hand writes
its source so, never a bare number.

## 52.0.3: nothing to upgrade

The generated Rust is 52.0.2's. The arguments of an applied head are written
only for a head that gives a digest, and the tests cover a head under a
built-in, given a vector or a sibling's type, and in an implied enum's
variant (audit x79a).

## 52.0.2: an applied type's head enters the digest

A type applied to arguments names its head before its arguments
(ethos-digest 0.3.1, "each type it names"; applied-type-digest 0.1.0). A
head of another crate, or one written by hand, is reached by the digest it
bears, given the arguments it is applied to:
`Metadata.ConfigurationState<Settings>` composes
`<::nexus::ConfigurationState<Settings> as ::signal::Contracted>::CONTRACT_DIGEST`
and then Settings's, where 52.0.1 composed Settings's alone. A head built in,
`Option`, `Result`, `Stream`, or of a layer below Signal, stands in the print
as before.

To upgrade: the head must bear `::signal::Contracted` for the arguments it is
given, or the generated code does not build. A generic head bears a digest
of its own declaration, the same whatever it is given, with no bound on its
arguments: `impl<C> Contracted for ConfigurationState<C>`. The digest of every
type that applies such a head moves, and with it the greeting of any Signal
that reaches it and the digest at the head of any signal file that holds it:
a Matrix written before is refused, so a Nexus moving to 52.0.2 carries the
upgrade of its Matrix format. A type that applies no head written by hand or
of another crate keeps its digest.

## 52.0.1: a cross-file cycle is located in its file

A type cycle across two files is refused at a path that begins with the
file's body, as every other refusal's does: `Cycle.Alpha` at `[ 1 1 0 0 ]`,
and `Cycle.Ask` at `[ 1 1 0 0 ]`, where 48.0.0 to 52.0.0 gave `[ 1 0 0 ]`,
which `Rejected` located in the section before. A test that compares the
path changes. `Handwritten` lists every name written by hand that the file
uses; only one a declaration names needs its `Contracted` impl.

## 52.0.0: a bare emission named for a built-in is refused; `OmittedImport` is `Handwritten`

- A bare emission named for a built-in type, `Emission [] [ Integer ]
  [ Counted ]`, is refused as `Conceptual.{ [ 1 1 0 ] Import.Integer }`, as
  one named for a type brought in is (ethos-emission 0.5.0). It generated
  `Emission::Integer(i64)` and `impl Emitted for i64`; give it a head of its
  own, `Count.Integer`, which generates `pub struct Count(pub i64)` bearing
  `Emitted`, and rename its datom head.
- The Rust names of the hand-written list change: `OmittedImport` is
  `Handwritten`, and the `omitted` field of `Generated` and of an assembled
  `Module` is `handwritten`. In the CLI contract, `OmittedImport` is
  `Handwritten` and `Generated_Data`'s second field is `handwritten_vector`;
  its datom text is unchanged. A name in the list is written by hand; one a
  declaration names bears its `Contracted` by hand, as since 51.0.0.
- A type cycle across two files that runs through a Signal's implied `Input`
  or `Output`, or an Emission's, is refused at the variant that names across,
  `Cycle.Ask` (at `[ 1 1 0 0 ]` since 52.0.1), where it was refused at the file's head as
  `Cycle.Input` at `[]`.

## 51.0.0: every type bears its own digest; the greeting is borne apart

ethos-digest 0.3.0, on Signal 17.0.0 (signal 2289bed), which splits the
greeting out of `Contracted` into `::signal::Greeting`.

- A Signal's `Input` now bears its own digest as `CONTRACT_DIGEST`, the same
  wherever it is named. The greeting is generated apart:
  `impl ::signal::Greeting for Input { const GREETING = composed(Input's
  CONTRACT_DIGEST, &[Output's]) }`. Repin `signal` to 17.0.0 first; bring
  `::signal::Greeting` into scope where `Input::greeting()` or
  `Input::receipt(..)` is called, and read `Input::GREETING` where code read
  `Input::CONTRACT_DIGEST` as the greeting. The greeting's value does not
  change; the digest of every type that names an `Input` does.
- A type named by a declaration that no Ethos file of the generation
  provides (a `:crate:` name in the omission list) is reached by
  `<crate::… as ::signal::Contracted>::CONTRACT_DIGEST`: it bears its digest
  by hand, and a module naming one that bears none does not build. Write the
  impl by hand beside the type.
- "Already entered" is on the current path, as before.

## 50.0.0: a file with every section empty prints as its head alone

A file whose sections are all empty now prints as its head alone, `Library`,
where it printed `Library\n[]` (ethos-trailing-sections 0.1.1). It still
reads either way. A committed canonical print of such a file, or a test that
compares one, changes.

## 49.0.0: a bare emission named for a type brought in is refused

A bare emission is a unit of its own, or the type its own file declares
under that name (ethos-emission 0.4.0). One named for an imported type,
`Emission [ :herdr:Pane ] [ Pane ] [ Shown ]`, is refused as
`Conceptual.{ [ 1 1 0 ] Import.Pane }`: give it a head of its own,
`Show.Pane`, which generates `pub struct Show(pub herdr::Pane)` bearing
`Emitted`, and rename its datom head. `Problem` gains `Import.String`, after
`UnknownName`.

## 48.0.0: types that reach each other across two files are refused

Read together, by Generate, GenerateCrate or Verify, two files whose types
reach each other (`A.{ Option<B> }` in one, `B.{ ⟦ A ⟧ }` in the other) are
refused as `Conceptual.{ <path> Cycle.<name> }`, at the first type that names
across (ethos-cycle 0.1.0). Before, they generated and overflowed rkyv's
bounds at compile time. Move the types of such a cycle into one file. Two
files that import from each other with no cycle of types between them are
still read.

## 47.0.0: a type of a layer below Signal bears no digest

A type imported rooted from `:protos:` or `:datom_codec:` is no longer reached
through `<… as ::signal::Contracted>::CONTRACT_DIGEST` (ethos-digest 0.2.0):
its name stands in its namer's print, as `:std:`, `:core:` and the built-ins
do. A module carrying `:protos:Error` now compiles without a `Contracted` for
it, and the digest of every type that names such a type moves.

- A crate generated before 45 bears no `Contracted`, so a crate whose types
  name types of it repins after it: that crate is regenerated at 45 or later
  first.
- A type naming a sibling's `Input` whose own payloads name `Input` again now
  enters Input's group in place, so its digest moves; no other digest does.

## 46.0.0: an outcome is a variant of `Outcome` again

Only an emission is a type of its own name (ethos-emission 0.3.0). An
outcome is a variant of `Outcome`, as before 44.0.0, and generates no type of
its name: its payload declared in place is the inline type `<Name>_Data`.

- From 44.0.0 or 45.0.x: `Resolution` becomes `Resolution_Data` where it was
  declared in place (`Resolution.[ … ]`); an outcome written with a payload,
  `Printed.Integer`, is no longer a newtype: `Emitted::Outcome` and the
  `Outcome` variant carry the payload itself, `i64`. A bare outcome with no
  type of its name is no longer a unit struct: its emission's
  `Emitted::Outcome` is `()` again, and its variant carries nothing.
- From 43.0.0 or earlier: emissions keep 44.0.0's change, each a type of its
  own name (`Resolve_Data` becomes `Resolve`, `Herdr.HerdrCommand` the newtype
  `Herdr(pub HerdrCommand)`, `impl Emitted for Herdr`); outcomes are as they
  were, `Resolution_Data`.
- An outcome may bear the name of its emission (Flow's `Herdr.HerdrCommand`
  with `Herdr.ProcessReply`), of a trait written by hand, or `Outcome`. Two
  outcomes of one name are still refused as `Collision`.
- An emission over a type of the file, `Herdr.HerdrCommand`, is no longer
  refused as `Wrapper`.
- The Datom of an emission or an outcome does not change.

## 45.0.0: each type carries its digest

The file-level `pub const DIGEST` is gone. Every type a Library, Signal,
Matrix or Emission generates implements `::signal::Contracted` with its own
`CONTRACT_DIGEST`, so a crate generating a Matrix or an Emission now depends
on `signal` as a Library's or Signal's did.

- Replace a use of `<module>::DIGEST` with the digest of the type meant:
  `<Type as signal::Contracted>::CONTRACT_DIGEST`. A hand-written
  `Handshake::composed(.., &[module::DIGEST, ..])` that named a namespace
  composes the types it reaches instead.
- A Signal's greeting is now the digest of its `Input` and of its `Output`,
  borne by `Input`; `Input::greeting()`, `receipt()` and
  `contract_digest()` keep their shape. Remove a hand-written
  `impl Contracted for Input`: the generated one would collide with it.
- Every greeting moves; both ends of a connection repin together. A type a
  Signal's `Input` and `Output` do not reach no longer moves its greeting.
- A type of another crate is reached by its own `Contracted` impl, so a
  crate whose generated types carry a type of another Ethos crate repins
  after that crate. A carried type no Ethos release generated, such as
  `protos::Error` at Protos 0.37, has no impl, and the module does not
  compile until it has one or the import names an Ethos-declared type.
- `GenerateCrate` takes bindings of two: `{ stem namespace }`. Drop the
  third, the namespace of the file's own digest.

## 44.0.0: an emission and an outcome is a type of its own name

Each emission and outcome now generates a type of its own name, which bears
its outcome. Rename in hand-written code: `Resolve_Data` becomes `Resolve`,
`Resolution_Data` becomes `Resolution`, and `impl Emittable for Resolve_Data`
becomes `impl Emittable for Resolve`.

- An emission or outcome written with a payload after a dot, `Print.Output`
  or `Printed.Integer`, is now a newtype: `pub struct Print(pub Output)`.
  `Emitted` is implemented for `Print`, no longer for the carried type, and
  an `Outcome` variant carries the newtype: `Outcome::Printed(Printed(7))`.
- A bare outcome with no type of its name is a unit struct, and an
  emission's `Emitted::Outcome` is that unit, no longer `()`.
- An outcome may not be named `Outcome`, the enum of the outcomes: rename it
  (`Outcome.[ Done Refused.Integer ]` becomes, for example,
  `Observation.[ Done Refused.Integer ]`). An emission and an outcome may
  not share a name.
- Two emissions may carry one type; that is no longer refused.
- A bare emission naming a type the file declares or imports is still that
  type, and a unit's variant is still written bare: the Datom of an
  emission or an outcome does not change, except that a payload-less
  outcome stays bare and a renamed outcome takes its new head.

## 43.0.0: the empty sections at a file's end are not written

A file may leave its trailing empty sections unwritten; they read as empty.
Nothing a consumer wrote stops reading. The canonical print omits them, so
a Library or Signal whose file ends in `[]` prints differently, and its
contract digest, and so the greeting of a Signal that reaches it, moves.
Both ends of a connection move together. Reprint a source checked as
canonical (`Library [] [ T.Integer ] [] []` becomes `Library [] [ T.Integer ]`).

## 42.0.0: a variant takes its type by name

Replace an explicit self-spelling such as `Lock.Lock` with bare `Lock`.
An unqualified repeat with no arguments is now refused as
`Expected.Variant` at the payload. A variant with no type of that name
is still a unit, and an explicitly different payload still works.
A bare built-in data type such as `String` now carries that type; a trait
such as `Sized` does not. The Datom spelling of an existing carried value
does not change. A migrated Library or Signal can have a different
contract digest because its authored source is different.

## 41.0.1: the pinned stage-0 is intentional

There is no consumer migration or greeting change. The compiler continues
to build its internal error and CLI modules from the projections generated
by Ethos Zero 39.0.0. Protos and Datom Codec carry no contract digest.
The [compiler architecture](README.md#how-the-compiler-builds-its-own-contracts)
explains the dependency direction; no lower-layer digest release is planned
without a live contract that needs one.

## 41.0.0: local imports name declarations; a cycle has one digest

Supply the crate's Signal and Library sources together. `Generate` keeps
its input shape. By default, a file provides its names at its Rust module
path: `public-payload.ethos` supplies `:crate:public_payload` (hyphens
become underscores). The output file is still `public-payload.rs`, and a
binding still names the source stem `public-payload`. A matching filename
alone is not a declaration.
For re-exports, give `GenerateCrate` the same generation plus a binding
list. Each triple is **file stem, namespace exposing its names, namespace
exporting this file's own DIGEST**. An explicit binding replaces the
stem default for its file; repeat the stem to expose another namespace.
Use the file's own constant, not an aggregate that depends on the importer.

```datom
GenerateCrate.{
  { [ /src/protos.ethos /src/protos-kinds.ethos ] /out }
  [ { protos «:crate» «:crate» } ] }
```

This illustrates source resolution: the Protos anatomy declares Protos,
Error and ReaderBudget, so the generated kinds compose `crate::DIGEST`
once. It does not mean the published Protos crate exports that constant. In contrast,
a placement file that imports a hand-written PlacePreparationError from its
own Rust namespace has no edge for that name, even if the Rust namespace
glob-re-exports the generated module. The name is already in the importing
file's canonical text. The generator does not hash Rust, fabricate a
constant or refuse the missing declaration.

Every successful generation now answers `Generated.{ [ written-paths ] [
omissions ] }`. Each omission is a triple **source path, authored namespace,
original name**. A missing name is reported once per importing file,
in first-use order, including names in qualified uses. Unchanged ordinary
external and sibling paths keep their previous order. Rust callers use
`Nexus::assemble_in(&[DigestBinding { stem, namespace, digest }])`;
`File::generate()` returns `Generated { rust, omitted }` and assembled
modules also carry `omitted`. Standalone generation has no other crate
files or root export map: use the Nexus API for linked files.

For Flow, pass library, delivery and message together. Bind library and
delivery at `:crate` to `:crate:generated:library` and
`:crate:generated:delivery`; bind message at `:crate:message` to its own
module. This distinguishes root Message from message::Message without
changing the Ethos. Every member of a strongly connected component gets
the *same* digest. For a multi-file component the source hash is FNV-1a
over (stem length, stem bytes, canonical text length, canonical UTF-8)
for each member in increasing stem order; lengths are little-endian u64.
Outside edges follow member order, then authored order, once per target;
inside edges are not Rust constant references. A one-file component keeps
40's source hash. Regenerate dependent modules together before a consumer
repin. This release changes no running peer.

## 40.0.0: a greeting includes the wire types its contract imports

**Breaking at the greeting, not in the frame layout.** Every generated
Signal and Library now exports `DIGEST`. A generated Signal's `Input`
implements Signal 14's `Contracted` with that digest. The calculation
includes the whole file and the whole of each imported namespace,
transitively, even if only one of its types is used. A qualified name at
a use site counts just as an import does. Edges are taken once in first
source order, except rooted `:std:` and `:core:`. Reformatting or adding
comments does not change the result.

`DIGEST` is now reserved in Signal and Library roots: declaring it is
refused as `Collision.DIGEST` at the authored name rather than generating
Rust that collides with the constant. Rename such a declaration before
regenerating. Other root kinds do not acquire this reserved name.

**At your next repin**, move from the leaves of your contract graph toward
the Signal that greets:

1. Pin the Signal 14 API in every crate compiling the generated modules.
   The crate must be accessible as `::signal`, including on the
   datom-disabled side. Signal itself needs `extern crate self as signal;`
   when it takes this generator. The production compiler has no dependency
   on Signal.
2. Regenerate imported Libraries first. Expose the constant at the path
   used in the contract (`:nexus:Unobserved` needs `::nexus::DIGEST`;
   `library:Reading` needs `super::library::DIGEST`). If that path
   re-exports one generated namespace, re-export its constant too. If it
   combines several generated namespaces, **define `pub const DIGEST` at
   the combined path**, using `Handshake::composed` with the digest of
   each contributing namespace in declaration order. This explicit item
   shadows the ambiguous glob imports. Picking just one module's constant
   would compile but leave changes to the others out of the greeting.
   Signal 14's crate root already covers both its Signal and its Library.
   As of 41, a literal `:crate:` import of a hand-written declaration adds
   no digest edge and is reported by name. Do not supply a stub digest.
   This exception does not apply to external or sibling imports.
3. Regenerate and check in the pair's contracts, including its call files.
   Remove the duplicate hand-written `Contracted` impls, `CONTRACT_SOURCE`
   constants and greeting overrides that existed only to hash source.
   Use `Input::CONTRACT_DIGEST` (with `Contracted` in scope) or
   the module's `DIGEST`. Update tests/fixtures that pin a greeting value.
4. Move both ends together: daemon, translator, CLIs and outside clients.
   A peer on the old source-only digest and one on the new composed digest
   do not greet. `Greet` and `Greeted` keep their wire shape; this does not
   require a Matrix migration. No consumer is moved by this compiler release.

| Consumer | Work at its own move |
|---|---|
| Shared types | Publish digests for `nexus`, the translator's shared namespaces, `harness-nexus-library`, `flow-ethos` and `listener-library` before contracts that import them. |
| Curriculum | Regenerate both contracts and the daemon's bindings; recompute restart-driver greeting expectations. |
| Communication | Move the public contract before the meta contract that imports it, then the daemon and clients. |
| Orchestrate | Regenerate both contracts and call files. Move the lock client with the daemon. |
| Listener | Move listener-library first, then both contracts, call files and the daemon. |
| Capsule | Regenerate both contracts and core-meta. Drop the one-level `carrying!` concatenation and revise digest-pinning tests. |
| Codex Harness (line A) | Wait for the harness library, flow-ethos and nexus digests, then move its contracts and peers. |
| Belief | Unify its mixed contract and nexus revisions before regenerating the contracts and call files. |
| Flow and Energy | Replace Flow's hand-written Library-only greeting. Include delivery/message through their imports. Move the daemon with every Flow client, MCP, the harnesses and Energy's Flow translator. |
| Lojix and Claude Harness | For sockets without a greeting, emitting an impl does not start negotiation. Adopt the greeting at both ends when moving the contract. |
| Book | Use the generated greeting from its first contract. |

**Compiler bootstrap.** Protos and Datom Codec at the compiler's current
pins do not export a digest. Only the compiler's own already-generated
`src/error.rs` and `src/ethos-zero.rs` stay at 39.0.0; the bootstrap check
compares both byte-for-byte against that released compiler. They are not
greeting contracts. The 40.0.0 generator does not special-case their
sources: generating either Library still emits its digest. The pinned
stage-0 remains the intended architecture, as recorded in 41.0.1.
The ordinary scalar fixture likewise requires the real `::protos::DIGEST`
when compiled; this release does not add it to Protos.

## 39.0.0: Emittable belongs to translator-contract

Breaking for Rust code that names an Emission module's `Emittable<Translator>`.
Ethos Zero no longer declares that trait or provides it to sibling roots. It
still generates `Emission`, `Outcome`, `Emitted` and every positional
`impl Emitted`. No enum variant, payload, Datom spelling or archived layout
changes in this release. `Emittable` is no longer a reserved declaration
name. The generator adds no translator dependency to its output.

**When to move:** keep your current pin until your next Ethos Zero upgrade.
At that upgrade regenerate the Rust, including any committed copies. If you
only used the types or the outcome bindings, that is all this change needs.
If you used the removed trait, migrate the impls **and** the call sites in
the same consumer release. Use the real `translator_contract::Emittable`
(trait in `translator-contract` 0.2.0), not a local copy or re-export of the
old trait. For example, where the payload is owned here:

```rust
impl translator_contract::Emittable for Command_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Self::Outcome { /* the hand-written call */ }
}
```

Import the shared trait at dispatch and call `command.emit()`, not
`command.emit(translator)`. The new trait has no translator parameter: the
call must have the inputs the old translator supplied. Do not substitute
defaults for configured values. The Rust orphan rule also changes where
some bodies can live: neither the shared trait nor a foreign wire type is
local to a translator crate. Put emission types and their impls together
in the owning emission crate; for a foreign payload use a locally owned
emission type that carries it, rather than implementing the foreign trait
for the foreign payload. Communication's `crates/communication-emission`
shows how to enable the calls only for the translator while the Nexus
uses the same types without them.

**Owners with live uses of the generated trait:**

- **Flow** — `crates/flow-nexus/src/emission.rs` implements six calls for
  five types. `HerdrCommand` has **two** impls: ordinary `HerdrCli` and
  `CancellableHerdr`. There cannot be two impls of the shared trait for
  one type. Represent the calls distinctly and keep the live cancellation
  path: observe cancellation, kill and reap the child, and return
  `ProcessReply::Cancelled`. Do not route both through the ordinary
  process call. Preserve the configured Herdr executable, the Curriculum
  socket, the identity-claim inputs, the Git archive runner/repository
  and deadline, and the Herdr socket exchange. Move the old dispatches
  and exercise both ordinary completion and cancellation.
- **Energy Nexus** — `crates/translator/src/lib.rs` implements the old
  trait for `CodexRateLimits`, `CodexConsumeReset`, `ClaudeUsage`, `Send`
  and `SendFault`. Those five types belong to `crates/emission`, not
  `crates/translator`. Move the impls to that emission crate, with the
  calls behind an emitting feature. Supply the selected program,
  credential location and notification configuration where the calls
  need them; preserve the Codex reset idempotency key and the existing
  observation, consumption and delivery outcomes.
- **Codex Harness Nexus** — `crates/codex-harness-translator/src/emitting.rs`
  implements the old trait on `SessionId`, `ClaimIdentity_Data`, `Watch`
  and `FilePath`, all foreign to the translator crate. The translator
  parameter is unused, but removing it does not solve the orphan rule.
  Put the impls and locally owned emissions in an emission crate;
  carry the imported harness identifiers/paths and the Nexus watch in
  its own types. Preserve the four dispatches: finding a rollout,
  claiming identity, reading from a watch offset and identifying a
  rollout. Update `translating.rs` and the test callers.
- **Belief Nexus** — `crates/emission/src/lib.rs` combines generated
  declarations with hand-written file effects. Regenerate its generated
  part **without discarding the hand-written part**. Migrate the snapshot,
  publication, inspection and cleanup impls and the `Executing` dispatch.
  Snapshot's `ModuleSource` belongs to `signal-belief-nexus`; give the
  call a locally owned emission carrying that source. Keep the configured
  Git executable available to repository snapshots and preserve the
  publication outcomes and filesystem checks.
- **Curriculum** — on the pre-128 line `src/refresh.rs` implements
  `Emittable<ProcessLauncher>` for `RefreshProgram`; `src/registry.rs`
  calls it. The launcher carries no state. Keep running the program in
  the payload and preserve success, nonzero exit and failure to start.
  On the in-progress 128 line, inspect the folded code: one candidate
  already runs the refresh through `translator_contract::Emittable` in
  `src/emitting.rs`; another delegates to the old impl from the shared
  one. Remove that delegation if present; test the refresh path, not just
  the trait import. ContextModules owns the move.

Communication and Capsule already use the shared trait. Listener's
translator runtime trait is not its generated Emission trait, and Claude
Harness has a generated declaration but no use of it. Those copies go away
when their owners regenerate. Ethos Zero's own executable fixture impls
move in 39.0.0 and compile against the actual shared contract, a **test-only**
dependency. No consumer pin moves with this release.

## 38.0.0: maps, on Datom Codec 0.41.0

Breaking. Ethos declares a map and generates it. `Name.⦃ Key Value ⦄` declares
a map type, a bare `⦃ Key Value ⦄` stands where a type is used (as `⟦T⟧` does for
a vector), and each of `Key` and `Value` is a type reference or a declaration in
place: `Locks.⦃ LockName.String LockId.Integer ⦄`. Exactly two elements are
held; another count is refused as `Arity.{ 2 <count> }` at the enclosure. The
generated Rust is `alloc::collections::BTreeMap<Key, Value>`; a named map is a
newtype over it, and a field of map type is named type-first
(`⦃ Site Port ⦄` is `site_port_map`). Printing keeps the map as it reads.

- A key is a type whose datom form is one word: `String`, or a newtype over it.
  A key Ethos Zero can see is neither is refused as `MapKey.<type>` at the key; a
  key it cannot see through, an import, is left to the Rust bound.
- Every newtype over `String`, directly or through other newtypes, is generated
  with `#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]`, and under the `datom`
  feature with `impl datom_codec::Keying`, delegating its word to the type it is
  a newtype over, whether or not a map in its file uses it, so a map in another
  crate can be keyed by it. A newtype over an opaque imported type gets the same
  only where a map in its file keys by it, in a declaration or in a trait's capability inputs, yield or associated constants, and there it also derives the native
  `PartialOrd` and `Ord` (`Keying` is `Ord`), bounded by the imported type's own;
  a numeric newtype gets neither.
- `Problem` has a new variant, `MapKey(String)`, and `Reference` a new variant,
  `Map(Box<[Reference; 2]>)` (key, then value), and `Intrinsic` a new variant,
  `Map`: a `match` on each takes one more arm. `⦃ ⦄` is no longer refused as an
  enclosure Ethos gives no meaning to.
- Datom Codec is pinned at 0.41.0 (`f95dddee`), which adds `Form::Map`, `Keying`
  and `ErrorKind::DuplicateKey`; Protos stays at 0.37.0 (`e1d7e966`), so one
  Protos stays in the graph. A generated file that holds a map needs Datom
  Codec 0.41.0 under its `datom` feature.

To deploy: bump ethos-zero and datom-codec to these releases together,
regenerate every committed generated file (a file that declares a newtype over
`String`, or a map, changes), and add the `Map`, `MapKey` and `Map` arms where `Reference`,
`Problem` and `Intrinsic` are matched exhaustively.

## 37.0.0: the refusal names

Breaking. Three refusal names of the `Error` contract's `Problem` change, in the
Rust and in the CLI's reply text: `TooFewVariants` becomes `LoneVariant`,
`Wrapping` becomes `Wrapper` (its inline struct `Wrapping_Data` becomes
`Wrapper_Data`), and `Duplicate` becomes `Collision`. The roots, the other
refusals, the positions and the generated Rust of every file are unchanged. A
reply such as `Rejected.{ … Conceptual.{ [ 1 1 0 1 1 1 ] TooFewVariants.Refused } }`
now reads `LoneVariant.Refused`, and `Duplicate.<name>` reads `Collision.<name>`.
`DuplicateField` stays a distinct refusal and is not renamed.

To deploy: a consumer matching `Problem` renames the arms `TooFewVariants` to
`LoneVariant`, `Wrapping` to `Wrapper` and `Duplicate` to `Collision`, and
`Wrapping_Data` to `Wrapper_Data`; a consumer that matches or pins the CLI's
reply texts renames them the same way.

## 36.0.0: Protos 0.37.0, Datom Codec 0.40.0, and the print of a headed structure

Breaking. Ethos Zero takes Protos 0.37.0 (`e1d7e966`) and Datom Codec 0.40.0
(`740e59ca`, which itself pins that Protos); a consumer takes both with it, so
one Protos stays in the graph. The canonical print of an Ethos file, which goes
through Protos's `textualize`, changes: a headed structure with a next layer
keeps its opener on the head's line, the elements follow on the lines beneath,
two spaces in from the column where the head starts, and the closer ends the
last element's line: `[ Flow.{ FlowId\n           Voice\n           State.[ Ended ] } ]`
is now `[ Flow.{\n    FlowId\n    Voice\n    State.[ Ended ] } ]`, the head `Flow`
starting at column 2. A structure with no head, and a structure of leaves,
print as before. Reading is unchanged: every print reads back to the same
structure, and the generated Rust is identical. The README now writes a vector
tight, `⟦T⟧`, as the print does.

To deploy: repin protos to `e1d7e966f5c2fbaa62c6fa543f1717f461eaa2a3` and
datom-codec to `740e59ca7f30ab6faa675537d896fb9a38f46d1c`, refresh the lock and
the `protos` and `datom-codec` flake inputs to the same revisions, and reprint
every committed text that holds the canonical print of a headed structure (the
expected strings of tests, a committed Ethos file a check asserts is in the
canonical print, README examples).

## 35.0.0: the CLI reads its limits from a configuration file

Breaking. The CLI no longer holds its input limits (4_096 nodes, 4_096 reader
nodes, depth 4_096). Every run, the zero-argument one too, first reads one
`InputLimits` datom from `<XDG_CONFIG_HOME, else $HOME/.config>/nexus/ethos-zero.datom`,
`{ 4096 4096 4096 }` for today's values (request nodes, reader nodes, maximum
depth). A missing file is refused as `Missing.<path>` on standard error with
exit code 2, and nothing is written to standard output; so are an unreadable
file (`Unopened`), one that does not read (`Invalid`), a negative limit
(`OutOfRange`), and neither `XDG_CONFIG_HOME` nor `HOME` set (`Unlocated`). The contract gains
`InputLimits`, its three newtypes and `ConfigurationRefusal`.

A consumer's Nix check that runs the CLI has `HOME=/homeless-shelter` and no
`XDG_CONFIG_HOME`, so it writes the file and sets the variable first:

```sh
mkdir -p "$TMPDIR/configuration/nexus"
printf '{ 4096 4096 4096 }\n' > "$TMPDIR/configuration/nexus/ethos-zero.datom"
export XDG_CONFIG_HOME="$TMPDIR/configuration"
```

A `build.rs` that uses the library is unaffected. On a machine, Home seeds the
file.

## 34.3.0: the CLI's `Verify`

Not breaking. The CLI answers a new request, `Verify.⟦ String ⟧`, the absolute
paths of one Nexus's root files, with `Verified.⟦ String ⟧`, the same paths in
input order. It loads the files as `Generate` does (siblings the set does not
hold are read from beside the file) and verifies the Nexus once, so the joint
invariants (duplicate stems, the one Process root, the Process `describe`,
sibling imports across the set) are checked without writing any Rust. A refusal
is the `Rejected` `Generate` answers, located at the failing module's file.
`Check` stays single-file. `Query` and `Response` each gain a variant, so a
consumer that matches them exhaustively in Rust adds `Verify` and `Verified`;
one that only calls the CLI changes nothing.

## 34.2.0: the built-ins are declared in builtins.ethos

Not breaking for any source that read before. The names known in every file
without import are now the variants of `Builtin` in `builtins.ethos`, at the
crate root, the vision's file: `String`, `Integer`, `Decimal`, `Boolean`,
`Option`, `Result`, `Stream`, `Self` and `Sized`. Ethos Zero reads that file
once, through its own reader, and `Intrinsic::identify` answers only a name it
declares.

`Vector` is no longer a built-in name: it stays for the `⟦ T ⟧` sugar's Rust
and arity, and the file does not declare it. A written `Vector<T>` is refused
as `Undeclared.Vector` rather than `Renamed.«⟦ T ⟧»`, and a type, trait or unit
named `Vector` may now be declared. A consumer changes nothing, and writes
`⟦ T ⟧` where it meant a vector.

## 34.1.0: several Libraries in one Nexus

Not breaking. A Nexus may hold several Libraries, each its own module named for
its file; before, a second Library was refused as `Duplicate`. Two Libraries of
one Nexus may declare one name, and one may import a name of the other as a
sibling (`first:[ Name ]`, written `super::first::Name`). The Nexus is still
refused for two files of one stem and for a second Process root. A consumer
changes nothing, and may now add Library files beside the first.

## 34.0.0: Protos 0.36.0, Datom Codec 0.39.1, and the `Compositional` derive

Breaking. Ethos Zero takes Protos 0.36.0 (`c5127227`) and Datom Codec 0.39.1
(`a2614c3b`, which itself pins that Protos); a consumer takes both with it, so
one Protos stands in its graph.

- Every generated item now writes
  `derive(datom_codec::Datomizable, datom_codec::Compositional)`: Datom Codec
  0.37.0 names the derive `Compositional`, and the one named `Composing` is
  gone. Regenerate every Rust file Ethos Zero wrote, and rename the derive in
  any hand-written `derive(…)` to `Compositional`.
- A fixed variant of an open enum is still an ASCII capital, then ASCII letters
  and digits, and is refused as `Case` otherwise. A word added while the system
  runs is a Datom Codec `CamelId` (was `VariantName`), an uncapitalized word
  (`weaving`, `ethosOne`), written bare in a datom. Code that names
  `VariantName` or `OpenEnumRefusal::InitialNotCapital` names `CamelId` and
  `InitialNotLowercase`; `OpenEnumRefusal::Fixed` is gone. A capitalized word
  that is not a fixed variant no longer mints: it is refused when read. An open
  enum whose variants carry a type mints no word (`CarriedMintHasNoForm`): only
  its fixed variants are made, written and read, so a word spelled
  capitalized, or minted into such an enum, is respelled uncapitalized or
  dropped. An open enum that carries nothing, `Domain.( System )`, mints and
  reads bare words.
- Protos reads `( )` as the `Yielding` enclosure of structures, no longer as
  opaque text. An open enum's variants are read from its children, as a
  bracket's are, and an error inside is located by its path like any other.
  Ethos source is unchanged: `Domain.( System )` reads and prints as before,
  and the vertical print hangs a parenthesis with more than one variant as a
  bracket, `Role.( Direction.Domain` and the next variant beneath it.
- The six new Protos enclosure pairs, `⟨ ⟩`, `⟬ ⟭`, `⟪ ⟫`, `‹ ›`, `⦃ ⦄`, `⦅ ⦆`,
  have no meaning in Ethos and are refused at their path, as any structure
  Ethos does not know is. An Ethos file holding one inside a bare run reads
  differently now, and is rewritten or placed between guillemets.
- `datom_codec::Error`, `protos::Extent` and `protos::Error` are bare structs:
  the CLI's reply to a malformed query is `Malformed.{ Composition [ 1 ] … }`,
  not `Malformed.Error.{ Composition [ 1 ] … }`.

To deploy: repin protos to `c5127227922ed4cb827491f3125ca9e7fd93ed8d` and
datom-codec to `a2614c3bc6c6c6d8a1628447b0e4de2db69caba9`, regenerate the
Rust with this release, and rename `VariantName` to `CamelId` where it is
named.

## 33.0.0: an import opening with a word is a sibling file

Breaking. An import opening with a colon is a crate, as before:
`:protos:[ Extent ]`, `:signal_flow:signal:[ Input Output ]`. An import, or a
source where the type is used, opening with a word is now a sibling: one
segment, the stem of a file in the importing file's own directory, resolved
when the file is checked and written `super::<stem>::<Name>`. The chained form
no longer reads as the rooted one.

- Add the leading colon to every chained crate import and in-place source:
  `protos:String` becomes `:protos:String`, `signal_flow:[ … ]` becomes
  `:signal_flow:[ … ]`, `crate:[ … ]` becomes `:crate:[ … ]`, and a field's
  `Holder.{ custom:Name }` naming a crate becomes `Holder.{ :custom:Name }`.
  An alias over a crate's name keeps its period, `Topic.:custom:Name`;
  `Topic:custom:Name` now names the sibling `custom`. The survey of the
  consumers found 141 imports without the leading colon in 72 files. 6 of them
  open with the stem of a file beside the importing one and now resolve to
  that file, written `super::<stem>`: keep each only where the sibling module
  is meant. The rest name a crate, `crate`, or the importing crate itself, and
  gain the colon.
- Inside a Nexus, `<crate>:<module>:[ … ]` becomes `<module>:[ … ]`, and the
  Library's `<crate>:[ … ]` becomes `<library stem>:[ … ]`. The Nexus no longer
  infers a namespace from the imports.
- A module a sibling imports is included under its stem, beside the importing
  module, since its names are written `super::<stem>::<Name>`:
  `#[path = "generated/signal.rs"] pub mod signal;`. A module nobody imports,
  such as the Process root, may still be included under another name,
  `#[path = "generated/process.rs"] pub mod processes;`.
- A source opening with more than one word is refused as
  `UnknownNamespace.<segments>`; a sibling not beside the file as
  `UnknownNamespace.<stem>`; a name the sibling does not declare or generate as
  `UnknownName.{ <stem> <Name> }`. `Check` and `Generate` through the CLI read a
  sibling the query does not name from `<stem>.ethos` beside the importing
  file. A file actualized from text alone leaves its sibling names unresolved;
  `Neighbouring::validate_among` resolves them against a `Nexus`.

The reader's `Problem` loses `Namespace` and `Foreign` and gains
`UnknownNamespace.String` and `UnknownName.{ String String }`
(`UnknownName_Data`), after `Carrying`; a Process root naming what no sibling
gives is `Unborn` or `Ungivable`, as anything else it cannot be born of or give.
`Nexus` gains `beside`, the files read beside the set for their names alone:
a caller building a `Nexus` adds `beside: Vec::new()`. `Scope` gains
`siblings`. The pins of protos and datom-codec are unchanged here: their own
ethos declarations still import without the colon, so the `dependency-ethos`
check refuses them until they take the colon and are repinned.

## 32.4.0: open enums

A parenthesis declares an open enum (README, Open enums). No
existing file changes meaning: a parenthesis was refused before. The reader's
`Problem` gains `Carrying`, for a variant of an open enum that carries
other than the rest, after every existing variant; a consumer matching
`Problem` exhaustively adds the arm.

The generated open enum derives `datom_codec::OpenEnum` and holds its added
variants in `datom_codec::OpenEnumAdded`, so Ethos Zero and every crate that
declares an open enum take Datom Codec 0.35.0, with its `rkyv` feature.
32.3.0 and 32.3.1 were the unreleased branch extensible-enum-b047bb, which
wrote the shared parts into each generated file under the name `Extensible`;
no release carried them.

## 32.2.0: Matrix, no Operation root, and inline vector elements

`Matrix` replaces the `Memory` file head. It has the same five sections
and generates the same types; an existing file named `memory.ethos` still
generates `memory.rs`. The Rust reader variants are now `Root::Matrix`
and `File::Matrix(Matrix)`. Neither `Memory` nor `Sema` is accepted.
`Operation` is no longer an Ethos root and has no automatic replacement.

`Topics.⟦Topic.String⟧` declares the same file-wide types as
`Topic.String Topics.⟦Topic⟧`. Existing vectors need no change. There
is no generated archive format change or automatic data conversion.

## 32.1.0: Meaning is no longer intrinsic

`Meaning` now resolves like any other name: declare or import it before use.
Earlier schemas using the intrinsic need an explicit type decision before
regeneration. The generator does not translate it to another type.

## 31.1.1: imports of inline Nexus payloads name the generated type

When the roots of a Nexus are generated together, an import of a variant's
inline struct or enum payload now uses the payload's generated Rust name.
For example, the Claude Harness Memory's `Observation.Vector<Changed>` now
names `claude_harness::subscription::Changed_Data`. Existing field names,
variant tags, and imports of separately declared types stay the same.
Repin to 31.1.1 and regenerate the roots together; follow the 31.1.0 steps
below if upgrading from an earlier release.

### Older consumer pins at the 31.1.1 gate

These are full revisions read from direct generator inputs and Cargo locks
in the checked-out consumer revisions. A repository appears more than once when its
observed revisions or locks retain two pins. This records the pins, not the
consumer gates.

| Lock | ethos-zero revision | Consumer |
| --- | --- | --- |
| flake | `06d73e07ec7a133348e9e46511011a50f641b776` | datom, datom-codec |
| flake | `1976e45fe1edfd5676cb33919dba1ec20c785a02` | datomic |
| flake | `249bea84f4b5e72e4afbdd56eafee8a44c61f81e` | protos |
| flake | `2999292dc67c8608e54d32c333c550b29153cbff` | capsule-nexus, makeshift-tools, nexus, translator main |
| flake | `3ba71350c6827dfa79d200e20057ba0f8cdbb750` | meta-signal-capsule-nexus |
| flake | `415c3703621c528dd1b587725ab8cec1747cf126` | codex-harness-nexus, harness-nexus-library, meta-signal-codex-harness-nexus, signal-claude-prepare, signal-codex-harness-nexus, signal-harness |
| flake | `4bf73cae8d4f5a2072c76a11cd2f00aa3fe9f8e3` | clavifaber |
| flake | `6e6799526d9b9860834dc51ff77fe7a02af09fb9` | translator release candidate |
| flake | `b8052c2404374265dfcddbde83fef76977f78acd` | belief-nexus, herdr-nexus, meta-signal-belief-nexus, meta-signal-herdr-nexus, signal-belief-nexus |
| flake | `ccacc214ba00b8448218d0b7559f037014694e41` | meta-signal-flow-nexus |
| Cargo 0.7.1 | `b922afba278d5e1430f0a52ce49898c3263e87bc` | horizon-rs |
| Cargo 5.0.0 | `bcf728bbe4521e663f4773d3c1fd4ebb643df32e` | chronos |
| Cargo 8.0.1 | `de3d9928b156f2e1a92d060b7817af201abfdbef` | meta-signal-lojix, signal-lojix |
| Cargo 9.0.0 | `b232d35e03011161fe7ec9129ad99a9914413348` | claude-answers, meta-signal-aggregator, meta-signal-criome, meta-signal-harness, meta-signal-mirror, meta-signal-repository-ledger, meta-signal-router, meta-signal-spirit, signal-aggregator, signal-criome, signal-harness, signal-introspect, signal-mind, signal-repository-ledger, signal-router, signal-spirit, signal-spirit-judge |
| Cargo 10.0.0 | `4bf73cae8d4f5a2072c76a11cd2f00aa3fe9f8e3` | meta-signal-lojix, meta-signal-orchestrate, signal-domain, signal-lojix, signal-mirror, signal-orchestrate, signal-persona, signal-standard, signal-terminal |
| Cargo 13.0.0 | `cf7dd128bcaead69e03ce1c2e6ac20c0c19a6823` | meta-signal-orchestrate, signal-orchestrate |
| Cargo 16.0.0 | `c2653dd82adbdb1f1f2f654405c6620e0d06fd58` | chroma, flow, horizon-rs-gitserver, lojix, message, meta-signal-ethos-zero, meta-signal-flow, meta-signal-message, orchestrate, signal, signal-ethos-zero, signal-flow, signal-lojix-gitserver, signal-message |
| Cargo 17.0.0 | `07714b0171802787bea1eefe4caa2d826d9c4030` | flow, message, meta-signal-flow, meta-signal-message, signal-flow |
| Cargo 19.2.0 | `5a5daca315ab24460ccbcd5038130c453e853e6e` | energy-nexus, signal-energy-nexus |
| Cargo 22.0.0 | `1976e45fe1edfd5676cb33919dba1ec20c785a02` | energy-nexus, experiment-operation, flow-claude-harness-subscriber, listener-library, meta-signal-energy-nexus, nexus, signal-energy-nexus |
| Cargo 27.0.0 | `8c95310c4c372cfe115cdebc3e85021b98cf2974` | flow-claude-harness-subscriber |
| Cargo 28.0.0 | `970459d100ddee5f62a76c05642ecfabefba6329` | Curriculum, flow-claude-harness-subscriber, meta-signal-energy-nexus |
| Cargo 29.0.0 | `f23eacf338a90ce4a6dea011554724fa6488fcc9` | flow-claude-harness-subscriber |
| Cargo 30.0.0 | `b97d9526909a1ecebf61339f5723eaca53de5dca` | listener-library, nexus |
| Cargo 30.0.1 | `2999292dc67c8608e54d32c333c550b29153cbff` | listener-library |

The process-library Tally fixture and claude-harness-nexus commit generated
roots from 31.1.0; their own locks do not pin that generator revision.

## 31.1.0: a Nexus is generated from all its roots at once; Memory has five sections

31.0.0 was already pinned (translator's flake input, 48f155d), so what breaks on top of it is numbered 31.1.0; a consumer of 31.0.0 that moves to 31.1.0 follows the parts below. What breaks, in four parts.

1. The command takes the root files of one namespace together. `Generate.{ «/abs/file.ethos» «/abs/out» }` is now `Generate.{ [ «/abs/signal.ethos» «/abs/memory.ethos» ] «/abs/out» }`, and `Check.«/abs/file.ethos»` is `Check.[ «/abs/file.ethos» ]`, and `Checked` answers the vector of files. A single file is a set of one, and a single file that is not a Process root generates as it did. The contract's `Query` and `Response` change: `Generate.Generation` holds `Vector<String>` and a `String`, `Check` and `Checked` hold `Vector<String>`. Each module is written as `<stem>.rs`, the stem being its file's. A script that called the command with one file adds the brackets.
2. The Memory root has five sections, `[ imports ] [ records ] [ changes ] [ answers ] [ types ]`, and the two-section form is gone: `Memory [ imports ] [ types ]` is `Conceptual.{ [ 1 ] Arity.{ 5 2 } }`. A record that was a type of the second section stays there, and the file gains `[] [] []`; a type that only a record or a change carries moves to the fifth. The changes and their answers a Nexus kept in its Library (`Observe`, `Observation`) move into the Memory's third and fourth sections, answered by place: a change without an answer is `Unpaired.<change>`. An entry of the records, the changes or the answers may name a type, `Observed`, where it declares none: a record of an imported type is a record. `File::Memory`'s `Memory` struct holds `records`, `changes` and `answers` of `Entry`, and `types`.
3. A Process root read with the roots of its Nexus generates its module whole: the struct of each process's positions (`SumProcess`), what it takes (`SumTaken`), `Process`, `Gift`, `Taken` and `Outcome`, and `Givable`, `From<_> for Gift`, `Unwindable`, `Ownable` and `Processable` for them, naming the process library under the crate name `process`: `process::Caller`, `process::Answer`, `process::Unremembered`, `process::Unobserved`, and the traits. A Nexus's own namespace is the first segment of its roots' imports that every one of them lands in, and a Process root that names what the roots do not declare is `Foreign.<name>`. A hand-written `Process`, `Gift`, `Taken` or `Outcome` of the Nexus is removed, and its processes' bodies take `type Taken = <Name>Taken`, `type Gift = Gift`. A process born of a process is declared in the Process root's types, its positions written there.
4. The `Error` contract's `Problem` gains `Foreign.String`, `Unborn.String`, `Ungivable.String` and `Namespace.String`, after `Placement`. A consumer matching `Problem` exhaustively adds the arms.

Also new, not breaking: the Nexus API, `Nexus`, `Module`, `Assembling` and `Verifying`, and a generated Process module's public type aliases.

To deploy: pass the roots of a Nexus to the command together, move the changes and answers into the Memory, delete the hand-written enums over the processes, add the Process arms and the `Problem` arms, then repin ethos-zero to 31.1.0.

## 31.0.0: core and alloc paths; a bare emission's variant is written bare; the Process root

What breaks, in three parts.

1. Every standard name the generated Rust writes is its core or alloc path: `String` is `alloc::string::String`, `std::vec::Vec` is `alloc::vec::Vec`, `std::boxed::Box` is `alloc::boxed::Box`, and `std::option::Option`, `std::result::Result`, `std::clone::Clone` and `std::marker::Send` are under `core`. Each generated module opens with `extern crate alloc;` (its header allows `unused_extern_crates`), so it builds in a `no_std` crate with `alloc` and in a std crate alike, and the types are the same types as before: only the text of the module changes. A crate that `include!`s a generated module at its root beside its own `extern crate alloc;` drops its own.
2. A bare emission that is a unit of its own keeps its unit struct, which bears `Emitted`, but its variant in `Emission` carries nothing: `Emission::Ping` where 30.x wrote `Emission::Ping(Ping)`, so the datom of it is `Ping` where it was `Ping.{}`. A translator matching `Emission::Ping(ping)` matches `Emission::Ping` and emits `Ping {}`.

3. A sixth root, Process: `File::Process`, `Root::Process`, and the error contract's `Form` gains `Process`, after `Association`. A consumer matching `File`, `Root` or `Form` exhaustively adds the arm. A file headed Process, which 30.x refused as `Conceptual.{ [ 0 ] Root }`, reads, checks and generates the types its outcomes carry.

To deploy: regenerate every module with 31.0.0, adjust a match on a bare emission's variant, add the Process arms, then repin ethos-zero to 31.0.0.

## 30.1.0: an empty yield bracket returns nothing

Not breaking for an Ethos file: every file 30.0.1 accepts reads, checks and generates the same. A trait capability whose yield bracket is empty, which 30.0.1 refused as `Conceptual.{ [ … ] Yield }`, is accepted and generates a method with no return type, for each receiver: `after!{ [ Event ] [] }` gives `fn after(&mut self, input: Event);`, `touch.[]` gives `fn touch(&self);`, `start:[]` gives `fn start();`. A yield bracket of two types or more is still refused as `Yield`, and a `Stream` is still admitted only as a Signal output's whole payload or a capability's yield.

For a consumer of the library's syntax tree, `Signature`'s yield is now `Option<Reference>`, `None` for the empty bracket: `Signature::Yielding(Option<Reference>)` and `Signature::Taking(Vec<Reference>, Option<Reference>)`. A consumer matching it binds an option; none is known.

To deploy, repin ethos-zero to 30.1.0.

## 30.0.1: a chained import reads every namespace segment

Not breaking: every file 30.0.0 accepts reads, checks and generates the same. The chained form of an import now takes any number of uncapitalized segments and reads as its leading-colon spelling: `signal_capsule:signal:[ Input Output ]` in the imports section, which 30.0.0 refused as `Expected.Import`, generates as `:signal_capsule:signal:[ Input Output ]`, and `std:sync:Mutex<String>` in a field, which 30.0.0 refused as `Expected.Reference`, generates as `:std:sync:Mutex<String>`. A chained source reprints chained. `Source`'s `TryFrom<&str>` takes the chained text `a:b`, which 30.0.0 refused. A capitalized segment before the name is still refused as `Name.<segment>`.

To deploy, repin ethos-zero to 30.0.1.

## 30.0.0: Stream is an intrinsic; Answerable names its Answer

What breaks, in four parts.

1. `Answerable` gains the associated type `Answer`, and its `answer` yields `Self::Answer`: `pub trait Answerable { type Answer; fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer; }`. A Signal with no stream output generates `type Answer = Output;` in `impl Answerable for Input`, and its `answer` still yields `Output`, so a consumer calling `input.answer(&nexus)` is unchanged; one naming `Answerable` as a bound and its yield as `Output` writes `Answerable<Answer = Output>`.
2. `Stream` is an intrinsic. A type or trait declared `Stream` is refused as `Intrinsic.Stream`, as one declared `Vector` is; a reference to `Stream` that 29.x refused as `Undeclared.Stream` now names the intrinsic.
3. `Answer` is reserved in a Signal, as `Answering` and `Answerable` are: `Signal [] [ Ask ] [ Told ] [ Answer.String ]` is refused as `Conceptual.{ [ 1 3 0 0 ] Duplicate.Answer }`.
4. The `Error` contract's `Problem` gains `Placement.String`, after `TooFewVariants`. A consumer matching `Problem` exhaustively adds the arm.

What is now accepted: `Stream<State Change>` as the whole payload of a Signal's output, and as a trait capability's yield; a capability's input taking a Stream is refused. The `Output` holds one frame of it, `signal::Frame<State, Change>`; the input it answers has a capability yielding `std::result::Result<signal::Stream<State, Change>, Output>`; and the file generates `pub enum Answer { Once(Output), <Output>(signal::Stream<State, Change>), … }` with `type Answer = Answer;`, the dispatch answering an ordinary input `Answer::Once(…)`. A `Stream` anywhere else is refused as `Placement.Stream` at its path; a stream output answering an input and named `Once` is refused as `Duplicate.Once`. Every other type a 29.x file generated is generated the same, so the wire is unchanged.

To deploy: rename a Signal type named `Answer`, and a declared `Stream`; add the `Placement` arm; then repin ethos-zero to 30.0.0. A crate whose Signal answers with a stream depends on the signal library under the name `signal`, for `signal::Frame` and `signal::Stream`.

## 29.0.0: an enum of fewer than two variants is refused; a bare emission carries a unit of its own

What breaks, in three parts.

1. An enum of one variant or none is refused as `Conceptual.{ [ path ] TooFewVariants.<enum> }` at its variants, as the vision has it (vision/ethos/0.md: an enum has two variants or more). A declared enum is named by its declaration, `Reply.[ Accepted ]` refused as `TooFewVariants.Reply` and `Never.[]` as `TooFewVariants.Never`; an enum a variant declares in place is named by that variant, `Reply.[ Accepted Refused.[ Busy ] ]` refused as `TooFewVariants.Refused`. The rule holds in every root's types. A root's sections, a Signal's inputs and outputs, an Operation's operations and outcomes and an Emission's emissions and outcomes, are the root's and may hold one variant or none.
2. The `Error` contract's `Problem` gains `TooFewVariants.String`, after `Unpaired`. A consumer matching `Problem` exhaustively adds the arm.
3. A bare emission whose name the file neither declares nor imports carries a unit of its own: `Emission [] [ Go ] [ Gone ] []` generates `pub struct Go {}`, `Emission::Go(Go)` and `impl Emitted for Go { type Outcome = (); }`, where 28.x generated the unit variant `Emission::Go` and bound nothing, so no type could bear `Emittable`. A consumer matching `Emission::Go` writes `Emission::Go(Go {})` or `Emission::Go(_)`. The unit is a declaration of the file, so a bare emission named `Emission`, `Outcome`, `Emitted`, `Emittable` or a derived name is refused as `Duplicate.<name>`, and one named as an intrinsic as `Intrinsic.<name>`; 28.x generated each as a unit variant.

Every other file 28.x generated and 29.0.0 accepts is generated the same. A bare emission naming a declared or imported type carries it as before, so a file that declared an empty struct for its emission to bear `Emittable` (`CodexRateLimits.{}`) generates the same types with the declaration or, now, without it.

To deploy: give every enum of fewer than two variants a second variant, or replace the enum by the type its variant carries; match a bare emission's variant with its unit; then repin ethos-zero to 29.0.0.

## 28.0.0: a variant with its own payload carries it; fields that would meet are refused

What breaks, in two parts.

1. The `Error` contract's `Problem.Payload.String` is gone, and `Problem.DuplicateField.String` stands in its place. A consumer matching `Problem` exhaustively replaces the arm.
2. A struct two of whose positions would generate one field name is refused as `Conceptual.{ [ path ] DuplicateField.<field> }`, at the later position: `Pair.{ String String FirstString }` names `first_string` twice. 27.x generated both fields, a struct Rust refuses to compile; no file 27.x generated into compiling Rust is newly refused.

What is now accepted: the carrying rule is a bare variant's alone (vision/ethos/0.md, Shapes and placement). A variant with a payload of its own is a variant of that name carrying that payload, beside a declared or imported type of the same name, in every section: the vision's `Lock.LockRequest` input beside a declared `Lock` gives `Input::Lock(LockRequest)`, and `Code.String`, `Code.Code` or `Code.{ … }` beside a declared `Code` gives `Code(String)`, `Code(Code)` or `Code(Code_Data)`. 21.0.0 to 27.x refused each as `Payload.<Name>`. `fixtures/lock-signal.ethos` is the vision's Signal.

Field names are unchanged: a field is named for its type alone and never its namespace, as under 27.x (`nexus:ConfigurationState<OrchestrateNexusConfiguration>` gives `orchestrate_nexus_configuration_configuration_state`, the constructed type type-first; `:a:Error :b:Error` gives `first_error` and `second_error`). Every file 27.x generated is generated the same, so the wire is unchanged.

To deploy: repin ethos-zero to 28.0.0 and replace a `Problem::Payload` arm with `Problem::DuplicateField`. A variant renamed to satisfy 22.0.0 (orchestrate's `Acquire.LockRequest`) may keep its name or return to the one it was meant to have.

## 27.0.0: the input is Answerable; Answering holds the capabilities alone

What breaks, in three parts.

1. A Signal's generated `Answering` holds one capability per input and nothing else: 26.x's provided `fn answer(&self, input: &Input) -> Output` is gone from it. Each capability is as under 26.x, borrowing what its input carries and yielding `std::result::Result<_, Output>`.
2. The dispatch is the input's. Beside `Answering`, every Signal with inputs generates `pub trait Answerable { fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output; }` and `impl Answerable for Input`, holding the match: `Input::Launch(carried) => nexus.launch(carried).map_or_else(|refusal| refusal, Output::Launched)`. Every arm binds the payload as `carried`. No standard library crate holds the root-implied traits yet, so `Answerable` is generated into each Signal's file, as `Answering` is; two Signals' generated modules glob-imported into one module meet two traits of each name.
3. `Answerable` is reserved in a Signal, as `Answering` is: `Signal [] [ Ask ] [ Told ] [ Answerable.String ]` is refused as `Conceptual.{ [ 1 3 0 0 ] Duplicate.Answerable }`.

What is now accepted: an input named `Answer`. 24.0.0 to 26.x refused it as `Duplicate.answer`, the dispatch's name; its capability is now `fn answer(&self, …)` on `Answering`, and the dispatch, on `Input`, meets no name of it. `fixtures/answer-input.ethos` is such a Signal. Two inputs whose capabilities share a name stay refused as `Duplicate.<capability>`.

The wire is unchanged: every generated type is as under 26.x.

To deploy: replace each `nexus.answer(&input)` with `input.answer(&nexus)`, importing `<signal>::Answerable` where `answer` is called; `Answering` need not be imported there. An `impl Answering` is unchanged unless it overrode the provided `answer`, which no longer exists. A Signal that declares or imports a type named `Answerable` renames it.

## 26.0.0: a Signal implies Input and Output

What breaks, in three parts.

1. A Signal's implied enums are renamed as the vision has them, `Signal [ imports ] [ inputs ] [ outputs ] [ types ]` with the implied namespace `signal:[ Input Output ]`: a Signal generates `pub enum Input` over its first section and `pub enum Output` over its second, where 25.x generated `pub enum Query` and `pub enum Response`. Inline payloads follow the enum's name: `Input_Ask_Data` and `Output_Ask_Data` where 25.x gave `Query_Ask_Data` and `Response_Ask_Data`. `Answering` speaks the same names: `fn launch(&self, launch: &Launch_Data) -> std::result::Result<flow::FlowId, Output>` and `fn answer(&self, input: &Input) -> Output`; a capability whose input carries `Vector<Self>` takes `input_vector: &Vec<Input>`.
2. A Signal may not declare `Input` or `Output`, as a type, an inline payload or an import: `Signal [] [ Ask ] [ Told ] [ Input.{ String } ]` is refused as `Conceptual.{ [ 1 3 0 0 ] Duplicate.Input }`. `Query` and `Response` become ordinary names a Signal may declare. A Signal that 25.x accepted with a declared or imported `Input` or `Output` (signal-energy-nexus's `Call.{ Caller Input.[ … ] }` declares `Input` in place) is now refused.
3. The public model's `Signal` struct renames its fields: `queries` is `inputs` and `responses` is `outputs`.

The wire is unchanged: variant order, names and payloads stay as they were, so the rkyv archive of every value is the same. The ethos text of a Signal is unchanged too; only a Signal that declares `Input` or `Output` must be edited, which changes its text.

To deploy: run `ethos-zero 'Check.<file>'` over every Signal and rename a declared or imported `Input` or `Output` (and its uses) that it refuses. In Rust, replace each generated `<signal>::Query` with `<signal>::Input` and `<signal>::Response` with `<signal>::Output`, in paths, `use` lists, matches, constructors, `Potential::<Query>` and rkyv type arguments, and an inline payload's `Query_<X>_Data` or `Response_<X>_Data` with `Input_<X>_Data` or `Output_<X>_Data`; an `impl Answering` returns `Output`. A consumer that reads `Signal { queries, responses, .. }` from the public model reads `inputs` and `outputs`. A Library whose own types are named `Query` and `Response` (ethos-zero's own `ethos-zero.ethos` among them) is not a Signal and keeps them.

## 25.0.0: an Answering capability borrows its input

What breaks: every capability of a Signal's generated `Answering` borrows what its query carries, and the dispatch borrows the query. 24.0.0 generated `fn launch(&self, launch: Launch_Data) -> std::result::Result<flow::FlowId, Response>` and `fn answer(&self, query: Query) -> Response`; 25.0.0 generates `fn launch(&self, launch: &Launch_Data) -> …` and `fn answer(&self, query: &Query) -> Response`, matching on the borrow and lending each capability the payload it matched. The input's type is the query's carried type exactly, borrowed: `&String`, `&Vec<_>` and `&Box<_>` stay as they are, and the trait allows `clippy::ptr_arg` and `clippy::borrowed_box` beside `clippy::result_large_err`. A capability that carries nothing still takes nothing. Only `Answering` changes: a declared trait's capabilities keep their by-value form, and every type the file generates is as under 24.0.0.

To deploy: in each `impl Answering`, write every capability's input as a borrow (`launch: &Launch_Data`), cloning what the capability keeps, and call `answer(&query)`.

## 24.0.0: a Signal pairs its responses with its queries and generates Answering

What breaks, in three parts.

1. A Signal pairs by position: the n-th response answers the n-th query, and a response past the last query answers none (a refusal or a reaction). A query left without a response is refused as `Conceptual.{ [ 1 1 <at> ] Unpaired.<query> }`: `Signal [] [ Ask Tell ] [ Told ] []`, which 23.x accepted, is refused at `Tell`.
2. Every Signal with queries generates `pub trait Answering` beside `Query` and `Response`: one capability per query, its variant in snake case, taking the query's payload by value and yielding `std::result::Result<the paired response's payload or (), Response>`, and `fn answer(&self, query: Query) -> Response`, the dispatch, generated whole. A consumer that declares its own `Answering` in the module holding the generated Rust, or glob-imports it beside one of its own, meets two traits of one name.
3. `Answering` is reserved in a Signal (`Duplicate.Answering`), and a query whose capability would be named as another query's or `answer` is refused as `Duplicate.<capability>` (`Answer` as a query, or `UrlFetch` beside `URLFetch`).

To deploy: run `ethos-zero 'Check.<file>'` over every Signal. Order each Signal's responses so the n-th answers the n-th query and the refusals and reactions come after; reordering changes no variant's name or payload, but it does change the rkyv discriminant of every variant moved, so both ends of a wire repin together. Rename a consumer's own `Answering` trait, or implement the generated one: its capabilities in place of a hand-written match. The crate's own `fixtures/orchestrate.ethos` orders its responses `Locked Released Observed LockRejected ReleaseRejected`, and `fixtures/print/flow-signal.ethos` `Launched Reported Refused`.

## 23.0.0: the Emission root

What breaks, in two parts.

1. The public model gains a fifth root: `File::Emission(Emission)` and `Root::Emission`, with `Emission { imports, emissions, outcomes, types }`. A consumer matching `File` or `Root` exhaustively adds the arm.
2. The `Error` contract gains `Problem.Unpaired.String`, the emission left without an outcome. A consumer matching `Problem` exhaustively adds the arm.

What is added: a file headed `Emission`, with four sections read as an Operation's: imports, emissions, outcomes, types. It generates its declared types, `pub enum Emission` over the emissions and `pub enum Outcome` over the outcomes, and the traits `Emitted` and `Emittable<Translator>: Emitted`, with `impl Emitted for <the n-th emission's carried type> { type Outcome = <the n-th outcome's carried type, or ()>; }`. The consumer writes `emit` for each emission type it sends. An emission past the last outcome is refused as `Unpaired.<emission>` at its path; two emissions carrying the same type as `Duplicate.<type>` at the second; a type, trait or import named `Emission`, `Outcome`, `Emitted` or `Emittable` as `Duplicate`. Every file of the four other roots generates the same Rust as under 22.0.0.

To deploy: repin ethos-zero to 23.0.0 and add the arms. An Emission written as a Signal in `emission.ethos` (the interim form) may be rewritten under the `Emission` head: its inputs are its emissions, its outputs its outcomes. The generated variant types keep their names (`Command.{ … }` still gives `Command_Data`); the consumer's own Emittable trait, if it declares one, gives way to the generated `Emittable` (energy-nexus's `crates/emission` declares `Emittable<T>`).

## 22.0.0: one carrying rule in every section, imported types included

What breaks, in three parts.

1. The `Payload` refusal of 21.0.0 holds in every section: a Signal's inputs and outputs and an Operation's operations and outcomes as much as an enum declaration. `Lock.LockRequest` as a Signal input beside a declared `Lock` is now `Conceptual.{ [ 1 1 0 0 ] Payload.Lock }`.
2. A bare variant named after an imported type carries that type, as one named after a declared type does: with `[ :sema:Block ]` imported, `Part.[ Plain.String Block ]` generates `Block(sema::Block)`, where 21.x generated a `Block` carrying nothing. An imported name is held to the refusal too: `Block.Block` is `Payload.Block`.
3. A name a root implies, a Signal's `Query` or `Response`, is generated beside the file's own names: no variant carries it, so `Query.Ask` stays valid and a bare `Query` carries nothing, as before.

To deploy: run `ethos-zero 'Check.<file>'` over every ethos file. For each `Payload.<Name>`, write the variant bare when it is to carry `<Name>` (`Configured.Configured` becomes `Configured`; the generated Rust is the same, an imported `<Name>` included only from 22.0.0, so repin before writing an imported one bare). Rename the variant when it is to carry something else: the orchestrate input `Lock.LockRequest` becomes `Acquire.LockRequest`, and every consumer matching `Query::Lock` matches `Query::Acquire`. A file whose bare variant named an imported type and meant no payload renames that variant. The crate's own `fixtures/orchestrate.ethos` takes `Acquire.LockRequest`, and `error.ethos` writes `Separator` bare, its Rust unchanged.

## 21.0.0: a variant named as a defined type carries it bare

What breaks: an enum declaration (in a types section, or inline in a variant) whose variant is named as a type the file defines and declares a payload of its own is refused as `Conceptual.{ [ path ] Payload.<Name> }`, the path naming the variant. `Code.String` in `TextPart.[ Plain.String Code.String ]` with `Code.String` declared was accepted and generated `Code(String)`; the vision says such a variant carries the type it is named for. The `Error` contract gains `Problem.Payload.String`. A Signal's or an Operation's own sections are not held to this: `Lock.LockRequest` as a Signal input beside a declared `Lock` stays valid.

To deploy: for each `Payload.<Name>`, write the variant bare when it is to carry `<Name>` (`Code.Code` becomes `Code`, generating the same Rust), or rename the variant when it is to carry something else (`Code.String` becomes, say, `Snippet.String`). A consumer that matches `Problem` exhaustively adds the arm. The crate's own `fixtures/orchestrate.ethos` writes `Observation.[ Locks ]` for `Locks.Locks`; its generated Rust is unchanged.

## 20.0.0: a concrete type in a capability input is accepted

What breaks: the `Error` contract loses `Problem.TraitWanted.String`, which 14.0.0 added and nothing raises now. Every input that 19.x accepted generates the same Rust.

A capability input that names a concrete type (`String`, `Vector<Outline>`, a declared type such as `Rec`) is written as that type: `resolve.{ [ Rec ] [ Self ] }` gives `fn resolve(&self, input: Rec) -> Self where Self: Sized;`. A declared trait in an input is still a method parameter bounded by that trait, and an imported name in an input is still taken as a trait. 14.0.0 had refused the concrete type; 13.0.0 had accepted it.

To deploy, a consumer that matched `TraitWanted` drops that arm; a consumer that worked around the refusal by declaring a trait for a type may keep it. A held `ethos-test` check that asserts `TraitWanted.String` for `String` in an input (`checks/ethos-zero-trait-concrete-input.nix`) asserts the old behavior and is updated when ethos-test repins.

## 19.3.1: the crate's own orchestrate fixture follows 19.3.0

Not breaking: the generator, its command line and its public API are unchanged. `fixtures/orchestrate.ethos` declared `DuplicateName.Lock`, a second head over the struct `Lock`, which 19.3.0 refuses as `Problem.Wrapping`, so `regenerate_library_fixtures` failed. The declaration was never used; `LockRejection` carries `DuplicateName.Lock` as a variant, which stays valid. The fixture drops the declaration and `tests/generated/orchestrate.rs` loses the unused `DuplicateName` newtype. The generated variant `LockRejection::DuplicateName(Lock)` is unchanged.

## 19.3.0: a declaration uses a named composite type directly

An alias-shaped declaration in a root's types section may name a scalar or a
newtype. It is refused as `Problem.Wrapping.{ Head WrappedType }` when the
named type resolves to a struct, enum or root-implied enum: the position uses
that existing type directly instead of giving it a second head. For example,
`DuplicateName.Lock` is refused when `Lock` is a declared struct.

This check applies to declarations in the types section only. A variant may
carry any named type (`Lock.LockRequest`), a declaration may directly carry a
vector or an inline shape, and a newtype may carry another newtype. Generated
Rust for every accepted file is unchanged.

To deploy, check every Ethos file before repinning. Replace a refused wrapper
declaration with the wrapped type at each position, or declare the distinct
type the head actually means and update all of its consumers in the same
change. Version 19.3.0 intentionally refuses 26 tracked source files found by
the release inventory; those consumers are updated separately.

## 19.2.1: selects datom-codec 5cd6219 (0.33.1)

Not breaking: the generator's output, its command line and its public API are unchanged. The crate
now depends on datom-codec 0.33.1 where it depended on 0.33.0 (eabead4), and the flake input
`datom-codec` is locked to the same revision. A consumer that pins datom-codec 5cd6219 (for example
for its checked reconstruction of an archived `Decimal`) and uses ethos-zero, even only as a
dev-dependency, then holds one datom-codec source instead of two; a consumer on eabead4 still holds two.

## 19.0.0: a head over one type is a newtype

What breaks:

- A declaration such as `LockId.Integer` generates
  `pub struct LockId(pub i64)` instead of `pub type LockId = i64`.
- Each generated newtype carries the standard rkyv derives and the
  feature-gated `Datomizable` and `Composing` derives. Consumers construct
  it with `LockId(value)` and access the held value as `.0`.

To deploy, regenerate every committed consumer and update its constructors
and projections before repinning ethos-zero to 19.0.0.

## 18.0.0: imports are rooted, with every namespace segment

What breaks:

- `Source` reads the Ethos spelling: `TryFrom<&str>` takes `:a:b`
  (rooted, any number of segments) or `a` (one chained segment), and
  refuses the Rust path text `a::b` it took before; `AsRef<str>` still
  reads the Rust path. `Spelled` reads its segments and whether it is rooted.
- A namespace segment is uncapitalized: a capitalized chained source,
  `Flow:Type`, is refused.
- A capitalized name before a colon in a struct position declares in place:
  `Holder.{ Topic:custom:Name }` declares `Topic` over `custom::Name`, where
  it was refused as a second inline source.

What is added: `:flow_ethos:message:Type` and `:protos:[ String Integer ]`
in the imports section, `Topic:custom:sub:Name` as an alias, and
`:protos:Error` in a field. The chained forms `protos:String` and
`Topic.custom:Name` still read.

To deploy, repin ethos-zero to 18.0.0; an ethos file may then replace a
chained `crate:[ … ]` workaround with the rooted import it meant.

## 17.0.0: capability declarations are traits

What breaks:

- A Library's third section is named `traits`; its position and the
  four-section shape do not change.
- The public model renames the declaration and body types, Library and
  Association fields, role, resolution and form variants, and refusal
  variant to trait-named forms. The refusal is now `TraitWanted`. Consumers
  update Rust references and regenerate output.
- Fixture paths and generated fixture modules use `-traits`; no old name is
  kept as an alias.

To deploy, update source references, regenerate committed Rust, repin
  ethos-zero to 17.0.0 and bump a consumer's major version where its
  generated public surface changes.

## 16.0.0: every root archives and gates its datom derives

What breaks:

- A Library's, an Operation's and a Memory's generated structs and enums now
  carry what a Signal's carry: `#[derive(rkyv::Archive, rkyv::Serialize,
  rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]` and
  `#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable,
  datom_codec::Composing))]`. Until 15.0.0 the datom-codec derives were
  unconditional and the types did not archive. Any type can now cross a
  wire, and a Nexus compiles its whole contract without datom-codec (ruling
  11 of flow 3ec648). The Flow Nexus's Signal, which holds the Library's `Voice`,
  `FlowId` and `Event`, now compiles; the `flow-contract` test compiles the
  four Flow modules together, with and without `datom`, and sends a value of
  each root through rkyv.
- A position holding a foreign type now needs that type to archive. protos
  0.32.2 (`rkyv` feature) archives `Extent`, `Separator`, `Error` and
  `Problem`; datom-codec 0.32.2 (`rkyv` feature, which enables protos's)
  archives `Error`, `ErrorLayer` and `ErrorKind` besides `Decimal` and
  `Meaning`. ethos-zero now pins protos 15b41da8 and datom-codec 4dff16b4.
- Library API: the generator's `Carriage` and `Carrying` (never exported)
  are gone.

To deploy, in each consumer whose committed or build-script output comes
from a Library, Operation or Memory file:

1. Depend on rkyv 0.8 (`default-features = false`, features `std`,
   `bytecheck`, `little_endian`, `pointer_width_32`, `unaligned`).
2. Declare a `datom` feature, `datom = ["dep:datom-codec"]`, make
   datom-codec optional, and enable `datom` where the crate textualizes:
   its CLI, its tests that datomize, any code that names `Datomizable` or
   `Composing` on a generated type. Where a position holds a datom-codec or
   protos type, enable datom-codec's (or protos's) `rkyv` feature
   unconditionally and repin them to 0.32.2.
3. Regenerate the committed Rust, repin ethos-zero, and run the tests with
   and without `datom`.

Consumers, from a grep of the `.ethos` files of every repository under
`/git` that depends on ethos-zero (2026-10-02); none is changed by this
release, and each pins an ethos-zero older than 15.0.0, so each breaks only
when it repins:

- `github.com/LiGoldragon/chroma/chroma.ethos` (Library; pins b232d35e)
- `github.com/LiGoldragon/claude-answers/claude-answers.ethos` (Library; b232d35e)
- `github.com/LiGoldragon/clavifaber/ethos/clavifaber.ethos` (Library; 4bf73cae)
- `github.com/LiGoldragon/curriculum-deploy/curriculum-deploy.ethos` (Library; b232d35e)
- `github.com/LiGoldragon/lojix/ethos/ingress.ethos` (Library; de3d9928)
- `github.com/LiGoldragon/meaning-language/ethos/meaning.ethos` (Library; 4bf73cae)
- `github.com/LiGoldragon/orchestrate/crates/orchestrate/client.ethos` and
  `crates/orchestrate-meta/client.ethos` (Library; cf7dd128)
- `github.com/LiGoldragon/signal-5f4fea-word-identifiers/ethos/identifiers.ethos`
  (Library; 4bf73cae; already gates datom-codec behind `datom`)

No consumer generates from a Memory or Operation file. Signal consumers are
unaffected; a Signal that holds a type from one of the crates above gains
the rkyv it lacked. protos's and datom-codec's own `.ethos` files are read
only by their checks (traits, which carry no derive, and anatomy).

## 15.0.0: four roots, Memory and Operation

What breaks:

- The `Sema` root is renamed `Memory`: same sections (imports, record
  types), same generation. A file headed `Sema` is refused as
  `Rejected.{ file { { 1 } { 1 } } Conceptual.{ [ 0 ] Renamed.Memory } }`. The
  `Error` contract gains `Problem.Renamed.String`.
- The `Operation` root is added: `Operation [ imports ] [ operations ]
  [ outcomes ] [ types ]`, generating `pub enum Operation` and
  `pub enum Outcome` the way a Signal generates `Query` and `Response`,
  each variant carrying its declared payload (`Start.{ Voice Capsule }`
  gives `Start(Start_Data)`). Its datom-codec derives are unconditional and
  its types do not archive, as a Library's and a Memory's.
  **The section order is proposed, pending the living's word** (ruling 3,
  4b, of flow 3ec648); it may change before it is his.
- A struct position may declare its type in place: `Brief.String`,
  `State.[ Running Ended ]`, `Capsule.{ Home.String Login.Vector<String> }`.
  The type takes its own name in the file's namespace and the position
  holds it by name (`brief: Brief`). 14.x refused such a position as
  `Expected.Reference`; a file that does not write one generates as before.
- Library API: `File::Sema(Sema)` is `File::Memory(Memory)`; `File` and
  `Root` gain `Operation`; `TypeDeclaration::Struct` and `Variant::Struct`
  hold `Vec<Position>` (`Position::Referenced(Reference)` or
  `Position::Declared(TypeDeclaration)`) where they held `Vec<Reference>`.
  No consumer under `/git` names these types; the build-script consumers
  only call `Potential<File>`, `Actualizing` and `Generating`.

To deploy, in each consumer:

1. Rename the head of every file headed `Sema` to `Memory`; nothing else in
   the file changes. Rename the file where its name says `sema`, if the
   consumer wants the generated module named for it.
2. Regenerate the committed Rust and run its tests. The generated Rust of a
   renamed file is byte-identical to 14.2.0's.
3. Repin ethos-zero; bump the consumer's own version where it publishes the
   generated module.

No live consumer uses the Sema root (corrected after 15.0.0; flow 3ec648
report `sema-to-memory.md`). The seven `.ethos` files under `/git` headed
`Sema` are not ethos-zero consumers: spirit-ethos and core-ethos (core-schema)
are frozen, and core-ethos's fixture is its own bootstrap reader's; spirit's
schema is deprecated; five of the seven are in an older dialect ethos-zero
refuses under either head; primary-next holds one as report evidence and two
as flow f6db8d's witnesses. None pins ethos-zero, and nothing is generated
from any of them, so the rename has nowhere to deploy.

The Flow Nexus's four files under `fixtures/print/` now generate, Operation
and Memory included, and still print back byte-identical; their generated
Rust is committed under `tests/generated/flow-*.rs`. The Library, Operation
and Memory modules compile and round-trip as datom text. The Signal's
does not compile yet: its archived types carry the Library's `Voice`,
`FlowId` and `Event`, and a Library type does not derive rkyv (closed by
16.0.0).

## 14.0.0: capability inputs are traits

What breaks: a concrete type in a capability's input is refused, where
13.0.0 accepted it and wrote it as the parameter's type. The refusal is
`Rejected.{ file { line column } Conceptual.{ [ path ] TraitWanted.<Name> } }`,
the line and column naming the input. A trait name in an input, which
13.0.0 refused as `Role.<Trait>`, now generates a method parameter bounded
by that trait (`fn resolve<N: Textualizable>(&self, input: N) -> Self`), or
the trait's associated type where one is already bounded by that trait.
An imported name in an input is taken as a trait: where it names a type,
the generated bound names a type and rustc refuses the generated module.
The `Error` contract gains `Problem.TraitWanted.String`.

To deploy, in each consumer:

1. Run `ethos-zero 'Check./abs/file.ethos'` on every ethos file it owns.
2. For each `TraitWanted`, name the trait the input wants and put it in the
   input: declare it (`Textualizable.[ textualize.[ String ] ]`) or import
   it, or use `Self` or a parameter of the trait's head. The implementer
   then writes `fn name<N: Trait>(…, input: N)` and calls the trait's
   capabilities on the input.
3. For an imported type in an input, which Check cannot see, regenerate
   and compile: rustc's `expected trait, found struct` names it; replace
   it as in step 2.
4. Regenerate the committed Rust, update the hand-written implementations
   to the generic signatures, and bump the consumer's own major version
   where the generated trait is public.

Contracts that depend on this, found by generating every `.ethos` file
under `/git` with 13.0.0 and with 14.0.0 and comparing (2026-10-02):

- Refused by 14.0.0 and accepted by 13.0.0: none.
- Imported concrete types in inputs, now generated as bounds that rustc
  refuses on regeneration:
  - `github.com/LiGoldragon/protos/protos-kinds.ethos`:
    `BoundedProtosizable.protosize_with!{ [ ReaderBudget ] … }`.
  - `github.com/LiGoldragon/datom-codec/datom-codec-kinds.ethos`:
    `DatomForming.datom_form.{ [ Path ] … }`, `Datomizable.datomize.{ [ Path ] … }`,
    `Composing.compose:{ [ Datom Budget ] … }`,
    `Compositional.from_positions:{ [ Positions ] … }`,
    `Composable.compose.{ [ Budget ] … }`, `Composable.compose_positions.{ [ Budget ] … }`,
    `Actualizing.actualize!{ [ Budget ] … }`.
  - The vendored copies of both in
    `github.com/LiGoldragon/primary-next/tools/messaging-codec/vendor/`.
- Newly accepted: `primary-next/flows/f6db8d/witnesses/substrate/probe-ethos/sized-kind.ethos`
  (`c:[ Sized ]`, a trait in a yield).

Correction (14.2.0): `datom-codec/datom-codec.ethos` at 58474fd was refused
by 14.x (`TraitWanted.Path`, its second declaration of `Datomizable` with
`Path` in the input), so the `dependency-ethos` check against it failed; the
scan above missed it. datom-codec 0930abc gives its declarations one home in
`datom-codec-kinds.ethos` and names them (`Branchable`, `Budgeted`,
`Positional`, `Composable`); protos 0.32 names `Spendable`. Both schema files
now generate, and their generated Rust compiles in their own repositories.

## 14.2.0: the print is protos'

The vertical layout moved into protos 0.32, whose `textualize` is now the
canonical vertical print; ethos-zero keeps only the sweet form of a file
(its root's head, then each section from the first column) and writes each
section with protos. One difference from 14.1.0: an empty `[]` or `{}` is a
leaf, so a structure whose only elements with brackets are empty sits on one
line. The CLI's datom replies stay on one line, through protos' `compact`.

Pins: protos 109797e (0.32.1), datom-codec 0930abc (0.32.1); datom-codec
renamed `Pathing`, `Budgeting`, `Positioning` to `Branchable`, `Budgeted`,
`Positional`, and a datom written with `textualize` is vertical (a generated
Sema record prints `{ root\n  [ { first 1 } ] }`).

To deploy: a consumer of the library repins and runs its tests; an expected
one-line datom text of a nested structure becomes the vertical print, or the
consumer calls `protos::Compactable::compact`. CLI users see no change.
