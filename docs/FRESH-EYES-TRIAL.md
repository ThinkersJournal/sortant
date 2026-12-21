# Fresh-eyes README trials

Method: a fresh agent (Sonnet) is given only the README, writes down what it expects the program to print, builds a
small project from the README alone, runs it, and reports any wrong, stale or missing statement. A trial counts only if
a build actually ran. Builds go through the build slot, so the slot wait is recorded.

| # | README at | Dependency | Result | Slot wait |
|---|---|---|---|---|
| 1 | before the score example | path | compiled and ran first try | 4220 s |
| 3 | main `6e93579` | path | pass | 195 s |
| 4 | `54bfc05d` | path | pass; found the README wrong about `force` ordering and `top_k` (fixed in `383cab87`) | 2481 s |
| 5 | main `da1c0f5` | path | pass; the written expectations (items e, a, b; conflicts c) matched | 1781 s |
| 6 | crates.io 0.2.10 (old README text) | `sortant = "0.2.10"` | pass; built first try, 4.9 s build | 6098 s |
| 7 | `6138855` (merged as 0.2.11) | path | pass; all four expectations matched, no wrong or stale statement | 3667 s |
| 8 | `2aa7e8a` (0.2.12 plus the `force` sentence) | path | pass; compiled and ran first try, build 3.38 s; all five written expectations matched, including `force` of an unknown id (`Ok`, items unchanged, `conflicts` empty) | 7621 s |
| 9 | `5c8d0d0` (0.2.14 content: eight new wrappers, `force` clause) | path | pass; compiled and ran first try with no edits; every prediction matched, including `dbsf(&a, &b)` guessed from the README; no wrong or stale statement | 2912 s |
| 10 | crates.io 0.2.14 (published README) | `sortant = "0.2"` from the registry; cargo printed "Downloaded sortant v0.2.14" | pass; compiled and ran first try, build 5.77 s; six of six expectations matched. The wrapper it tried was `combsum`, which is not one of the eight added in 0.2.14, so the new wrappers were exercised from the registry by no trial (trial 9 covered `dbsf` by path) | 4948 s |
| 12 | `a3d4c8d` (rankops 0.5.1 text, `isr`/`rbc`/`standardized` wrappers) | path | pass; compiled and ran first try with no edits; the three wrapper signatures guessed from the README were right; outputs matched the stated constants (`isr` k=1, `rbc` p=0.8, `standardized` clip +-3); no wrong or stale statement | 1976 s |
| 13 | `3efd6ff` (README with `Isr`/`Rbc` field names and the by-reference sentence) | path | pass; compiled and ran first try, 0 compile errors; the two gaps from trial 12 no longer cost a guess; wrappers left the input lists usable | 1145 s |
| 14 | `dc0c920` (README with the id-type, clip and persistence sentences) | path | pass; compiled and ran first try, 0 compile errors; `String` ids, `Standardized` with veto and `top_k(2)`, `persistence: 1.0` giving `Err(InvalidConfig)` (not a panic), and `force` of an id in no list all matched the README; no misleading sentence | 4667 s |
| 15 | `7cd200e` (adds the `InvalidConfig` field names) | path | **fail on first try**: two failed builds, third run ok. `use sortant::fuse::FuseError` is E0603 (private there); the README never gave the path `sortant::error::FuseError` or said `FuseError` is `#[non_exhaustive]`. `InvalidConfig { parameter, value }` and `LengthMismatch { expected, got }` matched. Fixed in the README on `lane/readme2`; trial 16 re-checks | about 4260 s over 3 runs |
| 16 | `2817663` (README with the `FuseError` path and `non_exhaustive`) | path | pass; compiled and ran first try, 0 compile errors, imports exactly as the README gives them (`sortant::error::FuseError`); `InvalidConfig` and `LengthMismatch` fields, and `force` of an id in no list, all matched; nothing guessed except that `rbc` sits next to `rrf` in `sortant::fuse` | 2700 s |
| 17 | `8b09101` (tie-break and error-handling task) | path | pass; compiled and ran first try, 0 compile errors, tie-break changed the order as intended, four `FuseError` variants triggered. Guessed because the README did not say: the `tie_break_by` closure signature, what `tie_break_ranker` is, which inputs raise `InvalidWeights`/`DuplicateId`/`NonFiniteScore`, how to cause `RangeOverflow`. Those sentences were added to the README after this trial and have no trial of their own yet | 1312 s |
| 18 | `bf29d4d` (tie-break and every error variant) | path | **fail on first try**: third run ok (slots 1113, 882, 467 s). E0282 on the README's own `tie_break_by(|x, y| x.cmp(y))` with `&str` ids (needs annotated parameters: my sentence was wrong); lifetime error because the README does not say `Options<Id>` is generic. Guesses: the `WeightProblem` variants, that `list`/`index` are 0-based, an input that makes an exact tie, an input that overflows min-max. All six errors triggered. Fixed in the README; trial 19 re-checks | 2462 s |
| 19 | `75960dd` (annotated `tie_break_by`, `WeightProblem`, `Options<Id>` helper task) | path | **fail on first try**: one compile error, E0603, `WeightProblem` is private in `sortant::fuse` (it is `sortant::error::WeightProblem`; the README did not say). All six error kinds then triggered with the stated inputs. Guesses: `WeightProblem` path and `non_exhaustive`, the `Fused<Id>` path. The `tie_break_by` demo did not visibly change the order because the first-appearance order was already alphabetical (my task wording, not the README). Fixed in the README; trial 20 re-checks | 575 s over 2 runs |
| 20 | `b14fc8a` (exact tie with ids c,a,b, tie-break, six error kinds, `Options<&str>` helper) | path | pass; compiled and ran first try, 0 errors; tie-break changed the order visibly; all six kinds triggered. Remaining guesses (prose, none wrong): the `fuse` signature and return type, the `Fused.items` type, that one helper cannot cover both list kinds. Signature line added to the README; the README code blocks (tie-break, error handling, `compile_fail`) now run as doctests (`cargo test --doc`: 36 passed, 1 compile-fail passed) | 360 s |
| 21 | `6a5af44` (three `String` scored lists, `CombMnz`, veto and force, a generic helper over both list kinds) | path | **fail on first try**: one compile error, E0308 in the generic helper, because the README named `Source<Id>` but not the bound `L: Source<Id, Method = M>`; the path of `Source` (`sortant::fuse`) was a guess. Everything else (String ids, veto/force/conflicts, `InvalidWeights` variants, `LengthMismatch`) came from README text. Fixed with a helper example in the README (a doctest) and `Source` in the import paths; trial 22 re-checks | 1834 s over 2 builds |
| 22 | `cf932f2` (`u32` ids, `CombMax` with weights, `top_k`/veto/force, generic helper, four error kinds) | path | pass; compiled and ran first try, 0 errors; no guess about any path, bound or signature. Small guesses: the field types of the error variants, whether `weights` act on `CombMax`. Both sentences are in the README now; trial 23 re-checks | 10 s |
| 23 | `9cde165` (predict `CombMin` and `Weighted` scores with weights from README text; error field types) | path | compiled and ran first try, 0 errors; **one prediction wrong**: the README said "an id missing from a list contributes 0", and the reader applied that inside `CombMin` (predicted 0), but `CombMin`/`CombMax`/`CombMed`/`CombAnz` use only the lists that contain the id (actual 20.0 and 0.25 for the ids in one list). `Weighted` predicted right. Guess: which parameter name `InvalidConfig` reports for `clip_min > clip_max`. Both fixed in the README (it was a wrong sentence, not a gap); trial 24 re-checks | 35 s |

(Trial 2 was a run where the build never started because of the slot queue; it is not counted.)

## Open points the trials raised

- `force` of an id in no list: ignored (now in the README). Trial 8 suggests one more clause: it is `Ok`, not an error, and `conflicts` stays empty.
- `top_k` smaller than the number of forced ids: not described in the README.
- The `Display` text of `FuseError` is not shown.
- Whether `veto`/`force` ids may be `&str` or must be `String` is not stated.

- Trial 9 ran after the 0.2.14 merge, not before it: the README change shipped first and was checked second.
- Trial 13's three points (id type, `Standardized` clip, `Rbc` persistence range) are in the README and trial 14 passed on them. Trial 14's one remaining point, the `InvalidConfig` field names, is now in the README; the one sentence that added it has had no trial of its own yet.

Any README change that touches these is followed by a new trial, recorded here.
