# README claims census

Every testable claim in `README.md`, mapped to the check that asserts it. The table below was built by one read-only reader
(a Sonnet subagent, 2026-12-27, at `b8e2e16`), which ran nothing: PINNED means it read an assertion that states the value, not
that the test was re-run for the row. I did not re-read the PINNED rows. I re-read the rows listed under "Since the census".
Abbreviations are defined in the table's first lines. Rustdoc sentences are in `docs/RUSTDOC-CLAIMS.md`.

## Since the census

`tests/readme_claims3.rs` (4 tests) now pins these rows. Each test was seen failing alone by name under one known-bad, then
restored; the tree was clean before and after.

| Row | Test | Known-bad that failed it |
|---|---|---|
| README:6 no dependencies; :9-10 `rankops` pinned `=0.5.1` dev-only; :325 MSRV 1.89; :322 version `0.2.` | `the_manifest_matches_the_readme_dependency_and_version_sentences` | `fnv = "1"` added under `[dependencies]` in `Cargo.toml` (failed at `readme_claims3.rs:65`) |
| README:46 an infinite score through `into_ranked` | `an_infinite_score_through_into_ranked_is_non_finite` | `src/input.rs`: `!score.is_finite()` changed to `score.is_nan()` (failed at line 39) |
| README:66 `veto`/`force` take a `Vec` | `veto_and_force_take_a_vec_as_well_as_an_array` | expected order flipped (failed at line 22; an assertion flip, not a code break) |
| README:94 a force id in no list leaves `conflicts` empty | `a_force_id_in_no_list_adds_nothing_and_reports_no_conflict` | expected conflict flipped (failed at line 31; an assertion flip) |

Still UNTESTED after this: README:12 (the old f32 API is gone: a statement about history, no test can read it). Still WEAK:
:25 (`fuse_options` example has no assertions), :45 (`into_ranked` takes the list by value), :94 (scores need not fall
steadily down `items`), :109 (a rank method given `Scored` lists), :116-117 ("never a panic": the proptest sweeps 3 of 9
score methods).

## Census table (verbatim from the reader, at `b8e2e16`)

