<h1 align="center">
    <img width="90px" height="auto" src="https://raw.githubusercontent.com/jamesgober/jamesgober/main/media/icons/hexagon-3.svg" alt="Triple Hexagon">
    <br><b>CHANGELOG</b>
</h1>
<p>
  All notable changes to <code>define-err</code> will be documented in this file. The format is based on <a href="https://keepachangelog.com/en/1.1.0/">Keep a Changelog</a>,
  and this project adheres to <a href="https://semver.org/spec/v2.0.0.html/">Semantic Versioning</a>.
</p>

---

## [Unreleased]

---

## [0.12.0] - 2026-12-30

What building derive-err showed, and one addition for programs that show
problem details.

### Added

- `CodeInfo::has_own_public`: whether the entry's public text was written by
  its owner (`#[public("...")]` or `with_public`) rather than being the
  category's default. `with_category` puts the default back and clears it;
  `new` and retired entries start without it. A program that shows problem
  details can send a marked text to a client with the code and the
  documentation link.

### Changed

- `{field:p}` in a plain message prints the pointer the field holds, as
  thiserror does. It printed where the field is stored. Every other format
  flag was already the same as thiserror's and is now tested beside it
  (`tests/format_flags.rs`). **Output changes** for messages that use `:p`.
- `Merged::fingerprint_with_text` includes whether each entry's public text
  is its owner's. Its layout tag is now `define-err/pack-text/2`, so its
  values differ from 0.11's. `Merged::fingerprint` is unchanged.

### Generated code

- A catalog entry calls `with_public` only for a written `#[public]`; the
  category's default text comes from `with_category`, as before.
- `__private::ShownViaAny` returns `__private::Shown<T>`, which hands every
  formatting trait, `Pointer` included, to `T`.
- `__private::DERIVE_ERR_NEEDS_DEFINE_ERR_0_12`: the marker derive-err's
  output names, so a wrong pairing is one plain error.

---

## [0.11.0] - 2026-12-30

Error packs: a program built from many packages merges their errors into
one error system at boot, with every conflict named.

### Added

- `pack::ErrorPack`: one `static` per package naming its namespaces,
  catalogs, level names, project kinds, and the packs of its sub-packages.
  `Display` writes the name and version.
- `pack::KindSlot`: a project kind named, not numbered. Its bit is written at
  boot; until then `get` returns `Kinds::NONE`.
- `pack::merge` and `pack::Merged` (`alloc`): walks the tree once per pack
  and refuses, in order, a namespace claimed twice, a code outside its pack's
  namespaces, a code defined twice, a level name with two meanings, and more
  than 32 project kinds. `Merged` resolves level names and aliases, gives
  each kind name its bit in sorted order, lists the kind names more than one
  pack uses (`shared_kinds`), and binds every slot (`bind_kinds`).
- `Merged::fingerprint`, a 64-bit hash of what the codes, levels, and kinds
  mean, the same on every platform and in every build, for checks between
  nodes; `Merged::fingerprint_with_text` adds the wording. The byte layout is
  in `docs/STABILITY-1.0.md`.
- `pack::PackError`, naming both sides of each conflict and the fix.
- `docs/ONE-ERROR-SYSTEM.md`: how every package reports into the one reporter
  the program installs, with a diagram, the setup, and the checks at boot.
  Linked from the README.
- `benches/contention.rs`: the verbs with a reporter installed, from one
  thread up to every core. First figures in `docs/PERFORMANCE.md`.

### Removed

- `Namespace::code`, which did what `Code::new(namespace, number)` does.

---

## [0.10.1] - 2026-11-25

The polish pass, continued: the performance figures measured again on a
quiet machine, and a smaller unsafe module. The API and the generated code
are unchanged.

### Changed

- The write-once slot behind `set_reporter` and `set_creation_hook` keeps the
  value and the place it was installed in one cell, so the crate's only
  unsafe module has three unsafe sites instead of five. A loser of the
  install race now always reads a location from the same write as the value.
