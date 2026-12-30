# define-err - 1.0 readiness

> Where the crate stands against the definition of done (`PLAN.md` section 16), and everything accepted, deferred, or missed in the 0.x series that is still open. Kept current through 0.x; nothing listed here becomes final silently. Last updated 2026-12-30, at 0.11.0, with error packs implemented (D-107) and `derive-err` next. Technical decisions before 1.0 no longer wait for James; his review is the gate for 1.0 itself (J-2 as the final look, J-3, J-4).

## What is left before 1.0

In order. Each step is small and ends in a commit, a release, or a decision.

| # | Step | Who | State |
|---|---|---|---|
| L-1 | Move the migration branch of noml-rust (PR 40) to 0.10: it pinned `"0.9"`, and report-err 0.9.0 depends on `^0.10`, so a build with both would hold two facades that Cargo cannot refuse (0.9 does not set `links`). mod-cli is left out: it is being replaced, and its migration PR is closed. | this crate's owner | done: noml-rust is on 0.10 and merged (noml-lang/noml-rust#40) |
| L-2 | Re-run the 24-hour fuzz of the targets whose code changed in 0.10: `probe_decode` (the `Display` check, the retired public text) and `record_from_chain` (bidirectional controls). | this crate's owner | done 2026-11-19: 24 hours each at `nice 15`, no crash, leak, or timeout; `probe_decode` 26.1 billion runs, `record_from_chain` 6.1 billion; the other five targets are unchanged since D-066 |
| L-3 | Re-run the 8-hour soak of every verb from 64 threads: the kinds mask changed in 0.10 (D-093). loom models the new mask; the soak checks it at scale. | this crate's owner | done 2026-11-18: 8 hours, 22,449 rounds of 100,000 calls on each of 64 threads with the mask changing throughout, exact counts, highest live memory 20,795 bytes; the ten-million run took 128 s |
| L-4 | The performance pass on a quiet machine (ROADMAP 0.9 polish): every figure since 0.6 was taken at a load average of 47 to 130. | this crate's owner | done 2026-11-25 at a load average of 2 to 4 (D-101): two targets missed under load are met, `benches/baseline.txt` is regenerated, and the build-time figures are new |
| L-5 | L2 (`derive-err`, the attribute front end) builds against `docs/GENERATED-CODE.md` and passes the shared conformance suite. | the L2 owner | open: `derive-err` is next, built against the 0.11 API; anything it shows to be wrong is fixed here before 1.0. `__private` changed in 0.10 (`ProbeBuf::new`) and is in `GENERATED-CODE.md` |
| L-6 | L3 reads codes through the probe on the 0.10 line: report-err 0.9.0 depends on `^0.10`. | the L3 owner | done for the dependency; its migration away from `Identity::public` is report-err's |
| L-7 | Two weeks of use with no API change. The last change was 0.10.0 on 2026-11-12, so the earliest date is 2026-11-26. | elapsed time | done 2026-11-29: no API change since 0.10.0 on 2026-11-12; 0.10.1 changed none |
| L-8 | The design of the 1.0 facade sharing (D-092): which version holds the statics, how later majors forward to it, and that only it keeps `links`. Written into `docs/STABILITY-1.0.md` before 1.0, because it binds 2.0. | this crate's owner | done: `docs/STABILITY-1.0.md`, "One facade across majors" (D-097) |
| L-9 | J-1 to J-4 below. | James | J-1 decided 2026-11-29 (D-102); J-2 to J-4 open |
| L-10 | The full audit recorded in `docs/STABILITY-1.0.md`, then the release routine for 1.0.0. | this crate's owner, after J-3 | open |

## Decisions for James

| # | Decision | Recommendation |
|---|---|---|
| J-1 | config-lib's path (`PLAN.md` 19.4): it is published at 1.1.0 with MSRV 1.75, and define-err needs 1.81, so moving it is an MSRV raise after 1.0. | Decided 2026-11-29, as recommended (D-102): (b), stay on thiserror in 1.x and migrate in config-lib 2.0, batched with its next planned breaking change. |
| J-2 | The final look at the API before it is frozen for 1.0. | Review `docs/API.md` and `docs/GENERATED-CODE.md` once `derive-err` builds against them. The simplicity audit (`PLAN.md` D-089) found the API passes. Since then 0.10 removed `Identity::public` and `has_public`, added `catalog::Catalog` and `would_deliver`, and set `links` (D-091 to D-096), and 0.11 added error packs and removed the duplicate `Namespace::code` (D-104, D-107); the packs' four open questions were decided as drafted, with shared kind names listed by the merge (D-107). |
| J-3 | The go for 1.0.0. | Only after L-1 to L-8 are done and every line below is done or carries a reason you accept. |
| J-4 | The support window in `docs/STABILITY-1.0.md`: how long 1.x gets fixes once 2.0 is out. It is a public commitment. | Security and soundness fixes for 1.x for 12 months after 2.0.0 is published, on the 1.x minimum Rust version. |

## Definition of done, line by line

