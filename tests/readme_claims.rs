// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! One test per README behaviour sentence that no other test pinned (claims-vs-tests map, rows 6, 13, 28, 42, 48, 50, 56).
//! Every expected value below was worked out by hand from the README's definitions, not copied from a run.

use sortant::error::{FuseError, WeightProblem};
use sortant::fuse::{Options, RankMethod, Ranked, ScoreMethod, Scored, fuse};

#[test]
fn ranked_and_scored_compare_and_print() {
    // Row 6: `Debug` and `PartialEq` on both list types.
    assert_eq!(Ranked::new(vec![1u32, 2]), Ranked::new(vec![1, 2]));
    assert_ne!(Ranked::new(vec![1u32, 2]), Ranked::new(vec![2, 1]));
    assert_eq!(Scored::new(vec![(1u32, 0.5)]), Scored::new(vec![(1, 0.5)]));
    assert_ne!(Scored::new(vec![(1u32, 0.5)]), Scored::new(vec![(1, 0.25)]));
    assert!(format!("{:?}", Ranked::new(vec![7u32])).contains('7'));
    assert!(format!("{:?}", Scored::new(vec![(7u32, 0.5)])).contains("0.5"));
}

#[test]
fn invalid_config_carries_the_refused_value_and_prints_it() {
    // Row 13: persistence 1.0 is refused with that value, shown the way the README shows it.
    let lists = [Ranked::new(vec!["a"]), Ranked::new(vec!["a"])];
    let e = fuse(
        &lists,
        &RankMethod::Rbc { persistence: 1.0 },
        &Options::new(),
    )
    .unwrap_err();
    assert_eq!(
        e,
        FuseError::InvalidConfig {
            parameter: "persistence",
            value: 1.0
        }
    );
    assert_eq!(
        e.to_string(),
        "configuration `persistence` = 1 is out of range"
    );
    // Row 28: `clip_min > clip_max` reports `clip_min` and the value given.
    let scored = [Scored::new(vec![("a", 1.0), ("b", 2.0)])];
    let e = fuse(
        &scored,
        &ScoreMethod::Standardized {
            clip_min: 2.0,
            clip_max: 1.0,
        },
        &Options::new(),
    )
    .unwrap_err();
    assert_eq!(
        e,
        FuseError::InvalidConfig {
            parameter: "clip_min",
            value: 2.0
        }
    );
}

#[test]
fn weight_problems_are_public_and_comparable() {
    let lists = [Ranked::new(vec!["a"]), Ranked::new(vec!["b"])];
    let e = fuse(
        &lists,
        &RankMethod::Borda,
        &Options::new().weights(vec![1.0, -1.0]),
    )
    .unwrap_err();
    assert_eq!(
        e,
        FuseError::InvalidWeights(WeightProblem::Negative { index: 1 })
    );
}

#[test]
fn helper_modules_are_reachable_from_outside_the_crate() {
    // Row 42: the README says `norm`, `order`, `sort` and `input` hold helpers; call one from each.
    assert_eq!(
        sortant::norm::min_max(0, &[1.0, 3.0]).unwrap(),
        vec![0.0, 1.0]
    );
    assert_eq!(
        sortant::order::canonical_score(-0.0).to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        sortant::sort::stable_sort_by(vec![3, 1, 2], |a: &i32, b: &i32| a.cmp(b)),
        vec![1, 2, 3]
    );
    assert!(sortant::input::check_ranked(0, &["a", "b"]).is_ok());
}

