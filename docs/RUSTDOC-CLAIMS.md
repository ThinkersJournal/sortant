# Rustdoc claims and the checks that pin them

Every testable behaviour sentence in the rustdoc of `src/` (README sentences are in `docs/CLAIMS-TESTS.md`), mapped to the
check that asserts it. The table was built by one read-only reader (a Sonnet subagent, 2026-12-27, at `d881a7e`), which ran
nothing: PINNED means it read an assertion that states the value, not that the test was re-run for the row, and I did not
re-read each PINNED row. I re-read the three UNTESTED rows below marked "now tested" and found them untested.

Rows found UNTESTED, and what became of them:

| Claim | Now |
|---|---|
| `tie_break_ranker`: a ranker that repeats an id counts its first position | `tests/rustdoc_claims.rs` `a_ranker_that_repeats_an_id_counts_its_first_position`; red by name when `or_insert` became `insert` |
| `tie_break_by`: a closure that panics propagates | `a_tie_break_closure_that_panics_propagates_through_fuse` (a non-panicking control beside it); seen red only by flipping the assertion, since no code change makes `fuse` swallow the panic |
| `Source` is sealed | doctest pair on `Source`: a compiling bound, and a `compile_fail` block that defines every required item; red when the `Sealed` supertrait was removed |
| `pairwise.rs:97` exact for exactly representable sums, other weights land either side of half | not tested; a row for later |
| `sort.rs:13` O(n log n) comparisons, O(n) extra space | not tested; complexity claims have no test |

The 12 WEAK rows are listed in the table with what each lacks. The census is a reading, so it can miss claims.


Control: `an_empty_list_among_others_changes_no_score` FOUND at tests/edge_inputs.rs:232 (asserts `with_empty == alone` and `[("a",4.0),("b",2.0)]`).

Legend: FT = src/fuse_tests.rs, EI = tests/edge_inputs.rs, RC = tests/readme_claims.rs, RC2 = tests/readme_claims2.rs, D = tests/differential.rs,
"doctest fuse.rs:N" = the ``` block that starts at that line of the item's own rustdoc. Every cited line is the `fn` line (or doctest fence) I read.
Not run: nothing was built or executed; PINNED means I read the assertion, not that it passes today.

Totals: 175 rows. PINNED 157, WEAK 12, UNTESTED 6.

## src/error.rs
| ref | claim | check | status |
|---|---|---|---|
| error.rs:23 | NotFinite: "The weight at `index` is NaN or infinite" | FT:623 weight_problems (NaN idx1, inf idx0); EI:140 | PINNED |
| error.rs:28 | Negative: "The weight at `index` is below zero" | FT:623 (-0.5 idx1); EI:140 | PINNED |
| error.rs:33 | ZeroSum: "All weights are zero" | FT:623 (`[0,0]`); EI:140 | PINNED |
| error.rs:8 | WeightProblem `#[non_exhaustive]`, match needs wildcard | doctest error.rs:10 (compile_fail) | PINNED |
| error.rs:37 | "Nothing in SortAnt answers bad input with an empty result" | each variant tested separately (FT:579-669); no sweep asserting no bad input gives Ok(empty) | WEAK |
| error.rs:39 | FuseError lives in `sortant::error`, not `sortant::fuse` | doctest error.rs:41 (compile_fail) | PINNED |
| error.rs:45 | FuseError `#[non_exhaustive]`, match needs wildcard | doctest error.rs:48 (compile_fail) | PINNED |
| error.rs:63 | NonFiniteScore: "`list` and `index` locate it" | FT:593 non_finite_score_names_list_and_index; input.rs:65 | PINNED |
| error.rs:70 | DuplicateId: "`index` is the position of the second occurrence" | FT:602; input.rs:73; input.rs:97 | PINNED |
| error.rs:79 | InvalidConfig: e.g. RRF `k` not finite and positive | FT:579 bad_rrf_k_is_invalid_config (also asserts value bits) | PINNED |
| error.rs:86 | LengthMismatch: expected = length required, got = length given | FT:623 (expected 2, got 1 / 3); FT:713 | PINNED |
| error.rs:93 | RangeOverflow: `max - min` overflows to infinity | FT:669; norm.rs:154 overflowing_range_is_a_typed_error | PINNED |
| error.rs:100 | Display text of every variant | error.rs:138 display_names_every_variant_with_its_data | PINNED |
| error.rs:132 | `impl std::error::Error` (no source) | error.rs:185 is_a_std_error | PINNED |