- `docs/PERFORMANCE.md` has new figures from a quiet machine. Every hot path
  is 5% to 50% faster than the figures taken under load showed, `Code`
  `Display` (14.3 ns) and `warn()` after its first delivery (4.75 ns) meet
  their targets, and a clean build of 20 enums is 66% faster than with
  thiserror. `benches/baseline.txt` is regenerated from this run.
- `Category::exit_code` says that only `DataLoss` exits 74, and that a program
  wanting 74 for a failed read or write sets the exit code itself.

---

## [0.10.0] - 2026-11-12

Fixes from an independent review. Outside text can no longer pass for a
generated error's identity or reach a record's public message, and a build
can hold only one copy of the crate's facade. A breaking release: see
"Migrating from 0.9" below.

### Security

- On Rust 1.81 to 1.89, std's string errors (`io::Error::other(String)`,
  `io::Error::new(kind, String)`, `Box<dyn Error>::from(String)`) return their
  message from `description()`, so a peer's error text shaped like a probe was
  read as a generated error: any code, category, severity, and kinds, and a
  public message that `ErrorRecord.public` carried as client-safe text. Now:
  - the probe carries no public message, and a record built from
    `&dyn Error` sets `public` to the category's sentence;
  - `identify` refuses an error whose `Display` also begins with the probe's
    magic, which a generated type never does;
  - records and the facade check `io::Error` before the probe.
  The CI job on Rust 1.81 runs the test that fails without these.
- A second copy of define-err in one build is a resolve error from 0.10 on
  (`links = "define_err_facade"`, an empty `build.rs`). Every 0.x minor has
  its own reporter slot, so events sent through another copy reached no
  reporter, and nothing showed it.
- The kinds mask is read whole. It was two 32-bit halves, so a verb that ran
  during `set_kinds_mask` could filter with half of each mask and drop an
  event that both masks pass. 64-bit targets use one atomic; others a
  sequence lock that never blocks a verb.
- `ChainEntry::has_control` and the record's one-line `Display` cover the
  bidirectional embeddings, overrides, and isolates (U+202A to U+202E,
  U+2066 to U+2069), which a log viewer uses to reorder a line.

### Added

- `catalog::Catalog` (`alloc`): several crates' catalogs indexed once, with
  `find` by binary search. `Catalog::new` checks for duplicate codes, so one
  call at boot fails closed and gives the index.
- `would_deliver(severity, kinds)`: whether an event would reach the reporter
  now, for a caller that would otherwise build a record only to have it
  dropped.

### Changed

- `deprecated(item)` warns once per item at each call site, so one call in a
  loop over a configuration file's keys reports every deprecated key. It was
  once per call site, which reported only the first. `deprecated!` and
  `warn` are unchanged.
- `catalog::check_unique` sorts with `alloc` (O(n log n)); when codes collide
  more than once, it names the smallest. Without `alloc` it compares pairs as
  before.
- A generic or lifetime-parameterised type in `define_errors!` gets a message
  that says so, instead of one about metadata attributes.
- `identify` on a generated type costs about 16 ns more (38 ns floor), for
  the `Display` check. A filtered `report` does not make it.
- `docs/API.md` gives the measured cost of each operation from
  `docs/PERFORMANCE.md` in place of the estimates written before 0.6.

### Removed

- `Identity::has_public` and `Identity::public`. Through `&dyn Error`, the
  text could be a forger's. Use `ErrorInfo::public_message()` on the typed
  value, or the code's catalog entry.

### Generated code

- The probe no longer sets flag bit 0 or appends `|` and the public message.
  `__private::ProbeBuf::new` loses its last argument (`public`), and
  `__private::probe_len` keeps its signature and its 512-byte check of the
  public message but no longer counts it. The decoder still accepts a 0.9
  probe and ignores its text. `docs/GENERATED-CODE.md` and
  `tests/golden/probe.txt` have the new layout.

### Migrating from 0.9

- Move every crate in the build to 0.10 at once: Cargo now refuses two
  copies from 0.10 on. Copies from 0.9 and older are not refused; find them
  with `cargo tree -d -i define-err`.