TOTALS: 135 claims: PINNED 122, WEAK 8, UNTESTED 5
Control: `an_empty_list_among_others_changes_no_score` found at tests/edge_inputs.rs:232 (grep over tests/; body at 232-238 asserts with_empty == alone and items == [("a",4.0),("b",2.0)]).
Abbreviations: FT = src/fuse_tests.rs; RC = tests/readme_claims.rs; RC2 = tests/readme_claims2.rs; EI = tests/edge_inputs.rs; "block N" = README ```rust block starting at README line N (a doctest via src/lib.rs:22-24 include_str). Measured at worktree C:/Projects/sortant-wt-mut, HEAD b8e2e16 as read (working tree, not origin/main). I did not run anything; PINNED means I read the assertion, not that it passes.

README.md:5 | `sortant::fuse` holds `fuse(lists, &method, &Options)` | block 16, block 27; FT:26 rrf_exact_values | PINNED
README.md:6 | f64 arithmetic bit-identical across platforms | FT:335 rbc_golden_bit_patterns_at_ranks_0_1_100_1000, FT:353 golden_bit_patterns_for_rank_methods_rrf_and_isr, FT:368 golden_bit_patterns_for_score_methods (to_bits vs constants made outside Rust) | PINNED
README.md:6 | typed errors | FT:593, FT:602, FT:623, EI:140, EI:177 (assert_eq on FuseError values) | PINNED
README.md:6 | a total tie-break order | FT:762 ties_keep_first_appearance_order, FT:789 inconsistent_tie_break_does_not_panic_and_is_deterministic | PINNED
README.md:6 | no dependencies | Cargo.toml:13 `[dependencies]` is empty, but no test reads it. grep `Cargo\.toml\|rust-version\|\[dependencies\]\|CARGO_PKG` over src/ tests/ examples/ *.rs = 0 hits (control: the same call with `\.conflicts` added finds 4 hits) | UNTESTED
README.md:6 | no `unsafe` | Cargo.toml:21-22 `unsafe_code = "forbid"` (compiler lint on every build, not a test) | PINNED
README.md:7 | rank methods RRF, ISR, RBC, Borda, Condorcet, Copeland, median rank exist | FT:26,65,319,108,432,438,444 | PINNED
README.md:7 | score methods weighted, CombSUM, CombMNZ, CombMAX/MIN/MED/ANZ, DBSF, standardised exist | block 180 (7 methods asserted) + FT:131,182 | PINNED
README.md:8 | 16 two-list wrappers importable from `sortant::fuse` | RC2:11 every_wrapper_is_importable_and_callable_from_outside_the_crate (imports all 16, asserts items.len()==2) | PINNED
README.md:8 | `isr` k=1, `rbc` persistence 0.8, `standardized` clip -3..3 | FT:1066 parameter_wrappers_equal_fuse_with_their_documented_constants | PINNED
README.md:8 | `Isr { k }`, `Rbc { persistence }` are f64; `Standardized { clip_min, clip_max }` | FT:97 (f64::NAN k), FT:398 (f64::NAN persistence), FT:204 (clip fields) | PINNED
README.md:8 | wrappers take lists by reference and do not consume them | FT:1016 wrappers_equal_fuse (`rrf(&ra,&rb)` then `ra.clone()` reused; compile-pinned) | PINNED
README.md:8 | each takes two refs "in list order" | FT:1016, FT:1039, FT:1066 assert wrapper == fuse(&[a,b]); FT:1134 proptest | PINNED
README.md:8 | returns `Result<Fused<Id>, FuseError>` | FT:1180 wrappers_report_errors (matches Err(FuseError::DuplicateId/NonFiniteScore)) | PINNED
README.md:8 | `Ranked`/`Scored` implement Clone, Debug, PartialEq | RC:9 ranked_and_scored_compare_and_print (Debug, PartialEq); Clone via FT:1024 `ra.clone()` | PINNED
README.md:8 | `persistence` must lie strictly between 0 and 1 | FT:398 bad_rbc_persistence_is_invalid_config, tests/rustdoc_claims.rs:44 k_and_persistence_ranges_are_the_ones_the_readme_states (0.5 accepted) | PINNED
README.md:8 | `clip_min`,`clip_max` finite, `clip_min <= clip_max` | FT:204 bad_standardized_clip_is_invalid_config_not_a_panic, FT:223 standardized_equal_clip_bounds_are_allowed | PINNED
README.md:8 | ids any `Clone + Eq + Hash`, `&str` or `String`; owned `String` ids | block 126 (String ids), FT:146 (String ids), FT:884 output_does_not_depend_on_id_order_or_hash (custom Id) | PINNED
README.md:8 | `fused.items` returns ids as given | FT:884 (asserts [Id(9), Id(1)]) | PINNED
README.md:9 | every method tested against rankops 0.5.1 where correct | tests/differential.rs:90-211 (16 proptests rrf/isr/rbc/condorcet/copeland/median_rank/borda/dbsf/standardized/combmax/combmin/combmed/combanz/combsum/combmnz/weighted; agree() at :23 asserts) | PINNED
README.md:9-10 | rankops pinned `=0.5.1`, dev-dependency only | Cargo.toml:15-19 shows it; no test reads the manifest (same 0-hit grep as the no-dependencies row) | UNTESTED
README.md:12 | old f32 API is gone | grep `f32` in src/ = 1 hit in src/fuse.rs; no compile_fail or test asserts absence of an f32 API (grep `f32` in tests/ only hits differential.rs, the rankops side) | UNTESTED
README.md:14 | quick start: two ranked lists, three lines (`examples/fuse_two_lists.rs`) | block 16 (runs), tests/easyants_card.rs:41 the_lines_the_card_shows_are_the_pinned_text (pins example text lines 4-13) | PINNED
README.md:21 | `fused.items`: (id, score), best first | FT:26 rrf_exact_values | PINNED
README.md:24 | `rrf` is RRF with `k = 60` | FT:1016 wrappers_equal_fuse (rrf == fuse with RRF const `k: 60.0`) | PINNED
README.md:25 | `examples/fuse_options.rs`, run with `cargo run --example fuse_options` | file exists (examples/fuse_options.rs); compiled by cargo test, has no assertions and is not run | WEAK
README.md:35 | one weight per list in list order; a wrong count is an error | FT:623 weight_problems (LengthMismatch expected 2 got 1 and 3) | PINNED
README.md:35 | a vetoed id is dropped from the output | FT:838 veto_removes_items, block 27 (no assertion) | PINNED
README.md:40-43 | `Weighted`, `CombSum`, `CombMnz` min-max each list | FT:526 combsum_exact_values_and_input_order_ties, FT:533 combmnz_exact_values, FT:539 weighted_exact_values | PINNED
README.md:42 | `Dbsf` uses mean and standard deviation | FT:131 dbsf_exact_values | PINNED
README.md:42 | `Standardized` uses clamped z-scores | FT:182 standardized_exact_values, FT:194 standardized_clips_to_the_given_range | PINNED
README.md:42-43 | `CombMax/Min/Med/Anz` combine raw scores | FT:260 combmax_and_combmin_use_raw_scores, FT:277 combmed_odd_count_ties_and_even_midpoint, FT:312 combanz_averages_only_non_zero_scores | PINNED
README.md:45 | `into_ranked()` takes the list by value | FT:900 calls it on a temporary; nothing uses the list afterwards and there is no compile_fail for use-after-move | WEAK
README.md:45 | `into_ranked` returns `Result<Ranked<Id>, FuseError>` | FT:900 scored_into_ranked_sorts_by_score_then_input_order (unwrap, unwrap_err compared to FuseError) | PINNED
README.md:46 | NaN score is `NonFiniteScore`, list index 0 | FT:908-910 (NaN -> NonFiniteScore{list:0,index:0}) | PINNED
README.md:46 | infinite score is `NonFiniteScore` (via `into_ranked`) | infinities only asserted through `fuse` (FT:593 non_finite_score_names_list_and_index, EI:177); `into_ranked` is asserted with NaN only | WEAK
README.md:46-47 | repeated id is `DuplicateId`, list index 0 | FT:911-914 (DuplicateId{list:0,index:1}) | PINNED
README.md:47 | orders ids by score highest first, equal scores in input order | block 49 assert_eq ["b","d","a","c"], FT:904 | PINNED
README.md:66 | `top_k(3)` takes a `usize` | EI:225 top_k(usize::MAX), FT:737 top_k_zero_one_and_beyond | PINNED
README.md:66 | `veto` and `force` take any iterator of ids (an array, a `Vec`) | array form: FT:839, EI:242 (grep `veto\(\[\|force\(\[` in tests/ = 1 file hit). Vec form: grep `veto\(vec\|force\(vec\|veto\(Vec\|force\(Vec\|veto\(\w+\)\|force\(\w+\)` over all *.rs = 0 hits | WEAK
README.md:66 | `weights` takes a `Vec<f64>` | FT:41 rrf_weighted_exact_values and every weights test | PINNED
README.md:66 | weight 0.0 on a list valid; adds nothing; id only in it appears with score 0 | FT:570 zero_weight_contributes_nothing (asserts ("x", 0.0)), block 71 | PINNED
README.md:66 | only all weights zero is an error | FT:623 (`w(vec![0.0,0.0])` == ZeroSum), FT:570 | PINNED
README.md:66 | `FuseError` imported as `sortant::error::FuseError`, not from `sortant::fuse` | src/error.rs:41 compile_fail doctest `use sortant::fuse::FuseError;` (CLAIMS row 10); positive import in block 126 | PINNED
README.md:66 | `FuseError` is `#[non_exhaustive]`, match needs wildcard | src/error.rs:47 compile_fail doctest (CLAIMS row 11) | PINNED
README.md:66 | `FuseError` implements Debug and Display | Debug: EI:83 `{err:?}`; Display: src/error.rs:139 display_names_every_variant_with_its_data | PINNED
README.md:66-67 | variants LengthMismatch, NonFiniteScore, DuplicateId, InvalidWeights, InvalidConfig, RangeOverflow | all constructed/matched in FT:593-680, EI:140-215 | PINNED
README.md:67 | wrong-length `weights` is `LengthMismatch { expected, got }` | FT:623 weight_problems | PINNED
README.md:67 | shown as `expected length 2, got 1` | src/error.rs:168-174 asserts template "expected length 2, got 3" (README's 2/1 not asserted literally; same format string) | PINNED
README.md:67 | non-finite score shown `score 1 of list 0 is NaN or infinite` | RC2:86-87 error_display_texts_and_fused_traits_match_the_readme | PINNED
README.md:67 | repeated id shown `item 1 of list 0 repeats an id already in that list` | RC2:88-92 | PINNED
README.md:67 | all-zero weights shown `all weights are zero` | RC2:93-99 | PINNED
README.md:67 | `InvalidConfig` value prints as an f64 (`1.5` as `1.5`, `1.0` as `1`) | RC2:100-107 (1.5), RC:36-39 (1.0 -> "1") | PINNED
README.md:67 | `Fused` implements Clone, Debug, PartialEq | RC2:108-111 (clone eq, Debug contains "items") | PINNED
README.md:67 | `InvalidConfig { parameter: &'static str, value: f64 }`, shown ``configuration `persistence` = 1 is out of range`` | RC2:34 error_field_types_are_usize_and_static_str_and_f64, RC:20 invalid_config_carries_the_refused_value_and_prints_it (CLAIMS rows 13, 27, 28) | PINNED
README.md:67 | `k` of `Rrf`, `Isr` finite and > 0, `parameter` is `"k"` | FT:97, FT:579 (value bits asserted), tests/rustdoc_claims.rs:44, EI:78 | PINNED
README.md:67-69 | min-max maps lowest score to 0, highest to 1 (lowest adds 0) | src/norm.rs:122 exact_values, FT:526 (z = 0) | PINNED
README.md:69 | list with all scores equal normalises to 0.5 | FT:559 constant_scored_list_contributes_one_half, src/norm.rs:130 | PINNED
README.md:71-89 | vetoed id only dropped, other scores unchanged (DBSF); zero weight adds nothing | block 71 asserts (lines 82, 87, 88) | PINNED
README.md:91 | result is `Fused { items, conflicts }`, both public fields | FT:28-36, FT:878 (field reads) | PINNED
README.md:91-92 | forced ids before all others, ordered among themselves by score | FT:845 force_goes_first_ordered_by_the_usual_order (ids ["x","z","y"]) | PINNED
README.md:92 | veto applies after every score is computed; vetoed id counts in normalisation; remaining scores equal the unvetoed run | block 71 line 82 (`vetoed.items == without_a`, DBSF) | PINNED
README.md:92-93 | `top_k` cuts after force, so forced ids use up slots | FT:853 forced_items_consume_top_k | PINNED
README.md:93 | `top_k(0)` is `Ok` with no `items` | EI:219 top_k_zero_and_huge, FT:737 | PINNED
README.md:93 | `conflicts` = ids in both veto and force that appear in a list; id in no list never reported; whatever `top_k` | EI:241 conflicts_ignore_top_k_and_need_the_id_in_a_list, FT:872 (unseen not reported) | PINNED
README.md:93 | conflicting ids are vetoed, not in `items` | block 99 line 106, FT:877 | PINNED
README.md:93-94 | forced id keeps its own fused score | FT:849 (`out.items[0].1 == 1.0/61.0`) | PINNED
README.md:94 | scores need not fall steadily down `items` | FT:845 data shows it (forced z 1/62 above y 1/61+1/62) but no assertion states a non-monotone order | WEAK
README.md:94 | summing methods: id missing from a list contributes 0 | FT:26 (z), FT:65, FT:108, FT:319, FT:131 (x), FT:182 (x), FT:526, FT:539 | PINNED
README.md:94 | CombMAX/MIN/MED/ANZ look only at lists containing the id; CombMIN never 0 for a missing list | block 180 lines 195-198 (`a` = 20.0 under CombMin although absent from list B), FT:260 | PINNED
README.md:94 | empty list valid, changes no score | EI:232 an_empty_list_among_others_changes_no_score | PINNED
README.md:94 | no lists, or only empty ones, gives empty `items` | EI:17 no_lists_and_empty_lists_give_an_empty_result, FT:689 | PINNED
README.md:94 | `force` id in none of the lists adds nothing to `items`, not an error | FT:865 force_of_unknown_id_adds_nothing | PINNED
README.md:94 | ... and `conflicts` stays empty for it | FT:865 asserts `ids(&out)` only; the only `.conflicts` assertions are FT:36, FT:878, EI:245, block 99 (grep `\.conflicts`) | WEAK
README.md:94-95 | unit variants (`RankMethod::Borda`, `ScoreMethod::Dbsf`); `Rrf { k }` carries fields | FT:108, FT:131, FT:26 (compile-pinned) | PINNED
README.md:97-107 | veto+force: id vetoed and reported in `conflicts` | block 99 asserts conflicts == ["b"] and b absent | PINNED
README.md:109 | rank methods take `Ranked`, score methods take `Scored` | right pairings compile everywhere; no compile_fail for a rank method with `Scored` lists (src/fuse.rs:799 is a mixed-kind slice only) | WEAK
README.md:110 | `Options` setters weights, veto, force, top_k, tie_break_ranker, tie_break_by | FT:41, 839, 846, 737, 768, 782 | PINNED
README.md:110-111 | equal fused scores keep first-appearance order without a tie-break | FT:762, block 261 line 272 | PINNED
README.md:111 | `tie_break_by` takes `Fn(&Id,&Id)->Ordering + 'static` | FT:782 tie_break_comparator, src/fuse.rs:685 compile_fail (borrowing closure) with `move` control at :695 | PINNED
README.md:111 | `Less` puts the first argument first | block 261 lines 275-277 (`x.cmp(y)` gives ["a","b","c"]), FT:784 (`y.cmp(x)` gives c,b,a) | PINNED
README.md:111 | with `&str` ids annotate the closure parameters | block 296 compile_fail, control block 261 (CLAIMS row 19) | PINNED
README.md:112 | `tie_break_ranker(&ranked)` orders tied items by position, absent ids last | FT:768 tie_break_ranker_orders_ties_and_absent_last, block 261 line 283 | PINNED
README.md:112 | only one tie-break active, last setter replaces | block 261 lines 286-291 | PINNED
README.md:113 | `NonFiniteScore { list, index }` NaN or infinite | FT:593 (NaN, +inf, -inf), EI:177 | PINNED
README.md:113 | `DuplicateId` `index` is the second occurrence | FT:602 (["b","c","b"] -> index 2), EI:211 | PINNED
README.md:114 | `InvalidWeights(WeightProblem::{Negative,NotFinite,ZeroSum})` for negative, non-finite, all-zero | FT:623, EI:139 bad_weights_are_typed_errors | PINNED
README.md:114-115 | `LengthMismatch` for wrong count | FT:623, FT:713 | PINNED
README.md:115-116 | `InvalidConfig` for method parameter out of range | FT:579, FT:398, FT:204 | PINNED
README.md:116 | `RangeOverflow { list }` for 1e308/-1e308 under CombSUM | EI:198-205 (methods[..3] = CombSum, Dbsf, Standardized), FT:669 | PINNED
README.md:116 | `list`,`index` usize from 0; `parameter` &'static str; `value` f64 | RC2:34, EI:193 | PINNED
README.md:116 | `Standardized` clip_min > clip_max is `InvalidConfig{parameter:"clip_min", value:<clip_min given>}` | RC:41-57 (value 2.0), FT:204 | PINNED
README.md:116 | non-finite clip is `InvalidConfig` with that clip's own name | FT:204 (NaN/-inf clip_min -> "clip_min"; NaN/inf clip_max -> "clip_max") | PINNED
README.md:116 | weights multiply scores before combining: min-max scores for most, raw for CombMAX/MIN/MED/ANZ | FT:552 combsum_uses_weights_as_given, FT:268 combmax_and_combmin_apply_list_weights, block 180 (weights [2.0,0.5] on all methods) | PINNED
README.md:116 | Weighted rescales weights to sum 1, others as given | FT:539 weighted_exact_values (3,1 -> .75,.25), FT:552 | PINNED
README.md:116 | `WeightProblem` at `sortant::error::WeightProblem`, `#[non_exhaustive]` | src/error.rs:10 compile_fail (CLAIMS row 33), block 306 import, EI:5 | PINNED
README.md:116 | `Fused<Id>` in `sortant::fuse` | block 126 import | PINNED
README.md:116 | `Options<Id>` generic over id type | block 126 `&Options<Id>` | PINNED
README.md:116 | cyclic rotation `[a,b,c]`,`[b,c,a]`,`[c,a,b]` gives exact RRF tie | RC2:55 cyclic_rotations_tie_exactly_in_the_readme_order (to_bits equal) | PINNED
README.md:116-117 | bad input is a typed `FuseError`, never a panic | FT:990 proptest sweeps only Weighted/CombSum/CombMnz (3 of 9 score methods) with arbitrary f64; EI covers fixed cases; no sweep over the other methods or all error kinds | WEAK
README.md:119 | signature `fuse(lists:&[L], method:&M, options:&Options<Id>) -> Result<Fused<Id>, FuseError>` | block 126 (generic helper with that signature compiles and runs) | PINNED
README.md:119 | `Fused<Id>` has `items: Vec<(Id,f64)>`, `conflicts: Vec<Id>` | FT:28-36, FT:878 | PINNED
README.md:119 | one call takes one kind of list | src/fuse.rs:799 compile_fail + control :807 (CLAIMS row 39) | PINNED
README.md:121 | `sortant::fuse` exports fuse, wrappers, Ranked, Scored, Options, RankMethod, ScoreMethod, Fused, Source | RC2:5-8 (wrappers), block 126 (Fused, Source), all others in every test | PINNED
README.md:122 | `sortant::error` exports FuseError, WeightProblem | RC:5, EI:5 | PINNED
README.md:122 | `sortant::norm`, `order`, `sort`, `input` hold helpers | RC:76 helper_modules_are_reachable_from_outside_the_crate | PINNED
README.md:124 | helper bound `L: Source<Id, Method = M>`, `Source` in `sortant::fuse` | block 126 | PINNED
README.md:145 | every contribution multiplied by the list's weight | FT:40, FT:78, FT:119, FT:319, RC:94 (DBSF) | PINNED
README.md:146 | RRF adds `1/(k+rank)` | FT:26, FT:54, block 241 line 247 | PINNED
README.md:146 | ISR adds `1/sqrt(k+pos)` | FT:65 isr_exact_values | PINNED
README.md:146 | RBC adds `(1-p)*p^pos` | FT:319 rbc_exact_values, FT:335 | PINNED
README.md:146 | Borda adds `n - pos` | FT:108, block 254 line 255 | PINNED
README.md:147-148 | DBSF z with population std, clamp [-3,3], `z/6+0.5` | block 217 line 224 (exact values), FT:131, FT:145 dbsf_clamps_outliers_to_three_sigma | PINNED
README.md:148 | list with `std <= 1e-9` gives 0.5 | RC:117 std_threshold_is_one_part_in_a_billion | PINNED
README.md:148-149 | CombMED median over containing lists; two values their mean | FT:277, FT:291, block 180 line 197 | PINNED
README.md:149 | CombANZ mean of non-zero scores over containing lists; all zero gives 0 | FT:312 (z = 0.0), block 228 line 238 | PINNED
README.md:150 | Standardised: clamped z, no `z/6+0.5`, absent id adds 0 | FT:182 standardized_exact_values, FT:194 | PINNED
README.md:150 | Standardised list with `std <= 1e-9` gives 0 for every id | RC:125-135, EI:61 one-item lists | PINNED
README.md:151 | pairwise preference: better position; present beats absent; neither id -> no preference | src/pairwise.rs:143 the_better_position_wins_and_present_beats_absent, :133 | PINNED
README.md:151 | id beats another when preferring lists carry more than half the total weight | RC:146 a_list_holding_neither_id_still_counts_toward_the_total_weight, FT:466 pairwise_methods_honour_weights | PINNED
README.md:151 | Condorcet score = number of other ids beaten | block 153 line 162, FT:432 | PINNED
README.md:151 | Copeland wins minus losses; equal weight counts for neither | block 153 line 164, FT:466 | PINNED
README.md:151 | MedianRank `1/(1+median)` of 0-based positions | FT:444 median_rank_exact_values, block 153 line 173 | PINNED
README.md:151 | absent id counts as position longest-list-length + 1 | RC:161 median_rank_penalty_comes_from_the_longest_input_list, FT:444 | PINNED
README.md:151 | weighted median: cumulative half rule, midpoint when exactly half, equal positions add weights | block 153 line 173, RC2:69 equal_positions_from_different_lists_add_their_weights, FT:451 | PINNED
README.md:176-178 | CombMNZ = weighted min-max sum times number of lists containing id; no weights means weight 1 | block 180 line 200 (b = 2.3333333333333330), FT:533 | PINNED
README.md:195-210 | exact CombMax/Min/Med/Anz/Mnz/Sum/Weighted values | block 180 asserts at lines 195-210 | PINNED
README.md:212-225 | DBSF exact values | block 180 lines 221-225 | PINNED
README.md:227-238 | CombANZ skips zero scores (0.3 not 0.15) | block 180 line 238 (`anz.last() == Some(&("z", 0.3))`) | PINNED
README.md:240-255 | RRF and Borda exact values | block 180 lines 245-255 | PINNED
README.md:258-292 | tie-break behaviour block | block 261 asserts at 272, 277, 283, 288, 291 | PINNED
README.md:294-302 | unannotated closure does not compile | block 296 compile_fail; control block 261 | PINNED
README.md:304-317 | match on `FuseError`/`WeightProblem` with wildcard; negative weight -> `Negative { index: 0 }` | block 306 assert_eq index 0 | PINNED
README.md:322 | `sortant = "0.2"` | Cargo.toml:3 version = "0.2.20"; no test reads the manifest (0-hit grep above) | UNTESTED
README.md:325 | minimum Rust version 1.89 | Cargo.toml:5 rust-version = "1.89"; no test reads it, no MSRV check in tests/ (0-hit grep above) | UNTESTED

CLAIMS-TESTS.md named-test existence check (grep `fn <name>` in tests/ and src/): ranked_and_scored_compare_and_print RC:9 yes; invalid_config_carries_the_refused_value_and_prints_it RC:20 yes; error_field_types_are_usize_and_static_str_and_f64 RC2:34 yes; cyclic_rotations_tie_exactly_in_the_readme_order RC2:55 yes; every_wrapper_is_importable_and_callable_from_outside_the_crate RC2:11 yes; helper_modules_are_reachable_from_outside_the_crate RC:76 yes; dbsf_multiplies_each_contribution_by_the_list_weight RC:94 yes; std_threshold_is_one_part_in_a_billion RC:117 yes; a_list_holding_neither_id_still_counts_toward_the_total_weight RC:146 yes; equal_positions_from_different_lists_add_their_weights RC2:69 yes; error_display_texts_and_fused_traits_match_the_readme RC2:84 yes; median_rank_penalty_comes_from_the_longest_input_list RC:161 yes. compile_fail doctests: src/error.rs:41 (FuseError path), :47 (non_exhaustive), :10 (WeightProblem), src/fuse.rs:685 (tie_break_by 'static), :799 (one kind of list), README block 296 -- all present. Not verified here: the "Seen red" column of CLAIMS-TESTS.md (no mutation run).
