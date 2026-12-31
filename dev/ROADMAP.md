# define-err - Roadmap

> Path from scaffold to a stable 1.0. Each phase has hard exit criteria and ends with the release routine (bump, CHANGELOG, release notes, local gate, push, green CI, tag, GitHub release, `cargo doc`, `cargo publish`).
> Design, API item ids (ROOT-, DEF-, CODE-, SEV-, CAT-, KND-, INF-, PRB-, SEC-, FAC-, REC-, TST-), requirements (FR-, NFR-), threats (T1 to T18), and edge cases (E-1 to E-100): [`PLAN.md`](./PLAN.md).
>
> **Anti-deferral rule:** no listed task moves to a later phase unless this file records the move and the reason, with a decision-log entry in `PLAN.md`. P0 items ship in the version listed and never move.
>
> **Consumers waiting on this crate:** L2 (`derive-err`) starts from `docs/GENERATED-CODE.md` once 0.2 is approved; L3 (report-err) needs the 0.2 answers to its requests X-1 to X-12 before its 0.4.

## v0.1.0 - Scaffold (DONE, 2026-10-23)
Exit: CI green on every job; the crate published to claim the name.
- [x] Repository `jamesgober/define-err` created and cloned to `error-collection/define-err` (D-001).
- [x] Manifest (edition 2021, MSRV 1.81, features `std` (default), `alloc`, `testing`, zero dependencies), README, CHANGELOG, REPS, dual license, `deny.toml`, `clippy.toml`, `rustfmt.toml`, `.editorconfig`, `.gitattributes`.
- [x] `src/lib.rs`: `#![no_std]`, crate docs, lint attributes (`deny(unsafe_code)`, `deny(missing_docs)`, `docsrs`), `VERSION` (ROOT-01), one test per feature mode (D-005).
- [x] `dev/PLAN.md` (the specification as the plan, decision log D-001 to D-007), `dev/DIRECTIVES.md`, `dev/ROADMAP.md`.
- [x] CI: Linux, macOS, Windows on x86_64 and aarch64, stable and 1.81, four feature modes; `no_std` cross-check job; Miri; package; security job (D-007).
- [x] CI green on all 20 jobs, tagged `v0.1.0`, GitHub pre-release, published on crates.io (2026-10-23).

## v0.2.0 - Design lock (DONE, 2026-10-29)
Exit: James approves `docs/API.md` and `docs/GENERATED-CODE.md`.
- [x] `docs/API.md` for every item in `PLAN.md` section 8 (signatures, errors, examples), each marked with the version it arrives in (2026-10-23).
- [x] `docs/GENERATED-CODE.md`: the contract of `PLAN.md` 7.5 with full expansions for every form of 7.4 and the `__private` versioning rule, ready for the L2 owner (2026-10-23).
- [x] Probe format, code layout, category tables, severity names, and kind bits written as golden files (`tests/golden/`), before the code that produces them; the probe builder and the source dispatch were prototyped on 1.81 and match them.
- [x] Every open decision in `PLAN.md` section 17 answered: OD-1 by James, the rest accepted as recommended (D-002 to D-004, D-018).
- [x] report-err's cross-crate requests decided: X-1 (D-008), X-7 (D-009), X-8 (D-010), X-9 (D-011) all accepted; X-12 stability (D-019).
- [x] Simplicity review (standard 2.10): the Tier 1 example is one block plus two calls; verbs called by path, metadata through one prelude import (D-013).
- [x] One new defence idea recorded (`PLAN.md` 10.2: error text never echoes rejected input, D-017).
- [x] James approves `docs/API.md` and `docs/GENERATED-CODE.md` (2026-10-29, D-023).

## v0.3.0 - Core: thiserror parity (DONE, 2026-10-29)
API: DEF-01 to DEF-12, DEF-27, INF-01 (trait with defaults), INF-07, SEC-01 to SEC-03, ROOT-02, ROOT-03.
Exit: page-db's test suite passes on a pilot branch with byte-identical messages; construction and `Display` benchmark identical to thiserror.
- [x] `define_errors!` fast and general paths (D-024); every 0.3 compile error of `PLAN.md` 8.3 with a `trybuild` case, 23 cases in `tests/ui`, CI job pinned to 1.99 (D-030).
- [x] Conformance suite against thiserror (`tests/conformance.rs`): byte-identical `Display` and `source()` chains; `no_prelude` and naming tests (E-5, E-6).
- [x] Edge cases E-1 to E-32 that need no 0.4 metadata, and E-96 to E-100 (E-100 as two compile-fail cases: no `Deref`, no `PartialEq`). E-27 (`#[cfg]` on variants) is 0.5 with DEF-24, as the API grades it.
- [x] 500 mixed variants at the default `recursion_limit` (`tests/big_enum.rs`); zero allocations for construction, `Display`, `source()`, `ErrorInfo`, `From`, and `Secret` (`tests/alloc_free.rs`).
- [x] Pilot migration of page-db in a scratch copy: all 65 tests and doctests pass, clippy and rustdoc clean, messages unchanged (D-031).
- [x] Benchmark: `Display` and construction identical to thiserror and to hand-written code within noise (D-032).