- Replace `identity.public` with `err.public_message()` on the typed value,
  or with the `public` field of the code's `CodeInfo`
  (`catalog::Catalog::find`). Drop `identity.has_public`.
- A record's `public` built from `&dyn Error` is now the category's
  sentence. To keep a variant's own `#[public]`, set it from the typed
  value: `record.public = err.public_message().into()`.
- Code that counted on `deprecated(item)` reporting only once per call site
  now sees one event per distinct item.

---

## [0.9.3] - 2026-11-09

The polish pass, continued: a type with many codes compiles faster.

### Added

- `docs/STABILITY-1.0.md`, a draft of what 1.x will keep and how each promise
  is checked. It binds nothing before 1.0.

### Changed

- A block with many codes type-checks faster: the duplicate-code check sorts
  the numbers instead of comparing every pair, so it grows with n log n, not
  the square of the count. A type of 1,000 variants with codes spends about
  3 seconds less in the compiler. The check, its messages, and the generated
  code are unchanged.

---

## [0.9.2] - 2026-11-08

The polish pass, continued: an enum in the forms people write now reaches 500 variants
at the default recursion limit.

### Fixed

- An enum not written in the canonical form no longer runs into the default
  `recursion_limit` at a few dozen variants. Twelve variants with
  `#[category]` before `#[code]` failed, as did 32 thiserror-style variants
  such as `Io(#[from] io::Error)`, and a little over a hundred once any one
  variant was irregular. Variant attributes in any order, doc comments among
  them, and unnamed tuple fields are now read 32 variants per macro step, so
  500 variants of these forms compile at the default limit (NFR-6).

### Changed

- A large enum with metadata expands faster: one of 1,000 variants took 6
  seconds of compiler time instead of 28, one of 500 took 2.3 instead of
  4.1. Smaller enums are unchanged.

### Generated code

- Unnamed tuple fields are bound by position, `__define_err_0` for the
  first, with or without a field marker; a `#[from]`, `#[source]`, or
  `#[location]` field used to be `__define_err_source` or
  `__define_err_location`. The names are hygienic, so no user code sees
  them. No `__private` item changed.

---

## [0.9.1] - 2026-11-08

The polish pass, continued: two hot paths made faster, with nothing else
changed.

### Changed

- `Code`'s `Display` is about 10% faster: each character and digit is
  computed on its own instead of by repeated division. The text is
  unchanged.
- `ChainEntry::has_control` is found eight bytes at a time: about four
  times faster on a message of a hundred bytes or more. It means what it
  meant.

---

## [0.9.0] - 2026-11-08

The beta. The first release of the pre-1.0 polish pass: the security
re-run's one finding, a faster plain enum, and a test or a check for every
requirement.

### Fixed

- A malformed `#[category]`, `#[severity]`, `#[kinds]`, `#[public]`,
  `#[action]`, or `#[retryable]` is reported once. A malformed category used
  to be reported seven times, once by each value that reads it.
- A variant with two `#[from]` fields is reported once, as a variant with more
  than one source field.
- `#[code(4294967295, help = "...")]` is rejected as out of range. 0.8.0
  took that number for the stand-in of a code with no number literal, so it
  skipped the range check and the code read as a placeholder. `__private`:
  `check_number` no longer skips `INVALID_NUMBER`; the block calls it only for
  a code whose number is a literal.

### Changed

- A plain enum (no namespace, no metadata, every message a literal) expands
  in one pass over its variants. The generated code is unchanged; a rebuild
  of a 500-variant enum is 28% faster.

### Added

- `tools/invariants.py`, run by CI: no runtime dependency in any feature mode,
  `unsafe` only in `src/facade/slot.rs` with a `SAFETY:` comment on every
  line, the codes modules independent of the facade, a compile-fail case for
  every message of `define_errors!`, and the size of `src`.
- 23 compile-fail cases, one for each message that had none, and one showing
  that a generated enum is `#[non_exhaustive]` in the crates that use it.
