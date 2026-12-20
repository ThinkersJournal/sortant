# Wrappers for the remaining methods: design note (ROADMAP row 5)

Status: **done for the parameter-free methods** (2026-12-20): `condorcet`, `copeland`, `median_rank`, `dbsf`, `combmax`, `combmin`, `combmed`, `combanz`. `isr`, `rbc` and `standardized` are not wrapped: each needs a constant (`k`, persistence, clip bounds) that would be an API decision, so callers use `fuse` with an explicit parameter.

**Today.** `fuse(&lists, &method, &options)` covers every method (D1). Logic-free wrappers exist only for two-list
`rrf`, `borda`, `weighted`, `combsum`, `combmnz` (`src/fuse.rs`).

**Proposal, if asked.** One more wrapper per remaining method (`isr`, `dbsf`, `standardized`, `combmax/min/med/anz`,
`rbc`, `condorcet`, `copeland`, `median_rank`), each two lists and `Options::new()`, body one `fuse` call.

**Price.** About 10 small functions plus a rustdoc example each (doctests, so CI-checked); additive, so a minor bump by the
PM's rule; `src/fuse.rs` changes, so `cargo mutants --file src/fuse.rs` must be re-run (docs/MUTATION.md). Two-list-only
wrappers invite a rewrite when a caller has three lists, and `fuse` already takes any number; the README leads with it.

**Recommendation (revised 2026-12-20).** Demand orders the work, it does not decide whether to do it: a wrapper that is
logic-free, additive and cheap to test is added without waiting for a named consumer, with its doctest, an equality
test and a `fuse.rs` mutation re-run. What stays a decision is anything that fixes a constant (see the proposal below).

## `isr`, `rbc`, `standardized` (2026-12-20; ruled ADD by pm-ants, with provenance)

These three take a parameter, so a wrapper has to fix a constant. Question for the PM: add them, or keep them on `fuse`?

| Wrapper | Constant | Why this value | Cost of being wrong |
|---|---|---|---|
| `isr(a, b)` | `k = 1.0` | the value the `Isr` doctest and the golden test use | `k` is a smoothing choice; a caller who wants another uses `fuse` |
| `rbc(a, b)` | persistence `0.8` | the value of the RBC golden bit test (`rbc_golden_bit_patterns_at_ranks_0_1_100_1000`) | same |
| `standardized(a, b)` | clip `[-3, 3]` | the bounds the `Standardized` doctest and the `Dbsf` clamp use | same |

Provenance of each wrapper: `isr` and `standardized` use the formulas of rankops 0.3.0 (our fork base, MIT OR Apache-2.0,
see `PROVENANCE.md`); `rbc` uses the rank-biased centroids weight `(1 - p) * p^pos` (the RBC literature; the paper was
not re-read for this change). Every constant (`k = 1.0`, `p = 0.8`, clip `-3`/`3`) is **our choice**, for the reason in
the table, not a value taken from a paper or from rankops. Each constant is part of the output contract: changing it after
publication is a breaking change (the second number).

Recommendation (accepted): add them, each with the constant in its first doc line and a pointer to `fuse` for another value. Once
a version ships, changing a constant is a breaking change (output changes), so the choice is permanent for the 0.2
line; that is the whole risk. The constants are lane choices taken from our own tests, not from a source that names them
as defaults; the PM may prefer other numbers. The branch `lane/wrap3` has the code and a test
(`parameter_wrappers_equal_fuse_with_their_documented_constants`) so the decision is only merge or discard. Adding them
means a fresh-eyes README trial (README line 8 would list them) and a `fuse.rs` mutation re-run.
