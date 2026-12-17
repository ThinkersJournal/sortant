# Analyser dispositions

Findings from the advisory `portfolio` job (coderipper sweep, `--profile portfolio`), with what was done. Read from the job
log of the #16 run (2026-12-17), not from the summary.

| Rule | Finding | Disposition |
|---|---|---|
| SUP-016 (Medium/High) | `tools/epo-ops-claims.py` carried no SPDX-License-Identifier | **Fixed:** header added (same line as the Rust sources). |
| MOD-011 (Info/Medium) x8 | "documented library API with zero callers in this crate": `into_ranked`, `tie_break_ranker`, `tie_break_by`, `borda`, `weighted`, `combsum`, `combmnz` (`src/fuse.rs`) and `sort_scored` (`src/order.rs`) | **No action: public library API.** This crate is a library; these are entry points for callers outside it. Each has rustdoc and is exercised by doctests or `tests/`, which the rule does not count as callers. Removing them would remove the API. |

Re-read this table against the next `portfolio` log; a new Medium or higher finding gets a row here.