- A property test for `short_file`: what it returns is always a suffix of
  its input, and a relative path comes back unchanged.

---

## [0.8.0] - 2026-11-05

The alpha. Five crates in four repositories were migrated onto 0.7.0 as draft
pull requests, with byte-identical messages; what they found is fixed here.

### Added

- `short_file` and `TrailEntry::short_file`: a location's file as a log
  should show it. A registry path, which names the home directory, is cut to
  the crate's directory (`page-db-1.0.0/src/error.rs`); a relative path is
  unchanged (threat T17).

### Fixed

- A `PathBuf`, `Path`, or `&Path` field named in a plain message shows
  through `display()`, as with thiserror (with the `std` feature, a
  default). It used to be a compile error (`PathBuf` does not implement
  `Display`), so a thiserror message such as `"file not found: {0}"` on a
  `PathBuf` could not be kept as written. Every other field formats exactly
  as before.
- `#[cfg(...)]` on a whole type compiles out its impls with it. They used to
  stay, and fail to compile once the type was gone.
- A `#[code]` without `help`, or with its fields out of order, reports that
  one error. Two of them in a block also reported a false duplicate code.

### Changed

- Examples, docs, and test data use neutral names (`ServiceError`,
  namespaces `SVC`, `JOB`, and `IO`, `docs.example.com`). No behaviour or
  format changes.

### Generated code

- A plain message's `Display` arm first rebinds each field to
  `(&&__private::Wrap(field)).__define_err_shown()`, the dispatch of
  `ShownViaPath` and `ShownViaAny`, which the `Display` impl imports once.
  New `__private` items: `shown_of!` (the same dispatch as a macro),
  `ShownViaPath`, `ShownViaAny`, `check_number`, `INVALID_NUMBER`.
  `check_block` skips `INVALID_NUMBER`. The impls of a type with `#[cfg]`
  sit in one `const _` block carrying those `cfg` attributes.
  `docs/GENERATED-CODE.md` has the details.

---

## [0.7.0] - 2026-11-04

Hardening. Every threat in `docs/SECURITY.md` has a passing attack test,
each of the seven fuzz targets ran 24 hours with no finding, and every verb
ran from 64 threads for 8 hours with exact counts and flat memory. No public
API changes.

### Added

- `docs/SECURITY.md`: threats T1 to T17 with each defence, its cost, and its test, and what is not defended, forged probes above all.
- `docs/ARCHITECTURE.md` and `docs/PLATFORM-NOTES.md`.
- Attack tests for every threat (`tests/attack*.rs`), a stress and soak of every verb from 64 threads (`tests/stress.rs`), and the fuzz target `kinds_display`.

### Fixed

- A panic in a reported error's own `description()` is contained like a panic in `receive`, and counted in `stats().reporter_panics`. It used to unwind into the caller of `report`, `report_with`, or `soft`. Cost: a filtered `report` takes about 0.4 ns more, a delivered report of a foreign error about 1.5 ns more; `docs/PERFORMANCE.md` has the figures.

### Changed

- The panic guard checks and sets its flag in one thread-local access.
- `benches/baseline.txt` holds 0.7.0's floors.

---

## [0.6.0] - 2026-11-03

Optimisation. Every target in `dev/PLAN.md` 11.1 is met or has a reviewed
reason in the decision log (D-060). No public API changes.

### Added

- `docs/PERFORMANCE.md`: every target, what was measured, how, and where.
- Benchmarks against `log` and error-forge: `benches/codes.rs`,
  `benches/facade.rs`, `benches/record.rs`, and `benches/floor.rs`, which
  stays stable on a busy machine. `benches/baseline.txt` and
  `tools/bench-compare.py` fail a regression over 5%.
- `tools/build-time/compare.py` times clean and incremental builds against
  thiserror and refuses a build that compiled nothing. `tools/asm/` is the
  crate whose assembly `docs/PERFORMANCE.md` reads.

### Changed

- A plain enum (no namespace, no metadata, nothing transparent) expands to
  what `docs/GENERATED-CODE.md` always described, with literal probes: a clean
  build of 20 enums is 77% faster than with thiserror.