## src/input.rs
| ref | claim | check | status |
|---|---|---|---|
| input.rs:9 | check_scored returns list with every -0.0 rewritten +0.0 | input.rs:58 scored_rewrites_negative_zero_by_bit_pattern | PINNED |
| input.rs:11 | "`list` ... only labels errors" | input.rs:65 (list 3 appears in error) | PINNED |
| input.rs:12 | Fails with NonFiniteScore for first NaN or infinite score | input.rs:65 (NaN, +inf, -inf) | PINNED |
| input.rs:13 | Fails with DuplicateId for first id that repeats | input.rs:73 | PINNED |
| input.rs:13 | "Scores are checked before ids, item by item, ... first problem in list order" | input.rs:79 scored_reports_the_first_problem_in_list_order | PINNED |
| input.rs:14 | "An empty list is valid" (scored) | input.rs:51 (line 54 asserts Ok(vec![])) | PINNED |
| input.rs:33 | check_ranked: DuplicateId for first repeated id | input.rs:97 (list 5, index 2) | PINNED |
| input.rs:35 | check_ranked: `list` labels the error; empty list valid | input.rs:97; input.rs:90 | PINNED |

## src/norm.rs
| ref | claim | check | status |
|---|---|---|---|
| norm.rs:6 | min_max gives `(s - min) / (max - min)` in `[0, 1]` | norm.rs:122 exact_values; norm.rs:168 output_is_inside_unit_interval | PINNED |
| norm.rs:8 | constant list and one-item list: every score 0.5 | norm.rs:130 empty_single_and_constant_lists_are_neutral | PINNED |
| norm.rs:8 | constant means exact equality, never an epsilon | norm.rs:148 one_ulp_from_constant_is_not_constant | PINNED |
| norm.rs:10 | near-constant (even subnormal) range normalised normally | norm.rs:139 subnormal_range_gives_zero_and_one_without_nan | PINNED |
| norm.rs:11 | division never `s * (1/range)`; no 0*inf NaN | norm.rs:139 (`[0,5e-324]` -> `[0,1]`, asserts no NaN) | PINNED |
| norm.rs:13 | min_max empty list returns empty vector | norm.rs:130 (line 131) | PINNED |
| norm.rs:14 | `max - min` overflow -> RangeOverflow, `list` labels it | norm.rs:154 (list 4, list 0) | PINNED |
| norm.rs:17 | only `+ - /` and comparisons, bit-identical on every platform (D14) | FT:368 golden_bit_patterns_for_score_methods (Weighted/CombSum bits from Python); one host only | PINNED |
| norm.rs:41 | STD_EPSILON threshold: below it list counts as constant for dbsf | RC:117 std_threshold_is_one_part_in_a_billion brackets it (std 1e-10 flat, 2e-9 not); constant `STD_EPSILON` never referenced in a test, exact 1e-9 boundary never hit | WEAK |
| norm.rs:42 | "the same absolute threshold rankops uses" | D:146 dbsf_agrees (random lists vs rankops =0.5.1), not aimed at the threshold | WEAK |
| norm.rs:45 | dbsf: z with population std, clamp [-3,3], `z/6 + 0.5` | FT:131 dbsf_exact_values; FT:145 clamps_outliers; FT:368 golden dbsf | PINNED |
| norm.rs:49 | dbsf constant list (`std <= STD_EPSILON`, incl one item) -> 0.5 | FT:131 (9,9 list); EI:49 one_item_lists; RC:117 | PINNED |
| norm.rs:50 | dbsf empty list returns empty vector | EI:17 (dbsf over empty list, asserts items empty via fuse); never calls `norm::dbsf` directly, wrong-length vec would zip to empty | WEAK |
| norm.rs:51 | dbsf non-finite sum/mean/variance -> RangeOverflow | FT:154; FT:165 | PINNED |
| norm.rs:53 | sqrt + fixed order, bit-identical (D14) | FT:368 golden dbsf bits | PINNED |
| norm.rs:66 | standardize: z clamped to `[lo, hi]` | FT:182; FT:194 | PINNED |
| norm.rs:67 | caller validates `lo <= hi` and finite (clamp would panic) | FT:204 bad_standardized_clip_is_invalid_config_not_a_panic | PINNED |
| norm.rs:69 | standardize constant list (incl one item) -> 0.0 | FT:182 (z 0); EI:49 (a -> 0.0); RC:117 | PINNED |
| norm.rs:71 | standardize empty list returns empty vector | only via fuse: FT:1097 / FT:1134 proptests (empty lists possible, `is_ok` asserted); EI:34 loop omits Standardized; no direct call or emptiness assert | WEAK |
| norm.rs:72 | standardize non-finite sum/mean/variance -> RangeOverflow | EI:177 (`methods[..3]` includes Standardized, +-1e308) | PINNED |
| norm.rs:74 | standardize same arithmetic/platform guarantee as dbsf | FT:368 golden std bits | PINNED |

