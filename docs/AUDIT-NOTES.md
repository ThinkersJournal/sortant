# Analyser dispositions

Findings from the advisory `portfolio` job (coderipper sweep, `--profile portfolio`), with what was done. Read from the job
log of the #16 run (2026-12-17), not from the summary.

| Rule | Finding | Disposition |
|---|---|---|
| SUP-016 (Medium/High) | `tools/epo-ops-claims.py` carried no SPDX-License-Identifier | **Fixed:** header added (same line as the Rust sources). |
| MOD-011 (Info/Medium) x8 | "documented library API with zero callers in this crate": `into_ranked`, `tie_break_ranker`, `tie_break_by`, `borda`, `weighted`, `combsum`, `combmnz` (`src/fuse.rs`) and `sort_scored` (`src/order.rs`) | **No action: public library API.** This crate is a library; these are entry points for callers outside it, and the rule does not count tests or doctests as callers. The first seven are exercised by `src/fuse_tests.rs` (checked by grep, 2026-12-17) and rustdoc. `sort_scored` is different: only its own unit tests in `src/order.rs` call it (the fuse path sorts another way), so it is a public helper nothing in the crate uses. Narrowing it to `pub(crate)` would be an API change and a version decision for the PM; left as is. |

Re-read this table against the next `portfolio` log; a new Medium or higher finding gets a row here.

## `sort_scored` options (draft for the PM; 2026-12-20)

`sort_scored` (`src/order.rs`) is `pub`, and only its own unit tests call it; the fuse path sorts another way. Options:

1. **Keep it `pub` (no change).** No version cost. It stays a documented helper, and the crate keeps a public item nothing
   in it uses.
2. **Narrow to `pub(crate)`.** An API change: any outside caller breaks, so it needs a version bump chosen by the PM
   (0.x minor at least). The module is already internal if `order` is not re-exported; check `src/lib.rs` before choosing.
3. **Delete it and its unit tests.** Same version cost as option 2, and removes the unused code. The sort is then covered
   only through `fuse`.

Recommendation: option 1 until a real caller or complaint appears; revisit when the next breaking change is allocated.