- The identity probe decodes eight digits at a time, in the same format and
  with the same validation: `identify` 51 ns to 29 ns, foreign errors 8 ns to
  2 ns.
- `report` below the minimum severity reads two digits of the probe: 99 ns to
  6 ns. `report` delivered: 96 ns to 49 ns.
- `warn()` after a site has fired: 41 ns to 16 ns, with a new site hash.
- `Code`'s `Display`: 73 ns to 39 ns.
- The empty path of `notice`, `warn`, `trigger`, and `deprecated` is one load
  and a branch, with nothing set up first; `warn()` 3.7 ns to 0.5 ns.

### Fixed

- A non-ASCII type or variant name is a compile error, as documented. It
  compiled, and `identify` then returned `None` for it.

### Internal

- `__private::check_names` is new, for the plain arm. `probe_len` rejects a
  non-ASCII name. Both are in `docs/GENERATED-CODE.md`.

---

## [0.5.0] - 2026-11-02

The reporting facade and the owned record. Feature complete.

### Added

- The reporting facade: `Reporter`, `set_reporter`, `set_boxed_reporter`,
  `is_installed`, `reporter`, `reporter_installed_at`, `flush`; the verbs
  `report`, `report_with`, `report_record`, `notice`, `notice_with`, `warn`,
  `warn_with`, `trigger`, `deprecated`, `soft`, and the macros `notice!`,
  `warn!`, `trigger!`, `deprecated!`; `Event`, `Verb`; `WarnMode`,
  `set_warn_mode`, `set_min_severity`, `set_kinds_mask` and their readers;
  `stats` and `FacadeStats`; `InstallError` and `Slot`. One atomic load with
  nothing installed. With `std`, a verb called inside a reporter is dropped
  and counted, and a panic inside one is caught and counted. On targets
  without compare-and-swap the verbs compile to nothing.
- Once per call site: an exact flag behind the macros, a lock-free 512-site
  table behind the functions, and an overflow counter, so a warning is never
  lost to the table. A warning that could not be delivered keeps its site.
- The creation hook: `CreationHook`, `CreationInfo`, `Annotate`,
  `set_creation_hook`, `creation_hook`.
- `ErrorRecord`, `RecordLimits`, `ChainEntry`, `TrailEntry`, `TrailStep`: an
  owned, bounded snapshot of an error, with `from_error`, `from_event`,
  `new`, the `push_*` methods, and a one-line `Display`.
- `testing::capture` and `CaptureReporter`: per-thread capture for tests of
  code that reports.
- `#[cfg]` on variants and on plain fields of braced variants and structs.
- `Identity::public`: a variant's `#[public]` text, readable through
  `&dyn Error`.
- `docs/FACADE.md`, `docs/MIGRATION.md`, `docs/CODES.md`; examples `plain`,
  `codes`, `facade`, `migration_before_after`, and the `examples/no_std`
  crate, built on all four bare-metal targets in CI.
- Tests: loom models of the slot, settings, site flags, and table, with a CI
  job; facade tests of every verb, filter, and guard; record bounds, with a
  property test, the fuzz target `record_from_chain`, and exact allocation
  counts; every verb checked allocation-free in every state.

### Generated code

- New `__private` items: `probe_len`, `Site`, `notice_args`, `warn_ready`,
  `warn_site`, `trigger_args`, `deprecated_site`.
- `ProbeBuf` is now `ProbeBuf<const N: usize>`, exactly as long as its
  probe, and `new` takes `transparent: bool` and `public: Option<&str>`.
- The probe adds `|` and the public message when flag bit 0 is set;
  `tests/golden/probe.txt` updated. A public message longer than 512 bytes
  is a compile error.
- Arms, `From` impls, constants, catalog entries, and the block's checks
  carry a variant's `#[cfg]`, copied from the input.

### Changed

- `docs/API.md`, `docs/GENERATED-CODE.md`: the items above, and the behaviour
  of filtered warnings.

---

