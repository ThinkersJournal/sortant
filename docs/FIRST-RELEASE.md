# First-release readiness checklist (a check, not a publish)

Asked by pm-ants for the PM, 2026-11-28 (sortant-first-release-readiness). **Nothing is published; `publish = false` stays until
the PM lifts it.** Measured on branch `first-release-readiness` from `origin/main` a0b4b91 (0.2.2), rustc/cargo 1.100.0,
Windows 11, 2026-11-28. PASS / GAP (needs a decision) / FIXED (on this branch, not on `main` until it merges).

| # | Item | Verdict | Evidence |
|---|---|---|---|
| 1 | README hello-world compiled in CI | FIXED | `lib.rs` includes the README as a doctest, so its two code blocks run in `cargo test` (21 doctests, was 19); new CI job `examples run` runs both examples |
| 2 | Fresh-eyes trial (EXPECTATIONS 6.24) | DONE | below |
| 3 | MSRV stated and tested | FIXED (ruled) | One MSRV for library and tests, **1.89** (PM ruling via pm-ants 2026-11-28). Measured before the change: the library alone builds on 1.88 and fails on 1.87 (`let` chains, E0658), but the dev-dependency `rankops 0.3.0` (and `innr`) need 1.89. `rust-version = 1.89`; CI job `msrv (1.89)` runs `cargo test --locked` on exactly 1.89 (also run by hand: 100 + 20 + 21 doctests pass on 1.89) |
| 4 | Licence files and NOTICE | PASS | `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `licenses/rankops-LICENSE-MIT` all in `cargo package --list`; `license = "MIT OR Apache-2.0"`. Provenance rows in `PROVENANCE.md` (earlier work) |
| 5 | Crate metadata | FIXED | `description` was "Planned… no API yet" (stale); now describes the crate. Added `keywords` (rank-fusion, rrf, search, ranking, retrieval) and `categories` (algorithms, science). `readme`, `repository`, `license`, `edition` present. Not set: `homepage`, `documentation` (docs.rs default) |
| 6 | No path or git dependencies | PASS | `[dependencies]` empty; dev-deps `proptest 1.9`, `rankops =0.3.0`, both crates.io; `deny.toml` denies unknown registries and git |
| 7 | Latest version of each dependency | PASS (ruled) | `proptest`: lock has 1.12.0 = latest (`cargo search`). `rankops`: pinned `=0.3.0`, **latest is 0.5.1**. **It is an oracle dev-dependency, not a real dependency** (used only by `tests/differential.rs`; `[dependencies]` is empty). Per the PM ruling relayed by pm-ants 2026-11-28, it stays pinned, with a comment in `Cargo.toml` and the reason in the README |
| 8 | Packaging | PASS | `cargo package --locked` (with `publish` flipped locally, not committed) packaged 34 files, 63.5 KiB compressed, and verified the build. It also ships `HANDOFF.md`, `ROADMAP.md`, `tools/`, `.github/` (no `exclude` set; a call) |
| 9 | cargo-deny | PASS | `cargo deny check`: advisories, bans, licences, sources ok (one warning: unused `Zlib` allowance) |
| 10 | Yank policy | FIXED (proposal) | none existed. Proposed: yank a version only for a build failure, a soundness bug, or a wrong result (a result the contract in `docs/CONTRACT.md` forbids); never for style, MSRV or docs; every yank gets a CHANGELOG line and a fixed release. Needs PM approval |
| 11 | Version | PASS (ruled) | `0.2.2` as on `main` is fine for the first release (PM ruling via pm-ants 2026-11-28). The MSRV raise is in the CHANGELOG "Unreleased" entry; the PM allocates the final number |
| 12 | Patent sweep | GAP (not this task) | Records kept outside this repository: every verdict single source; three documents want a second reader. Whether it gates publish is the PM's call |

## Fresh-eyes trial (item 2)

A Sonnet sub-agent (`model: sonnet`) was given only the README and told not to read the repo (one allowance: a path
dependency line, since the crate is unpublished). **Hello-world: ran first try**, printing
`[("doc2", 0.0325…), ("doc1", 0.0322…), ("doc4", 0.0161…), ("doc3", 0.0158…)]`. **The multi-list program was not achievable
from the README alone** (it needed `cargo doc`). Stuck points, all fixed in this PR's README:

- the "more than two lists" line named no method type (the agent guessed `Method::Rrf`; it is `RankMethod::Rrf { k: 60.0 }`)
  and no builder names (`weights`, `veto`...) — now an inline compiled example plus the list of `Options` setters;
- `rrf`'s constant was unstated (now: `k = 60`); `Scored`/`ScoreMethod` were unnamed (now named and explained);
- weights' shape and veto semantics were unstated (now a comment in the example);
- no dependency line for an unpublished crate (now a git dependency line and the MSRV).

Limits: one trial, one agent, a path dependency instead of crates.io; the second program was checked against the
README's new text only by the doctest, not by a second fresh reader.

## Re-read at 0.2.8 (2026-12-17, `origin/main` 6e93579)

Rows 5, 7 and 10 re-read against `main`; nothing was published or changed in `Cargo.toml`.

- **5 Crate metadata: PASS.** `description`, `license`, `repository`, `readme`, `keywords`, `categories`, `edition`,
  `rust-version` set. `homepage` and `documentation` stay unset on purpose: docs.rs is the default documentation URL and
  the repository is the homepage; set them only if the PM wants them different. `[dependencies]` is empty, so no
  `[package.metadata.docs.rs]` is needed (no features).
- **7 Dependencies: PASS.** `proptest` lock 1.12.0 = crates.io latest at the 2026-12-17 audit. `rankops =0.3.0` is the
  deliberate oracle pin (latest 0.5.1), stated in the README (opening paragraph) and in a `Cargo.toml` comment. `serde`
  is only transitive (lock 1.0.230 since #16); `serde_json` is not in the lock.

**Item 10, yank policy: draft, board 693 (CireSnave did not accept it in his board 687 answer); not a rule in force. Yanks are CireSnave's decision; no lane yanks, and nothing is yanked without the PM's word.** I propose a written rule that a published version is yanked only for a build failure, a soundness bug, or a wrong result under `docs/CONTRACT.md`, and never for style, MSRV or docs, with every yank recorded in the CHANGELOG and followed by a fixed release. The options are: (a) that rule; (b) yank only for soundness and build failures, leaving wrong results to a fixed release (fewer yanks, but users on a wrong result are not warned by cargo); (c) no policy, deciding case by case (nothing to write, but each case costs a PM decision and surprises users). The rule in (a) costs one paragraph and a CHANGELOG line per yank; (b) costs the same and warns less; (c) costs nothing now and most later. I recommend (a), because this crate's contract is bit-identical, deterministic output, so a wrong result is the defect users most need to be warned about. Nothing in the first release waits on it: the crate stays `publish = false`, and the policy only needs to exist before a version is published.

- **Is it meant to publish?** Yes (lane answer to pm-ants, 2026-12-17); `publish = false` stays until the PM and
  CireSnave decide the name and the `0.0.0` placeholder.

## First release approved (2026-12-17)

CireSnave answered board 687 A (PM relay): sortant gets its first release. Remaining steps, in order: this PR; a last fresh-eyes trial against the final README (required before the first non-placeholder release; done on the PR head, result in the PR); [READY] to pm-assist with the full SHA; the PM publishes in the daily batch, tags it, and turns `publish = false` off in the same change (the lane does not flip it). The `0.0.0` placeholder already holds the name; the first real version is the repository's own number, stamped by the gate. MSRV 1.89 read in three places on 2026-12-17: `Cargo.toml` `rust-version`, CI job `msrv (1.89)` (toolchain 1.89), README. Item 10 (yank policy) stays a draft under board 693 and waits on CireSnave, not on this release's PR.
