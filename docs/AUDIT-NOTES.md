# Analyser dispositions

Findings from the advisory `portfolio` job (coderipper sweep, `--profile portfolio`), with what was done. Read from the job
log of the #16 run (2026-12-17), not from the summary.

| Rule | Finding | Disposition |
|---|---|---|
| SUP-016 (Medium/High) | `tools/epo-ops-claims.py` carried no SPDX-License-Identifier | **Fixed:** header added (same line as the Rust sources). |
| MOD-011 (Info/Medium) x8 | "documented library API with zero callers in this crate": `into_ranked`, `tie_break_ranker`, `tie_break_by`, `borda`, `weighted`, `combsum`, `combmnz` (`src/fuse.rs`) and `sort_scored` (`src/order.rs`) | **No action: public library API.** This crate is a library; these are entry points for callers outside it, and the rule does not count tests or doctests as callers. The first seven are exercised by `src/fuse_tests.rs` (checked by grep, 2026-12-17) and rustdoc. `sort_scored` is different: only its own unit tests in `src/order.rs` call it (the fuse path sorts another way), so it is a public helper nothing in the crate uses. Narrowing it to `pub(crate)` would be an API change and a version decision for the PM; left as is. |

Re-read this table against the next `portfolio` log; a new Medium or higher finding gets a row here.

## `sort_scored`: kept `pub` (2026-12-20)

`sort_scored` (`src/order.rs`) is `pub`, and only its own unit tests call it; the fuse path sorts another way. Ruling
(pm-ants, design): kept `pub`; narrowing considered, not done. Narrowing to `pub(crate)` or deleting it would be a breaking
change needing a PM-allocated version, and keeping it costs nothing. Revisit at the next breaking change.