## [0.4.0] - 2026-11-02

Codes and metadata.

### Added

- Codes: `Namespace` (1 to 6 characters, width 1 to 8 digits), `Code` (a
  `NonZeroU64`, so `Option<Code>` is 8 bytes) with `new`, `namespace`,
  `number`, `is_generic`, `as_u64`, `identity`, `from_u64`, `parse`,
  `Display` (`DB-0042`), and ordering and hashing by identity, the width
  ignored; `CodeParseError`, whose message never repeats the input;
  `namespace!` and `code!` for constants checked at compile time.
- `Severity` (OpenTelemetry 1 to 24, a `NonZeroU8`) with the named levels,
  `at::<N>`, `new`, `saturating`, `band`, `otel_name`, `label`, `parse`;
  `Band`; `LevelNames`.
- `Category` (the 16 gRPC canonical codes without `OK`) with `http_status`,
  `grpc_code`, `from_grpc`, `exit_code`, `is_transient`, `retry_advice`,
  `may_retry_automatically`, default severity, action, and public message,
  `name`, `parse`, and `from_io_kind`; `RetryAdvice`; `Action`.
- `Kinds`: a 64-bit mask with 14 platform bits, 32 project bits
  (`project::<N>`, `try_project`), set operations, `Display`, and an iterator.
- `ErrorInfo` complete: `code`, `code_info`, `category`, `severity`,
  `kinds`, `public_message`, `help`, `action`, `is_retryable`,
  `retry_after`, with defaults; implemented for `std::io::Error` (with
  `std`).
- The catalog: `CodeInfo` (const `new` and `with_*`), `CodeState`
  (`Active`, `Deprecated` with its replacement, `Retired`), `CodeInfo::url`
  with `UrlDisplay`, `catalog::find`, `catalog::check_unique` and
  `DuplicateCode`.
- The identity probe: `identify`, `innermost_code`, and `Identity` read the
  code, severity, category, kinds, and type name of a generated error held
  as `&dyn Error`, with strict validation of every field.
- `define_errors!`: the block header `namespace = "DB"` (with `width = N`),
  `docs = "..."`, and `retired = [...]`, in any order; `#[code(n, name =
  NAME, help = "...", title = "...", deprecated = "since", replacement =
  n)]`; `#[category]`, `#[severity]`, `#[kinds]`, `#[public]`, `#[action]`,
  `#[retryable]`, `#[retry_after(secs = n)]`, and the `#[retry_after]` field
  marker; generated code constants and `Type::CATALOG`; every `ErrorInfo`
  method; the probe in `description()`. Transparent variants forward
  metadata to the inner value, and fall back to their own when it has none.
- Compile-time checks, each reported once: namespace and width, number
  range, duplicates (retired numbers included, with rustc marking the second
  literal), replacements, the docs placeholder, severity range, project bit
  range, attribute order, repeated attributes, metadata on an enum, and type
  names over 128 bytes. 48 compile-fail tests.
- `prelude`: adds `Action`, `Category`, `Code`, `Kinds`, `Severity`.
- Tests: golden files for code packing, probe strings, category tables,
  severity names, and kind bits; property tests (proptest) for codes,
  severity, kinds, and probes; edge cases E-33 to E-64 and E-87 to E-89;
  the allocation check extended to codes and probes.
- Fuzz targets `code_parse`, `code_from_u64`, `severity_parse`,
  `category_parse`, and `probe_decode` (`fuzz/`), built in CI.

### Generated code

- New `__private` items: `namespace`, `namespace_or_placeholder`, `code`,
  `code_or_placeholder`, `retired_code`, `severity`, `check_block`,
  `check_docs`, `catalog_len`, `catalog`, `ProbeBuf`, `forward_probe`,
  `description_of!`, `retry_after_of!`, the `DescribeVia*` and `RetryVia*`
  dispatch traits, and the `platform_kinds` and `named_levels` modules.
  Every type now implements every `ErrorInfo` method and `description()`.
  `docs/GENERATED-CODE.md` describes each.