## src/order.rs
| ref | claim | check | status |
|---|---|---|---|
| order.rs:7 | canonical_score rewrites -0.0 to +0.0; others incl NaN unchanged | order.rs:38 | PINNED |
| order.rs:9 | `total_cmp` puts -0.0 below +0.0 so equals would not tie | order.rs:91 (line 98 `score_descending(0.0,-0.0)==Less`) | PINNED |
| order.rs:14 | score_descending: largest first, total_cmp | order.rs:52 | PINNED |
| order.rs:19 | sort_scored: score desc, then `tie`, then input order | order.rs:60 order_is_score_then_tie_break_then_input_order | PINNED |
| order.rs:22 | id's `Hash` and `Ord` never consulted | order.rs:82 id_hash_and_ord_never_decide | PINNED |
| order.rs:22 | `tie` may be inconsistent: stable, never panics | `sort_scored` never called with an inconsistent comparator; stable_sort_by does (sort.rs:149, 170) and fuse does (FT:789), but fuse calls `stable_sort_by` directly, not `sort_scored` | WEAK |
| order.rs:23 | `|_, _| Ordering::Equal` means no tie-break | order.rs:60 (line 63 asserts input order) | PINNED |

## src/pairwise.rs (private module; checked via fuse)
| ref | claim | check | status |
|---|---|---|---|
| pairwise.rs:3 | each returns `(id, score)` in first-appearance order, no hash order reaches output | no direct call; seen only after fuse's stable sort. FT:466 has a two-item tie (a before b); D:114-135 compare after sorting | WEAK |
| pairwise.rs:8 | "unweighted results are the same" as rankops 0.3.0 | D:114 condorcet_agrees, D:122 copeland_agrees, D:130 median_rank_agrees, but the oracle is `rankops = "=0.5.1"` (Cargo.toml:19), not 0.3.0 | WEAK |
| pairwise.rs:9 | per-list weights honoured | FT:466 pairwise_methods_honour_weights | PINNED |
| pairwise.rs:31 | better position preferred; present beats absent; neither -> no preference | pairwise.rs:143; pairwise.rs:133 | PINNED |
| pairwise.rs:48 | Condorcet score = number of other items beaten | FT:432 condorcet_exact_values | PINNED |
| pairwise.rs:48 | beats when preferring lists carry > half the weight; unit weights: strict majority, absent lists count against | FT:466 (heavy: a=1.0); RC:146 a_list_holding_neither_id_still_counts_toward_the_total_weight | PINNED |
| pairwise.rs:70 | Copeland = pairwise wins minus losses, heavier side decides | FT:438; FT:466 | PINNED |
| pairwise.rs:71 | equal weight both sides is a tie (neither win nor loss) | FT:466 (unit weights Copeland `a:0, b:0`) | PINNED |
| pairwise.rs:91 | median rank: weighted median of 0-indexed positions, absent = longest length + 1, score `1/(1+median)` | FT:444 (penalty 4); RC:161 median_rank_penalty_comes_from_the_longest_input_list; README.md:171-173 doctest | PINNED |
| pairwise.rs:94 | median is first position where cumulative weight reaches half; exactly half -> midpoint of it and the next | FT:451; RC2:69 equal_positions_from_different_lists_add_their_weights | PINNED |
| pairwise.rs:96 | unit weights: usual median (middle, or mean of two middle) | FT:444 (odd); FT:451 (even) | PINNED |
| pairwise.rs:97 | "exact for weights that are exactly representable sums; other weights can land on either side of half by rounding" | none | UNTESTED |