## v0.4.0 - Extended: codes and metadata (DONE, 2026-11-02)
API: DEF-13 to DEF-23, DEF-25, CODE-01 to CODE-09, SEV-01 to SEV-04, CAT-01 to CAT-07, KND-01 to KND-05, INF-01 (all methods) to INF-06, PRB-01 to PRB-03.
Exit: the `PLAN.md` 7.4.4 example compiles and every assertion in `tests/define_meta.rs` passes; five-digit codes display as `SVC-00001`.
- [x] Code packing and parsing; fuzz targets `code_parse`, `code_from_u64`, `severity_parse`, `category_parse`, `probe_decode`, each run 60 seconds with no finding (D-042).
- [x] Compile-time checks (7.13) with UI tests, each mistake reported once (D-035); the duplicate-span technique verified on stable and 1.81.
- [x] Category tables, severity names, kind bits, code packing, and probe strings locked against the golden files (`tests/golden.rs`).
- [x] Edge cases E-33 to E-64, E-87 to E-89 (`tests/define_meta.rs`, `tests/edge_codes.rs`, unit tests, UI cases).
- [x] Exit: the 7.4.4 example compiles and every assertion in `tests/define_meta.rs` passes; `SVC-00001` displays with five digits, also through the probe (D-033).

## v0.5.0 - Feature complete: facade and record (DONE, 2026-11-02)
API: FAC-01 to FAC-18, FAC-20, FAC-21, REC-01 to REC-07, TST-01, TST-02, DEF-24.
Exit: every P0, P1, and P2 item exists; a prototype L7 reporter (in a test) receives every verb with correct locations.
- [x] Reporter slot with loom models and Miri; control word; verbs; once-per-site flags and table; reentrancy and panic isolation (loom CI job added).
- [x] `ErrorRecord` with limits and the bounded writer; fuzz target `record_from_chain`.
- [x] `#[cfg]` on variants and fields (DEF-24, D-045); the probe carries the public message (D-044).
- [x] `docs/FACADE.md`, `docs/MIGRATION.md`, `docs/CODES.md`, `examples/`.
- [x] Edge cases E-65 to E-86, E-90 to E-95 (`tests/facade*.rs`, `tests/record*.rs`, unit tests; E-86 by `examples/no_std` on `thumbv6m`).
- [x] Exit: `tests/facade.rs`'s recording reporter receives every verb with correct locations.

## v0.6.0 - Optimisation (DONE, 2026-11-03)
Exit: `docs/PERFORMANCE.md` published with dates, hardware, and method.
- [x] Benchmarks of `PLAN.md` 11.2 against thiserror, `log`, and error-forge; build-time comparison script.
- [x] Assembly inspection of the empty facade path (one load and a branch).
- [x] Every target in 11.1 met or a reviewed reason recorded (D-060).

## v0.7.0 - Hardening (DONE, 2026-11-04)
Exit: no open fuzz finding; every threat has a passing attack test.
- [x] Every fuzz target 24 hours; attack tests T1 to T17; Miri over the suite; loom models complete; 8-hour soak.
- [x] `docs/SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/PLATFORM-NOTES.md`.

## v0.8.0 - Alpha: first migrations (DONE, 2026-11-05)
Exit: each migrated crate's CI is green on its own repository against the published 0.8.0.
- [x] Migrate page-db and an internal consumer's two crates; migrate a downstream compiler (MSRV 1.80 to 1.81). Draft PRs on each repository; each owner merges (D-074).
- [x] Remove the unused `thiserror` dependency from cli-forge: already gone upstream (D-071).
- [x] Feedback from each migration recorded; fixes land here (D-067 to D-073).

