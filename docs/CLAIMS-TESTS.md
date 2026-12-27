# README claims and the checks that pin them

The README's behaviour sentences that no earlier test pinned, each with the check that now pins it and the evidence that the
check can fail. "Red by name" means a hand break made that test (or doctest) fail, with a clean tree before and after.
A check with no red recorded says so. Doctest `compile_fail` blocks carry no error code: stable rustdoc does not check
the code, so the reason a block fails is pinned by the compiling control beside it.

| Row | Claim | Check | Seen red |
|-----|-------|-------|----------|
| 6 | `Ranked` and `Scored` are `Debug` and `PartialEq` | `tests/readme_claims.rs` `ranked_and_scored_compare_and_print` | yes: `assert_ne!` made `assert_eq!`, failed this test only (bc1b7dc) |
| 10 | `FuseError` is not exported from `sortant::fuse` | `compile_fail` doctest on `FuseError` (`use sortant::fuse::FuseError;`) | yes: path changed to `sortant::error::FuseError`, `error::FuseError` line 41 failed (bc1b7dc) |
| 11 | `FuseError` is `#[non_exhaustive]` | `compile_fail` doctest (a `match` without a wildcard) | yes: removing the attribute failed `error::FuseError` line 47 only (3 passed, 1 failed), on the pre-merge head of #26 |
| 13, 28 | `InvalidConfig` carries the refused value and prints it | `invalid_config_carries_the_refused_value_and_prints_it` | yes: message text changed, then `parameter` changed to `clip_max`; both failed this test only (bc1b7dc) |
| 17 | `tie_break_by` needs a `'static` closure | `compile_fail` doctest on `Options::tie_break_by`, control beside it | yes: the borrowing closure made `move`, doctest failed |
| 19 | the unannotated closure does not compile | README `compile_fail` block, control above it | yes: annotations added, doctest failed |
| 27 | field types and values of `InvalidConfig` and `DuplicateId` | `tests/readme_claims2.rs` `error_field_types_are_usize_and_static_str_and_f64` | yes: three value breaks failed by assertion |
| 33 | `WeightProblem` is `#[non_exhaustive]` | `compile_fail` doctest on `WeightProblem` | yes: attribute removed, `error::WeightProblem` line 10 failed (bc1b7dc) |
| 36 | cyclic rotations tie exactly under RRF | `cyclic_rotations_tie_exactly_in_the_readme_order` | yes |
| 39 | one call takes one kind of list | `compile_fail` doctest on `fuse`, control beside it | yes: second list made `Ranked`, doctest failed |
| 40 | every wrapper is importable from `sortant::fuse` | `every_wrapper_is_importable_and_callable_from_outside_the_crate` | yes |
| 42 | helper modules reachable from outside the crate | `helper_modules_are_reachable_from_outside_the_crate` | yes: `min_max` expectation changed, failed this test only (bc1b7dc) |
| 48 | DBSF multiplies each contribution by the list weight | `dbsf_multiplies_each_contribution_by_the_list_weight` | yes: wrong `d` failed this test only |
| 50 | the `1e-9` standard-deviation threshold | `std_threshold_is_one_part_in_a_billion` | yes: wide-std bound changed, failed this test only (bc1b7dc) |
| 56 | a list holding neither id still counts toward the total weight | `a_list_holding_neither_id_still_counts_toward_the_total_weight` | yes: expected `x` score changed to 1.0, failed this test only (bc1b7dc) |
| 61 | equal positions from different lists add their weights | `equal_positions_from_different_lists_add_their_weights` | yes |
| — | `Display` of the NaN, duplicate-id, zero-sum and `f64` config errors; `Fused` traits | `error_display_texts_and_fused_traits_match_the_readme` | yes: three text breaks and a clone/eq break |

The MedianRank row that follows from the longest-list rule (`median_rank_penalty_comes_from_the_longest_input_list`) failed with a wrong expected value as well.

Every break above was applied to a clean tree at the SHA shown, the named test failed, the file was restored and `git status` was clean before and after; the clean suite then passed (109 lib, 20, 8, 8, 5 and 6 integration tests, 41 doctests).