| Line (`PLAN.md` 16) | State |
|---|---|
| 1. P0 to P2 items implemented, documented, tested | Done at 0.5; re-checked in the 0.9 audit. |
| 2. Every FR and NFR has a named test (`tests/TRACEABILITY.md`) | Done in 0.9: every requirement is mapped. NFR-2, NFR-4, and NFR-5 are checked by measurement and NFR-13 by review, not by CI. |
| 3. E-1 to E-100 pass | Done; the 0.9 edge-case review re-runs them and the cases added since. |
| 4. T1 to T18 attack tests, costs stated | Done at 0.7; they pass on every push. The 0.9 review of the run-time code changed since 0.7 (`short_file`, path display, the code checks) found D-081, fixed. The independent review of 0.9.3 found two medium and three low findings and three notes, all fixed in 0.10 (D-091 to D-096); T18 (two copies of the crate) is new. |
| 5. Fuzz, 24 hours per target, no open finding | Done at 0.7 (D-066). The one new run-time parser since, `short_file`, has a property test (`prop_short_file_is_a_suffix_and_keeps_relative_paths`) in place of a fuzz target. The two targets changed in 0.10 had their 24 hours again on 2026-11-19 with no finding (L-2). |
| 6. loom, Miri, 8-hour soak | loom and Miri pass on every push, the new mask models included (0.10). The soak passed again at 0.10 with the mask changing while it ran (L-3). |
| 7. Counting-allocator proofs | Done. |
| 8. `docs/PERFORMANCE.md`; build and facade 20% faster or a reviewed reason | Done in 0.10.1 on a quiet machine (D-101): the clean build is 66% faster than thiserror; every miss left has a reviewed reason, listed below. |
| 9. Zero runtime dependencies; deny and audit clean | Done; checked by CI on every push. |
| 10. `unsafe` only in `src/facade/slot.rs` | Done; three unsafe sites since 0.10.1 (D-099), checked by `tools/invariants.py` (D-080). |
| 11. CI green, every platform and mode | Done for every release so far. |
| 12. Documents complete, no banned words | Re-checked in the 0.9 audit. |
| 13. `derive-err` (L2) passes the shared conformance suite; L3 reads codes through the probe | L3 is on 0.10 (L-6); L2 is open (L-5). |
| 14. Migrated crates green on the release candidate | On 0.10.1 since 2026-11-29: page-db (merged with its 1.1.0 first; `cargo semver-checks` against 1.1.0 finds nothing to bump) and the internal consumer's two crates have green CI on every platform; noml-rust is merged (L-1). The downstream compiler's CI stops at its LLVM install step on every run since 2026-11-06, before any build; locally 838 of its 844 tests pass, and the six that fail link native programs, which this machine cannot. mod-cli is being replaced and is not migrated (D-098); config-lib stays on thiserror through 1.x and migrates in its 2.0 (J-1, D-102). The drafts stay unmerged until 1.0. |
| 15. Release routine for 1.0.0 | After J-3. |

## Open items from the 0.x series

| Item | Source | State |
|---|---|---|
| `Code` `Display` 24 ns against a 20 ns target | D-060, D-084, D-101 | Met: 14.3 ns on the quiet machine. The 24 ns was the load. |
| `warn()` after first delivery, 9.5 ns against 5 | D-060, D-084, D-101 | Met at the floor: 4.75 ns on the quiet machine (the criterion mean is 10.4 ns). `warn!` (0.27 ns) stays the fast form. |
| `report` filtered, 3.16 ns against 3 | D-060, D-084, D-101 | Kept, 5% over on the quiet machine: the cost is the panic guard around the error's own code (D-062); `report_with` is 0.49 ns. |
| `identify` generated, 19.9 ns against 10 with the 0.10 `Display` check; `report` to a no-op, 25.6 ns against 10 (quiet machine) | D-060, D-091, D-101 | Kept unless a faster validation keeps the same checks: a hostile probe is validated once. |
| `log::warn!` comparison at level `Off` | D-060 | Kept: both are one load and a branch; the 20% target cannot be met. |
| Incremental rebuild slower than thiserror on one crate | D-060, D-101 | Kept: 0.03 s slower on the quiet machine (0.107 s against 0.078 s). The per-variant rework for types with metadata is closed: it would change generated code just before the freeze for a gain nobody notices. |
| 500-variant rebuild +11% from path display | D-067, D-101 | Kept for thiserror parity. Re-measured: the whole 500-variant rebuild is 0.12 s slower than thiserror's (+64%). |
| Early severity read drops a malformed low-severity probe | D-063 | Kept: severity filtering is not a security boundary (`docs/SECURITY.md`). |
| Codes of a compiled-out type still count in its block's duplicate check | D-072 | Kept: errs towards a false duplicate, never a missed one. |
| A crate past 1.0 takes define-err as a public dependency | D-070, D-092 | Policy recorded; the semver trick is carried out at 1.0, so a 1.x and a 2.x share one facade. Until then `links` refuses a second copy from 0.10 on. |
| The `Display` check costs `identify` 16 ns (under load) | D-091 | Kept: the check is what refuses outside text shaped like a probe on Rust 1.81 to 1.89; it stays off the filtered `report` path. |
| A forged low severity in outside text can drop its own event | D-063, D-091 | Kept: severity filtering is not a security boundary, and the check would cost every filtered `report` 16 ns. The event claims nothing when it is delivered. |
| The downstream compiler's minimum Rust rises to 1.81; its existing lint findings | 19.4, D-076 | The owner's call, stated in the PR. |
| Source size: 6,243 lines of code at 0.11 (5,707 at 0.10, plus 536 for error packs), against a 5,000 target | NFR-14, D-080, D-087, D-088, D-091 to D-096, D-108 | Open: OD-6 reopened at 6,000 and kept as one crate (D-108); reopens at 7,000; reviewed in the 1.0 audit. |
| The verbs under contention, one thread up to every core, with a reporter installed (`benches/contention.rs`) | D-105 | Open: run once on Windows under load (`docs/PERFORMANCE.md`, "Contention"): flat to four threads, 1.6 to 2.2 times the one-thread cost at 32, alike for every verb. The reporting path takes no lock and writes nothing shared. The Linux run on the quiet machine, before 1.0, shows whether any verb rises alone. |