## v0.9.0 - Beta and release candidates
Exit: API unchanged across the last release candidate; L2 and L3 owners sign off on the contract; James's review below done.
- [x] `0.9.0` released, the first beta (2026-11-08, D-083): the security re-run's finding (D-081), the plain enum in one pass (D-082), the requirement map (D-078 to D-080).
- [x] `0.9.1` released (2026-11-08): `Code` `Display` about 10% faster and the control-character scan four times faster (D-084, D-085); the D-060 run-time misses looked at again, with what stays and why in D-084.
- [x] `0.9.2` released (2026-11-08): enums read 32 variants per macro step, with variant attributes in any order and unnamed tuple fields, so 500 variants of those forms compile at the default `recursion_limit` (D-087); a 1,000-variant enum with metadata expands in 6 s instead of 28.
- [x] `0.9.3` released (2026-11-09): the duplicate-code check sorts the numbers instead of comparing every pair (D-088), so a 1,000-variant enum with codes builds in 21.9 s of CPU instead of 24.9; the 1.0 stability draft, `docs/STABILITY-1.0.md`.
- [x] `0.10.0` released (2026-11-12), the fixes from an independent review, a breaking release with a migration note: outside text in std's string errors can no longer pass for a probe or reach `ErrorRecord.public` (D-091); a second copy of the crate in one build is a resolve error (D-092); the kinds mask is read whole (D-093); `deprecated(item)` warns once per item (D-094); `catalog::Catalog` indexes catalogs (D-095); the review's three notes (D-096). report-err, noml-rust, and mod-cli move to 0.10 together.
- [x] `0.10.1` released (2026-11-25), the first polish-pass release: the quiet-machine performance run (D-101), the slot's unsafe sites cut from five to three (D-099), the exit-code question from report-err answered (D-100), the security and edge-case re-runs recorded.
- [x] Migrate noml-rust (done on 0.10, merged). config-lib stays on thiserror through 1.x and migrates in its own 2.0 (D-102); mod-cli is being replaced and is not migrated (D-098).
- [ ] `0.12.0` (2026-12-30): `CodeInfo::has_own_public` for show-err (D-110); `{field:p}` as thiserror, with every format flag tested beside thiserror (D-111); the derive-err pairing marker (D-112).
- [x] `0.11.0` released (2026-12-30), error packs (D-104, D-107): `pack::ErrorPack`, `KindSlot`, `merge`, `Merged` with `shared_kinds` and the two fingerprints, `PackError`; the one-error-system guide and the contention bench; `Namespace::code` removed.
- [ ] L2 (`derive-err`) builds against `docs/GENERATED-CODE.md` and passes the shared conformance suite; L3 reads codes through the probe.
  - derive-err 0.1.0 is built: thiserror conformance and an equivalence suite against `define_errors!` (every `ErrorInfo` answer, the probe, the constants, `CATALOG`) pass. Its two findings for this crate (D-109), for `0.12.0`:
  - [x] `{field:p}` in a plain message prints the field's address, because the message's rebinding hands `&T` to `write!`; thiserror and derive-err print the field's own pointer. Fix in `__private`: the shown value delegates every formatting trait, `Pointer` included, to `T`.
  - [x] Nothing stops a build from pairing derive-err with a define-err minor line it does not support; the user then sees errors inside generated code. Add a version marker to `__private` that derive-err's output names, so a mismatch is one plain error.
- [ ] **James's pre-1.0 review**, before the API is frozen; anything he adds goes into this roadmap before 1.0.
- [ ] **Pre-1.0 polish pass**, in `0.9.x` and before any 1.0 release candidate (James's standing rule: go back and fix any issues and tune performance before getting close to release):
  - revisit every accepted gap, deferred item, known issue, and missed target recorded in `PLAN.md` section 20 and in this roadmap, and fix it or record why it stays;
  - a fresh performance tuning pass against `PLAN.md` 11.1, with new measurements in `docs/PERFORMANCE.md`, on a quiet machine: the 0.6 numbers were taken at a load average of 47;
  - the misses reviewed in D-060, the incremental rebuild and the 500-variant enum first: cut the per-variant work for a type with metadata as D-059 did for a plain one;
  - re-run the security review (threats T1 to T18, attack tests, fuzz) and the edge-case review (E-1 to E-100 plus every case added since).
  Nothing accepted earlier in the series becomes final silently: whatever is still open goes into the 1.0 readiness note for James.
  Done in 0.10.1: the quiet-machine pass (D-101); the D-060 misses re-measured, two of them now met; the per-variant rework closed with its reason (D-101); the security re-run (every threat T1 to T18 names a test that exists; the 24-hour fuzz of the two targets 0.10 changed, and the 8-hour soak with the mask changing, both clean); the edge-case re-run (every one of E-1 to E-100 has a test); every accepted gap in section 20 looked at again, with what stays in `dev/READINESS-1.0.md`.
- [ ] Release candidates `0.9.x` until no API change is needed for two weeks of use.
- [x] `docs/STABILITY-1.0.md` drafted with the requirement-to-test map (`tests/TRACEABILITY.md`) (2026-11-08, D-086): what 1.x keeps and how each promise is checked, the MSRV rule, what is not covered, and an empty audit record; the support window waits on James (J-4).
  - [x] `tests/TRACEABILITY.md`: every FR and NFR mapped to named tests; the gaps it found are fixed (FR-6 from a second crate, D-079; NFR-1, NFR-8, NFR-12, NFR-14 and the module boundary checked by `tools/invariants.py`, D-080; 22 compile-fail cases added and each mistake reported once, D-078) (2026-11-06).
  - [x] `dev/READINESS-1.0.md` started: James's decisions, the definition of done line by line, every open item.

## v1.0.0 - Stable
Exit: `PLAN.md` section 16 complete and James approves.
- [ ] Full audit (API, docs, tests, benchmarks, security) recorded in `docs/STABILITY-1.0.md`; API, code layout, probe format, mapping tables, and kind bits frozen until 2.0.
- [ ] Never published without James's explicit go.