## src/sort.rs
| ref | claim | check | status |
|---|---|---|---|
| sort.rs:4 | never panics on non-total comparator; unspecified but deterministic order | sort.rs:149 intransitive_comparator_terminates_deterministically_as_a_permutation; sort.rs:170 | PINNED |
| sort.rs:5 | result always a permutation of the input | sort.rs:149, 170 (assert_permutation) | PINNED |
| sort.rs:9 | stable: equal items keep input order | sort.rs:101 is_stable_on_equal_keys; sort.rs:126 | PINNED |
| sort.rs:11 | never panics on intransitive / non-reflexive comparator | sort.rs:149; sort.rs:170 (always-Less, always-Greater, counter) | PINNED |
| sort.rs:12 | a comparator closure that itself panics propagates | sort.rs:209 a_panicking_comparator_propagates | PINNED |
| sort.rs:13 | "Runs in O(n log n) comparisons" | none | UNTESTED |
| sort.rs:13 | "O(n) extra space" | none | UNTESTED |
| sort.rs:13 | "contains no `unsafe`" | Cargo.toml:22 `[lints.rust] unsafe_code = "forbid"`: compiler lint, not a test | WEAK |

## src/lib.rs
| ref | claim | check | status |
|---|---|---|---|
| lib.rs:5 | one entry point `fuse::fuse` taking method and Options | FT:26 onward (every FT fuse test) | PINNED |
| lib.rs:5 | the 16 named functions are logic-free two-list wrappers | FT:1015, 1039, 1066; proptests FT:1097, FT:1134; RC2:11 | PINNED |
| lib.rs:8 | `isr` uses k = 1 | FT:1066 (`RankMethod::Isr { k: 1.0 }`) | PINNED |
| lib.rs:8 | `rbc` uses persistence 0.8 | FT:1066 (`Rbc { persistence: 0.8 }`) | PINNED |
| lib.rs:9 | `standardized` clips -3 to 3 | FT:1066 | PINNED |
| lib.rs:12 | doctest: `rrf(keyword, dense)` puts `d2` first | doctest lib.rs:12 (asserts `items[0].0 == "d2"`) | PINNED |
| lib.rs:21 | README code blocks compile and run as doctests | lib.rs:22-24 `#[cfg(doctest)] #[doc = include_str!("../README.md")]` (mechanism itself) | PINNED |