### Changed

- The probe carries the code's full value, width included, so an
  identified code displays as it was defined (`SVC-00001`);
  `tests/golden/probe.txt` updated before any release carried probes.
- `docs/API.md`: the `#[code]` argument order, the deprecated note, the
  `io::ErrorKind` mapping, the transparent fallback, and when a numeric
  severity or project bit is checked.
- `dev/ROADMAP.md`: a pre-1.0 polish pass in 0.9.x that revisits every
  accepted gap, deferred item, and missed target, retunes performance, and
  repeats the security and edge-case review; anything still open goes into
  the 1.0 readiness note.

---

## [0.3.0] - 2026-10-29

The thiserror-parity core.

### Added

- `define_errors!`: enums and structs (braced, tuple, unit) with `Display`
  from `=> "message"` (fields by name, any format spec, `{{` and `}}`),
  extra format arguments `=> ("...", expr, name = expr)`, and
  `=> transparent`; `core::error::Error` with `source()` from `#[source]`,
  `#[from]`, or a field named `source`, including `Option<E>`, boxed
  `dyn Error` (three forms, with `alloc`), and `&'static dyn Error`;
  `From` conversions from `#[from]`, marked `#[track_caller]`, filling a
  `#[location]` field with the line of the `?`; `#[derive(Debug)]` unless
  `#[manual_debug]`; `#[non_exhaustive]` on enums unless `#[exhaustive]`;
  doc comments and lint attributes passed through; several types per block;
  tuple-field binding names (`ShortRead(page: u64, got: usize)`) and unnamed
  tuple fields.
- `ErrorInfo` with `location()` and `type_name()` (`"Type::Variant"`),
  implemented by every generated type; `transparent` variants forward both.
- `Location` and `here()`.
- `Secret<T>`: prints `[redacted]` under `Display` and `Debug` with any
  flags (width, fill, and alignment honoured; precision ignored), with
  `new`, `expose`, `into_inner`, `From<T>`, and no `Deref` or `PartialEq`.
- `prelude`: `define_errors!`, `ErrorInfo`, `Location`, `Secret`.
- Compile errors that name the problem and the fix for every misuse
  (unknown attributes, two sources, two locations, two markers on a field,
  `#[from]` with extra fields, `transparent` without exactly one field, a
  missing message, a bad message form, `#[exhaustive]` on a struct, a source
  field that is not an error), with 23 compile-fail tests.
- Tests: a conformance suite against thiserror (byte-identical `Display` and
  `source()` chains), a 500-variant enum at the default `recursion_limit`,
  generated code without the prelude and next to types named `Error`,
  `Result`, `Option`, `Box`, `Display`, `Location`, `Code`, size and auto-trait
  checks against hand-written and thiserror enums, and a counting allocator
  proving construction, `Display`, `source()`, `ErrorInfo`, `From`, and
  `Secret` formatting allocate nothing.
- A criterion benchmark of construction and `Display` against thiserror and
  hand-written code.

### Changed

- `docs/GENERATED-CODE.md` describes the expansion as built: `source()` and
  `location()` are always generated, arms bind fields with `ref` on
  `match *self`, impls carry `#[allow(deprecated)]`, and the `__private`
  dispatch items are listed.
- `docs/API.md`: the canonical form and the recursion note, the attributes
  passed through, and which fields must be `Secret`.
- CI: dependencies for the 1.81 jobs are resolved against `rust-version`, and
  the compile-fail tests run in their own job pinned to Rust 1.99.

---

## [0.2.0] - 2026-10-29

The design lock, approved by James. No functional code yet.

### Added

