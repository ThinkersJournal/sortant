# Wrappers for the remaining methods: design note (ROADMAP row 5)

Status: **done for the parameter-free methods** (2026-12-20): `condorcet`, `copeland`, `median_rank`, `dbsf`, `combmax`, `combmin`, `combmed`, `combanz`. `isr`, `rbc` and `standardized` are not wrapped: each needs a constant (`k`, persistence, clip bounds) that would be an API decision, so callers use `fuse` with an explicit parameter.

**Today.** `fuse(&lists, &method, &options)` covers every method (D1). Logic-free wrappers exist only for two-list
`rrf`, `borda`, `weighted`, `combsum`, `combmnz` (`src/fuse.rs`).

**Proposal, if asked.** One more wrapper per remaining method (`isr`, `dbsf`, `standardized`, `combmax/min/med/anz`,
`rbc`, `condorcet`, `copeland`, `median_rank`), each two lists and `Options::new()`, body one `fuse` call.

**Price.** About 10 small functions plus a rustdoc example each (doctests, so CI-checked); additive, so a minor bump by the
PM's rule; `src/fuse.rs` changes, so `cargo mutants --file src/fuse.rs` must be re-run (docs/MUTATION.md). Two-list-only
wrappers invite a rewrite when a caller has three lists, and `fuse` already takes any number; the README leads with it.

**Recommendation.** Do not add them speculatively. Add the specific wrapper a named consumer asks for, with its doctest
and a mutation re-run in the same PR.