## src/fuse.rs
| ref | claim | check | status |
|---|---|---|---|
| fuse.rs:4 | fuse validates every list (D9, D10), weights (D13), config (D11) | FT:593, 602, 623, 579 | PINNED |
| fuse.rs:5 | accumulates in fixed order (list, then item) | FT:762 ties_keep_first_appearance_order; golden bits FT:353 | PINNED |
| fuse.rs:6 | applies veto/force, orders, then truncates to top_k | FT:853 forced_items_consume_top_k; doctest fuse.rs:753 | PINNED |
| fuse.rs:8 | rank method cannot be handed Scored (type chosen by list type, D4) | doctest fuse.rs:765 (compile_fail) | PINNED |
| fuse.rs:11 | module doctest: Rrf k=60 puts `d2` first | doctest fuse.rs:11 | PINNED |
| fuse.rs:36 | Ranked::new: duplicates reported by fuse as DuplicateId | FT:602 | PINNED |
| fuse.rs:42 | Ranked::as_slice: items best first | FT:900 (line 904 `as_slice() == ["b","d","a","c"]`) | PINNED |
| fuse.rs:48,54 | Ranked::len, is_empty | FT:900 (lines 905-906); FT:917 (line 926 is_empty) | PINNED |
| fuse.rs:68 | Scored::new: non-finite and duplicate reported by fuse | FT:593; FT:602 | PINNED |
| fuse.rs:74 | Scored::as_slice: pairs in order given | FT:917 accessors (line 920) | PINNED |
| fuse.rs:80,86 | Scored::len, is_empty | FT:917 (lines 921-925) | PINNED |
| fuse.rs:94 | into_ranked: score descending, ties in input order | FT:900 scored_into_ranked_sorts_by_score_then_input_order | PINNED |
| fuse.rs:98 | into_ranked errors NonFiniteScore/DuplicateId with list 0 | FT:900 (lines 907-914) | PINNED |
| fuse.rs:110 | Rrf adds `weight/(k+rank)`, 1-indexed | FT:26, 40, 54 | PINNED |
| fuse.rs:111 | Rrf k must be finite and > 0 else InvalidConfig | FT:579; EI:78 | PINNED |
| fuse.rs:116 | Borda: `weight*(n-p)`, first gets n, last 1 | FT:107 borda_exact_values; FT:118 | PINNED |
| fuse.rs:117 | Borda: absent items get 0 from a list | FT:107 (y only in list 1 totals 2); FT:118 | PINNED |
| fuse.rs:119 | Isr adds `weight/sqrt(k+pos)`, 0-indexed | FT:65; FT:78 | PINNED |
| fuse.rs:121 | Isr k finite and > 0 else InvalidConfig (pos=0 no div by zero) | FT:97 bad_isr_k (k=0 rejected); EI:78 | PINNED |
| fuse.rs:122 | Isr uses only sqrt, bit-identical | FT:353 golden isr bits | PINNED |
| fuse.rs:126 | Isr doctest ids `[b,a,c]` | doctest fuse.rs:126 | PINNED |
| fuse.rs:141 | Rbc adds `weight*(1-p)*p^pos` | FT:319 rbc_exact_values (weighted too) | PINNED |
| fuse.rs:142 | Rbc p strictly in (0,1) else InvalidConfig | FT:398 (0,1,-0.5,1.5,NaN,+-inf); EI:78 | PINNED |
| fuse.rs:143 | p^pos by repeated multiplication, never powf/powi, bit-identical | FT:335 rbc_golden_bit_patterns_at_ranks_0_1_100_1000 (pins bits, not the absence of powf) | PINNED |
| fuse.rs:148 | Rbc doctest ids `[b,a,c]` | doctest fuse.rs:148 | PINNED |
| fuse.rs:163 | Condorcet: count of others beaten; beats when preferring lists carry > half weight; present beats absent; unit = strict majority | FT:432; FT:466; RC:146 | PINNED |
| fuse.rs:169 | Condorcet doctest ids and `items[0].1 == 2.0` | doctest fuse.rs:169 | PINNED |
| fuse.rs:183 | Copeland: wins minus losses, heavier side decides, equal weight tie | FT:438; FT:466 | PINNED |
| fuse.rs:187 | Copeland doctest ids `[a,b,c]` | doctest fuse.rs:187 | PINNED |
| fuse.rs:200 | MedianRank: weighted median, absent = longest length + 1, score `1/(1+median)` | FT:444; RC:161 | PINNED |
| fuse.rs:201 | unit weights, even count takes mean of two middle positions | FT:451 median_rank_even_count_takes_the_midpoint | PINNED |
| fuse.rs:207 | MedianRank doctest ids `[a,b,c]` | doctest fuse.rs:207 | PINNED |
| fuse.rs:222 | all score methods but Dbsf/Standardized/raw Comb* min-max normalise each list | FT:526 combsum; FT:539 weighted; FT:533 combmnz | PINNED |
| fuse.rs:223 | constant list normalises to 0.5 | FT:559 constant_scored_list_contributes_one_half; D:225 | PINNED |
| fuse.rs:223 | overflowing range is RangeOverflow | FT:669; EI:177 | PINNED |
| fuse.rs:223 | summing methods: absent items get 0 | FT:526 (z absent from list 1 and x absent from list 2 contribute 0); FT:182 | PINNED |
| fuse.rs:223 | CombMax/Min/Med/Anz look only at lists containing the item | doctest fuse.rs:298 CombMin (ids `[a,b,c]`; absent-as-0 would give b,a,c); FT:260 | PINNED |
| fuse.rs:228 | Weighted: weights scaled to sum 1, equal when none | FT:539 (3:1 -> 0.75/0.25); FT:546 | PINNED |
| fuse.rs:230 | CombSum: weights as given (1 when none) | FT:552 combsum_uses_weights_as_given; FT:526 | PINNED |
| fuse.rs:232 | CombMnz = CombSum times number of lists containing item | FT:533 combmnz_exact_values; README.md:199-202 doctest | PINNED |
| fuse.rs:232 | duplicate id inside one list is an error (D10) | FT:602 (CombMnz in loop); D:263 | PINNED |
| fuse.rs:234 | Dbsf: per-list mean/pop-std z clamp [-3,3], `z/6+0.5`, summed with weights as given | FT:131; RC:94 dbsf_multiplies_each_contribution_by_the_list_weight; README.md:222-225 | PINNED |
| fuse.rs:236 | Dbsf: "A list with `std <= 1e-9` normalises to 0.5" | RC:117 brackets (1e-10 -> 0.5; 2e-9 -> not); exact boundary 1e-9 not hit | WEAK |
| fuse.rs:240 | Dbsf doctest ids `[b,a,c]` | doctest fuse.rs:240 | PINNED |
| fuse.rs:252 | Standardized: z clamped to [clip_min, clip_max], summed with weights as given | FT:182; FT:194; FT:233 (weights 1,20,0.5) | PINNED |
| fuse.rs:253 | Standardized: absent items add 0 | FT:182 (x only in list 1 -> 1.0, y -1.0, z 0.0) | PINNED |
| fuse.rs:254 | Standardized: constant list gives 0 for every item | FT:182 (list 2 constant); RC:117 (asserts exactly 0.0) | PINNED |
| fuse.rs:254 | clip_min finite and <= clip_max finite; InvalidConfig names offending parameter | FT:204 (5 cases named); EI:78 | PINNED |
| fuse.rs:255 | "fixes rankops' clamp panic" | FT:204 (no panic on any bad bounds) | PINNED |
| fuse.rs:259 | Standardized doctest ids `[a,b,c]` | doctest fuse.rs:259 | PINNED |
| fuse.rs:276 | CombMax: highest raw score among containing lists, times weight | FT:260; FT:268; README.md:195 | PINNED |
| fuse.rs:279 | CombMax doctest ids and `items[0].1 == 5.0` | doctest fuse.rs:279 | PINNED |
| fuse.rs:294 | CombMin: lowest raw score times weight | FT:260; FT:268; README.md:196 | PINNED |
| fuse.rs:298 | CombMin doctest ids `[a,b,c]` | doctest fuse.rs:298 | PINNED |
| fuse.rs:310 | CombMed: median over containing lists; even count midpoint | FT:277; FT:291 | PINNED |
| fuse.rs:311 | CombMed "Raw scores times the list weight" | README.md:197 doctest (weights `[2.0,0.5]`, expects b 4.2); no named test, FT/D/EI use default weights only | PINNED |
| fuse.rs:313 | CombMed doctest ids and `items[0].1 == 3.5` | doctest fuse.rs:313 | PINNED |
| fuse.rs:328 | CombAnz: mean of non-zero scores over containing lists | FT:312 combanz_averages_only_non_zero_scores; README.md:227-238 | PINNED |
| fuse.rs:329 | CombAnz: item with all-zero scores gets 0 | FT:312 (z -> 0.0) | PINNED |
| fuse.rs:330 | CombAnz "Raw scores times the list weight" | README.md:198 doctest (weights `[2.0,0.5]`); no named test | PINNED |
| fuse.rs:331 | CombAnz doctest ids and `items[0].1 == 4.0` | doctest fuse.rs:331 | PINNED |
| fuse.rs:352 | `Source` is "Sealed; its methods are not public API" | none (README.md:124-134 uses `Source` as a bound only) | UNTESTED |
| fuse.rs:581 | without a tie-break, ties keep input order | FT:762 | PINNED |
| fuse.rs:609 | Options::new defaults: no top_k, weight 1 per list, ties in input order, no veto, no force | FT:546 (default weights), FT:762, FT:737 (line 748 top_k absent via 99), FT:526 | PINNED |
| fuse.rs:615 | top_k keeps at most n, after veto and force | FT:737; FT:853; doctest fuse.rs:753 | PINNED |
| fuse.rs:615 | top_k(0) gives empty result, not an error | FT:737; EI:219 | PINNED |
| fuse.rs:622 | weights: each finite and >= 0, sum > 0, count = list count, else InvalidWeights/LengthMismatch | FT:623; EI:140 | PINNED |
| fuse.rs:623 | "A weight is never replaced or ignored (D13)" | FT:233 (three lists); FT:570 zero weight | PINNED |
| fuse.rs:630 | tie_break_ranker orders tied items by ranker position | FT:768 tie_break_ranker_orders_ties_and_absent_last; README.md:279-283 | PINNED |
| fuse.rs:630 | items the ranker lacks come last | FT:768 (b last) | PINNED |
| fuse.rs:631 | "if the ranker repeats an id its first position counts" | none | UNTESTED |
| fuse.rs:645 | tie_break_by: `Less` puts first argument earlier | FT:782 tie_break_comparator | PINNED |
| fuse.rs:646 | inconsistent comparator cannot panic; order unspecified but deterministic | FT:789 | PINNED |
| fuse.rs:647 | "a closure that itself panics propagates" (through fuse) | none at fuse level (sort.rs:209 pins only `stable_sort_by`) | UNTESTED |
| fuse.rs:649 | closure must be 'static: borrowing local does not compile, `move` does | doctest fuse.rs:651 (compile_fail), doctest fuse.rs:661 | PINNED |
| fuse.rs:676 | veto: listed items do not appear | FT:838 | PINNED |
| fuse.rs:676 | "Veto beats force" | FT:872 | PINNED |
| fuse.rs:686 | force: before all unforced, usual order among themselves | FT:845 | PINNED |
| fuse.rs:687 | forced items count toward top_k | FT:853 | PINNED |
| fuse.rs:702 | Fused.items best first, score never -0.0 | FT:968 (windows non-increasing); FT:990 (no -0.0, three score methods); FT:808 | PINNED |
| fuse.rs:704 | conflicts: ids in both veto and force that appear in input, first-appearance order, vetoed | FT:872 ("unseen" excluded, order x,z); EI:241 | PINNED |
| fuse.rs:743 | output order: forced, score desc, ranker/comparator, first appearance | FT:845, 762, 768, 775, 782 | PINNED |
| fuse.rs:745 | accumulation fixed order, bit-identical on every platform (D14) | FT:353, 368, 335 golden bits (one host) | PINNED |
| fuse.rs:747 | "No list at all is `Ok` with an empty result" | FT:689; EI:17 | PINNED |
| fuse.rs:753 | doctest: veto + top_k(1) keeps `a` | doctest fuse.rs:753 | PINNED |
| fuse.rs:765 | doctest: mixed kinds does not compile | doctest fuse.rs:765 (compile_fail) | PINNED |
| fuse.rs:773 | doctest: two ranked lists compile and run | doctest fuse.rs:773 | PINNED |
| fuse.rs:782 | each listed error variant is returned (NonFinite, Duplicate, InvalidWeights, LengthMismatch, InvalidConfig, RangeOverflow) | FT:593, 602, 623, 579, 669 | PINNED |
| fuse.rs:783 | "Validation covers every list, including items that are later vetoed" | FT:680 validation_covers_vetoed_items (NaN case only; duplicate on vetoed item not tested) | PINNED |
| fuse.rs:784 | "Nothing panics except a tie-break closure that itself panics" | FT:990 sweep (3 score methods), FT:968 (3 rank methods), FT:789; no sweep over the other methods or the weights/top_k/veto/force options | WEAK |
| fuse.rs:866-1188 | each of the 16 wrappers "Same as `fuse` with <method> and default Options" | FT:1015 wrappers_equal_fuse; FT:1039; FT:1066; proptests FT:1097, FT:1134 | PINNED |
| fuse.rs:878 | rrf Errors: DuplicateId if an id repeats | FT:1180 wrappers_report_errors | PINNED |
| fuse.rs:917 | weighted Errors: NonFiniteScore | FT:1180 | PINNED |
| fuse.rs:898,917,938,980,1004,1025,1049,1066,1087,1108,1129,1155,1181,1207 | Errors sections of the other 14 wrappers ("As rrf"/"As weighted": DuplicateId, Duplicate, RangeOverflow) | scored wrappers: FT:1134 compares to fuse on arbitrary f64 and duplicate ids (Err equals fuse's Err, variant not asserted); ranked wrappers: FT:1134 dedups lists so no error path; borda/condorcet/copeland/median_rank/isr/rbc DuplicateId never asserted through the wrapper | WEAK |
| fuse.rs:1138 | isr is `fuse` with Isr k = 1 | FT:1066 | PINNED |
| fuse.rs:1164 | rbc is `fuse` with Rbc persistence 0.8 (the golden test's value) | FT:1066; FT:335 uses 0.8 | PINNED |
| fuse.rs:1190 | standardized is Standardized -3..3 | FT:1066 | PINNED |
| fuse.rs:869-1176 | wrapper doctests: first item of each (e.g. combmin `a`, standardized `a`, others `b`) | 16 doctests, each asserts `items[0].0` | PINNED |

## UNTESTED: searches run
All greps over `src/*.rs`, `tests/*.rs`, plus README.md (doctests); positive control for the same tool: `tie_break_ranker` found FT:768, 770, 777.

1. pairwise.rs:97 (exact-half rounding with non-representable weights)
   - `weights\(vec!\[[^\]]*\b0\.[0-9]*[1-9]` over src/*.rs, tests/*.rs: hits only FT:41 `[2.0, 0.5]`, FT:240 `[1.0, 20.0, 0.5]`, RC:107 `[2.0, 0.5]` (all exactly representable); no weight like 0.1/0.3.
   - read every test of the three pairwise methods (FT:432-512, RC:146, RC:161, RC2:69, pairwise.rs:133-155): all weights are small integers or 0.5.
2. sort.rs:13 (O(n log n) comparisons, O(n) space)
   - `n log n|comparisons` over src, tests, Cargo.toml, README.md: only the doc comment itself (sort.rs:13) and norm.rs:17 ("comparisons" in another sense).
   - Read all sort.rs tests (74-214): none counts comparator calls or measures memory.
3. fuse.rs:352 (Source sealed)
   - `Sealed|sealed|Source` over src, tests, README.md: src/fuse.rs:348-353, 383-384 (definition) and README.md:119-134 (using `Source` as a bound); no `compile_fail` implementing `Source` for an outside type.
4. fuse.rs:631 (ranker repeats an id, first position counts)
   - `tie_break_ranker` over the whole worktree: FT:768-777 and README.md:281-289 only; ranker lists there are `["c","a"]`, `["b","a"]`, `["b","a"]`, none with a repeat.
5. fuse.rs:647 (panicking tie-break closure propagates through fuse)
   - `catch_unwind|should_panic` over src, tests: only sort.rs:210 (calls `stable_sort_by` directly).
   - `tie_break|panic` over tests/: only the comment at EI:3. FT `panic!` hits (FT:217, 587) are match-arm failures, not tie-break closures.
