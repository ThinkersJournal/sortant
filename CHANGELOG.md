# Changelog

## 0.2.21 - 2026-12-28 (allocated by pm-assist; docs, tests and an easyants card only, not breaking)

- README and rustdoc claims listed and pinned by tests; easyants-card.toml added. No API change.

## 0.2.20 - 2026-12-27 (allocated by pm-assist; docs and tests only, not breaking)

- README claims pinned by tests; README clarifications; no API change.

## 0.2.19 - 2026-12-26 (allocated by pm-assist; docs and tests only, not breaking)

- README claims tested; one source change in fuse.rs; trial record. No API change.

## 0.2.18 - 2026-12-25 (allocated by pm-assist; docs and tests only, not breaking)

- Tests for README claims, compile-fail error doctests, lockfile update.

## 0.2.17 - 2026-12-24 (allocated by pm-assist; docs and tests only, not breaking)

- README definitions and worked values, edge-input tests, one proptest, trial rows 15-30.

## 0.2.16 - 2026-12-23 (allocated by pm-assist; docs only, not breaking)

- Docs: rank-fusion wrappers (isr, rbc, standardized), proptest over all 16 wrappers, README additions and the force-veto example.

## 0.2.15 - 2026-12-21 (allocated by pm-assist; docs only, not breaking)

- Docs: fresh-eyes trials 9 and 10; the fuse.rs mutation re-run after the wrappers.

## 0.2.14 - 2026-12-20 (allocated by pm-assist; additive, not breaking)

- Added: two-list wrappers `condorcet`, `copeland`, `median_rank`, `dbsf`, `combmax`, `combmin`, `combmed` and `combanz` in `fuse` (additive). Tests: golden bit-exact checks for RRF, ISR, CombSum, Weighted, DBSF and Standardized fusion (values from a Python reference). README and docs updated.

## 0.2.13 - 2026-12-19 (allocated by pm-assist; docs only, not breaking)

- Docs only: README states how `force` and `top_k` interact; ROADMAP, the fresh-eyes record (trial 8) and MUTATION.md updated. No code change.

## 0.2.12 - 2026-12-18 (allocated by pm-assist; docs only, not breaking)

- Docs only: MUTATION.md records a one-job re-run of all four files. No code change.

## 0.2.11 - 2026-12-17 (allocated by pm-assist; README only, not breaking)

- README only: published status and the crates.io dependency line. No code change.

## 0.2.10 - 2026-12-17 (allocated by pm-assist; release enablement, not breaking)

- Cargo.toml: removes `publish = false` so the crate can be published (first release approved, board 687 A, per docs/FIRST-RELEASE.md). No code change.

## 0.2.9 - 2026-12-17 (allocated by pm-assist; docs only; not breaking)

- Docs: `docs/AUDIT-NOTES.md` (portfolio dispositions), FIRST-RELEASE re-read (items 5/7/10) and first-release approval note; README argument types, `conflicts` example (doctest) and plain dependency text; `tools/epo-ops-claims.py` SPDX header.

## 0.2.8 - 2026-12-17 (allocated by pm-assist; docs, CI and lock only; not breaking)

- README: score-list example (a doctest), result shape (`items`, `conflicts`), missing-id rule, unit variants.
- CI: the `portfolio` job and the `deny` action pin coderipper 0.52.7 (`28e8dec`; no `v0.52.7` tag exists).
- Cargo.lock refresh (serde 1.0.230; serde_json is not in the lock).
- `docs/WRAPPERS-DESIGN.md`: design note for the remaining method wrappers (ROADMAP row 5), no wrappers added.

## 0.2.7 - 2026-12-17 (allocated by pm-assist; CI only; not breaking)

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## 0.2.6 - 2026-12-15 (allocated by pm-assist; tooling docstring; no `src` change)

- tools/epo-ops-claims.py: the docstring example uses a made-up number format.

## 0.2.5 - 2026-12-15 (allocated by pm-assist; repository hygiene; no `src` change)

- HANDOFF.md is no longer tracked (it is lane state, now in .gitignore).

## 0.2.4 - 2026-12-15 (allocated by pm-assist; docs only; no `src` change)

- Docs: ROADMAP rows 5 and 6 and the FIRST-RELEASE row updated; the patent record is kept outside this repository.

## 0.2.3 - 2026-11-27 (allocated by pm-assist; first-release readiness; docs, CI and metadata only; no `src` behaviour change)

- README: inline `fuse` example, method and option names, dependency line; the README's code blocks are now doctests.
- Cargo.toml: real description, keywords, categories. CI: `msrv` (1.89, library and tests) and `examples run` jobs.
- MSRV raised 1.88 -> 1.89 (one MSRV for library and tests; the oracle dev-dependency rankops 0.3.0 needs 1.89).
- `docs/FIRST-RELEASE.md`: readiness checklist and fresh-eyes trial.