#[test]
fn dbsf_multiplies_each_contribution_by_the_list_weight() {
    // Row 48: `a` is only in list A, `d` only in list B, so each score is one weighted contribution.
    // d is the middle of list B's three scores (mean 0.5), so its z is 0 and its contribution is 0.5 * 0.5 = 0.25.
    let lists = [
        Scored::new(vec![("a", 10.0), ("b", 4.0), ("c", 1.0)]),
        Scored::new(vec![("b", 0.8), ("c", 0.2), ("d", 0.5)]),
    ];
    let plain = fuse(&lists, &ScoreMethod::Dbsf, &Options::new())
        .unwrap()
        .items;
    let weighted = fuse(
        &lists,
        &ScoreMethod::Dbsf,
        &Options::new().weights(vec![2.0, 0.5]),
    )
    .unwrap()
    .items;
    let get = |items: &[(&str, f64)], id: &str| items.iter().find(|(i, _)| *i == id).unwrap().1;
    assert_eq!(get(&weighted, "a"), 2.0 * get(&plain, "a"));
    assert_eq!(get(&weighted, "d"), 0.25);
}

#[test]
fn std_threshold_is_one_part_in_a_billion() {
    // Row 50: a list whose standard deviation is 1e-10 (<= 1e-9) scores 0.5 for every id under DBSF and 0 under Standardised;
    // one with standard deviation 2e-9 does not.
    let flat = [Scored::new(vec![("a", 1.0), ("b", 1.0 + 2e-10)])];
    let dbsf = fuse(&flat, &ScoreMethod::Dbsf, &Options::new())
        .unwrap()
        .items;
    assert!(dbsf.iter().all(|(_, s)| *s == 0.5), "{dbsf:?}");
    let std = fuse(
        &flat,
        &ScoreMethod::Standardized {
            clip_min: -3.0,
            clip_max: 3.0,
        },
        &Options::new(),
    )
    .unwrap()
    .items;
    assert!(std.iter().all(|(_, s)| *s == 0.0), "{std:?}");
    // Two scores 4e-9 apart have population std 2e-9: z is +1 and -1, so DBSF gives 0.5 +/- 1/6.
    let wide = [Scored::new(vec![("a", 4e-9), ("b", 0.0)])];
    let dbsf = fuse(&wide, &ScoreMethod::Dbsf, &Options::new())
        .unwrap()
        .items;
    assert!((dbsf[0].1 - (0.5 + 1.0 / 6.0)).abs() < 1e-9, "{dbsf:?}");
    assert!((dbsf[1].1 - (0.5 - 1.0 / 6.0)).abs() < 1e-9, "{dbsf:?}");
}

#[test]
fn a_list_holding_neither_id_still_counts_toward_the_total_weight() {
    // Row 56: with only [x, y], x beats y (1 of 1 lists); adding a list [z] that holds neither makes it 1 of 2, not more than half.
    let one = [Ranked::new(vec!["x", "y"])];
    let items = fuse(&one, &RankMethod::Condorcet, &Options::new())
        .unwrap()
        .items;
    assert_eq!(items, [("x", 1.0), ("y", 0.0)]);
    let two = [Ranked::new(vec!["x", "y"]), Ranked::new(vec!["z"])];
    let items = fuse(&two, &RankMethod::Condorcet, &Options::new())
        .unwrap()
        .items;
    assert_eq!(items, [("x", 0.0), ("y", 0.0), ("z", 0.0)]);
}

#[test]
fn median_rank_penalty_comes_from_the_longest_input_list() {
    // Narrow check (README paragraph on MedianRank): lists [a], [a], [p, q, r], weights [1, 1, 2]. Penalty = 3 + 1 = 4 for `a` in the
    // third list. Sorted (position, weight): (0,1), (0,1), (4,2); total 4; cumulative weight is exactly 2 after the second entry,
    // so the median is (0 + 4) / 2 = 2 and the score is 1 / 3.
    let lists = [
        Ranked::new(vec!["a"]),
        Ranked::new(vec!["a"]),
        Ranked::new(vec!["p", "q", "r"]),
    ];
    let items = fuse(
        &lists,
        &RankMethod::MedianRank,
        &Options::new().weights(vec![1.0, 1.0, 2.0]),
    )
    .unwrap()
    .items;
    assert_eq!(items[0], ("a", 1.0 / 3.0));
}