- `docs/API.md`: the complete public API of 1.0 with signatures, behaviour,
  errors, costs, examples, and the version each item arrives in:
  `define_errors!` (grammar, messages, sources, `transparent`, structs,
  codes, metadata attributes, compile errors, limits, the thiserror
  mapping), `ErrorInfo`, `Location` and `here`, `Namespace`, `Code`,
  `CodeParseError`, `Severity`, `Band`, `LevelNames`, `Category`,
  `RetryAdvice`, `Action`, `Kinds`, the catalog (`CodeInfo`, `CodeState`,
  `UrlDisplay`, `catalog::find`, `catalog::check_unique`), the identity
  probe (`identify`, `innermost_code`, `Identity`), `Secret<T>`, the
  reporting facade (`Reporter`, `set_reporter`, `report`, `report_with`,
  `report_record`, `notice`, `warn`, `trigger`, `deprecated`, `soft`,
  filters, `Event`, `stats`, the creation-hook slot), `ErrorRecord`, and
  `testing::capture`.
- `docs/GENERATED-CODE.md`: what `define_errors!` expands to, form by form,
  the identity probe format, the compile-time checks, and the hidden
  `__private` surface with its versioning rule, for the attribute front end.
- `tests/golden/`: code packing, probe strings, category tables, severity
  names, and kind bits, written before the code that produces them.

### Changed

- `dev/PLAN.md`: open decisions OD-4 to OD-22 answered; decisions D-008 to
  D-022, including report-err's requests (a non-zero niche in `Code`,
  `ErrorRecord::new` and `push_chain`, `report_record`, and the creation-hook
  slot, all accepted); one error type `InstallError` for both write-once
  slots; verb macros called by path, not in the prelude; transparent
  variants forward the identity probe; a new defence idea.
- `dev/ROADMAP.md`: 0.1.0 and 0.2.0 marked done; 0.5.0 lists the new items
  FAC-20, FAC-21, and REC-07.
- README, crate documentation, and install snippets for 0.2.0.

---

## [0.1.0] - 2026-10-23

The scaffold and the plan. No functional code yet; this release claims the name.

### Added

- Crate manifest: edition 2021, MSRV 1.81, no dependencies, features `std`
  (default, implies `alloc`), `alloc`, and `testing` (implies `std`),
  `Apache-2.0 OR MIT` license, README, REPS, `deny.toml`, `clippy.toml`,
  `rustfmt.toml`, `.editorconfig`, `.gitattributes`.
- `#![no_std]` crate root with `alloc` and `std` linked by their features,
  the `VERSION` constant, and the lint set: `unsafe_code` and `missing_docs`
  denied, `unwrap`/`expect`/`panic` and printing denied in library code.
- CI on Linux, macOS, and Windows, each on x86_64 and aarch64, on stable and
  1.81, with clippy and tests in four feature modes (default, all, none,
  `alloc` only); documentation built in three modes; `no_std` builds for
  `thumbv7em-none-eabihf`, `thumbv6m-none-eabi`,
  `riscv32imac-unknown-none-elf`, and `wasm32-unknown-unknown`; Miri;
  `cargo package`; `cargo audit` and `cargo deny`.
- `dev/PLAN.md` (purpose, position in the error collection, scope,
  requirements, the `define_errors!` grammar and the generated-code
  contract, codes, severity, categories, kinds, the identity probe, the
  reporting facade, `ErrorRecord`, the API by tier and grade, threats T1 to
  T17, performance targets, the testing plan with edge cases E-1 to E-100,
  the migration plan for existing thiserror users, open decisions, and the
  decision log D-001 to D-007), `dev/DIRECTIVES.md`, and `dev/ROADMAP.md`.
- `docs/API.md` with what 0.1.0 exposes.

[Unreleased]: https://github.com/jamesgober/define-err/compare/v0.12.0...HEAD
[0.12.0]: https://github.com/jamesgober/define-err/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/jamesgober/define-err/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/jamesgober/define-err/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/jamesgober/define-err/compare/v0.9.3...v0.10.0
[0.9.3]: https://github.com/jamesgober/define-err/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/jamesgober/define-err/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/jamesgober/define-err/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/jamesgober/define-err/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/jamesgober/define-err/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/jamesgober/define-err/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/jamesgober/define-err/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/jamesgober/define-err/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/jamesgober/define-err/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/jamesgober/define-err/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/jamesgober/define-err/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jamesgober/define-err/releases/tag/v0.1.0