## 0.2.2 - 2026-11-27 (allocated by pm-assist; docs only: rustdoc examples on `fuse`, its wrappers and the 11 Stage 2 methods in `src/fuse.rs`; no behaviour change)

- Rustdoc examples added in `src/fuse.rs` (198 lines, doctests only); the lane reports 100+20 tests and 19 doctests green.

## 0.2.1 - 2026-11-27 (allocated by pm-assist; docs, example and tool only)

- Patent sweep slice 1 (all single-source), README and `examples/fuse_options.rs`, EPO/USPTO second-source tool `tools/epo-ops-claims.py`, ROADMAP and HANDOFF. No `src` change; not breaking.

## 0.2.0 - 2026-11-26 (old f32 API removed; **Breaking**; allocated by pm-assist)

- Removed the carried-over rankops f32 API at the crate root (`rrf`, `isr`, `combsum`, `FusionMethod`, the `*_multi` and
  `*_with_config` functions, configs, `explain`, `validate` and `prelude`), its derived test files (`src/tests.rs`,
  `src/proptests.rs`) and `src/validate.rs`, `src/fusion_order.rs`. Everything is reachable through `sortant::fuse`.
  Dropped without a replacement (contract section 6): `explain` (`rrf_explain` etc.), `analyze_consensus`,
  `attribute_top_k`, the output validators and Sigmoid normalisation; they return only on request.
- The `dbsf` regression is now `fuse_tests::dbsf_ranks_documents_in_both_lists_first`. The differential tests still compare
  every method with rankops 0.3.0 (a dev-dependency only).

## 0.1.0 (Stage 2 methods; **Breaking** for 0.0.6 callers: `ScoreMethod` lost `Eq`, sealed `Source::finish` changed; pre-1.0 second number; allocated by pm-assist 2026-11-22 per pm-ants)

- Wrappers and Stage 2 fusion methods: ISR, DBSF, Standardized, CombMAX/MIN/MED/ANZ, RBC, Condorcet, Copeland, MedianRank. Decisions to confirm (ISR formula, MedianRank penalty) are in the PR body.

## 0.0.6 (Stage 1: `fuse`; additive; allocated by pm-assist 2026-11-21)

- New `sortant::fuse` module, the single entry point (contract D1): `fuse(lists, &method, &Options) -> Result<Fused, FuseError>`.
  `Ranked<I>` lists take `RankMethod::{Rrf { k }, Borda}`, `Scored<I>` lists take `ScoreMethod::{Weighted, CombSum, CombMnz}`
  (D4), all f64, validated (D9, D10, D11, D13, D16), ordered by the one total order (D5) with `top_k`, tie-break ranker or
  comparator, `veto`/`force` and a typed conflict report (D7). The old f32 functions at the crate root are unchanged and
  will be removed as their stages land.
- Tests: exact values per method, every error, golden and generated properties, differential tests against rankops 0.3.0
  (`tests/differential.rs`, dev-dependency `rankops =0.3.0`) with each difference named; mutation check in `docs/MUTATION.md`.

## 0.0.5 (canonical Apache-2.0 text, step 4 shared pieces; additive; allocated by pm-assist 2026-11-20)

- `LICENSE-APACHE`: replaced with the canonical Apache-2.0 text (the old copy altered sections 6 and 9); PM finding via pm-ants.
- Step 4 shared pieces (not yet public API surface for any method): `error`, `sort`, `order`, `input`, `norm`; `docs/MUTATION.md`.

## 0.0.4 (strip, ROADMAP row 3; additive; allocated by pm-assist 2026-11-19)

- Strip: carry over the fusion core of rankops 0.3.0 (`src/lib.rs`, `fusion_order`, `validate`, `proptests`, 76 unit
  tests in `src/tests.rs`, the `dbsf` regression in `tests/dbsf_order.rs`), renamed, with provenance headers and
  `forbid(unsafe_code)`. Behaviour is rankops' until each method is ported (step 4). Derived-file table filled in.

## 0.0.3

- Add `docs/CONTRACT.md`, the step-2 contract note (options, recommendations, a decision record for every method), with the PM's amendments A1-A4.
- `PROVENANCE.md`: record that the crates.io checksum was checked, and stop naming a private path.

## 0.0.2

- Add the provenance record: `NOTICE`, `PROVENANCE.md` (origin pins, verification, derived-file table) and the
  upstream MIT licence text in `licenses/`. No code copied yet.

## 0.0.1

- Add `ROADMAP.md` and record the project charter essentials in `HANDOFF.md`. No code yet; the crate is still a
  placeholder (`publish = false`).
