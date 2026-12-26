// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! Out-of-range input sweep: what `fuse` returns for NaN, infinities, empty lists, one item and huge values.
//! Every case is a typed result; none panics.

use sortant::error::{FuseError, WeightProblem};
use sortant::fuse::{Options, RankMethod, Ranked, ScoreMethod, Scored, fuse};

fn two() -> Ranked<&'static str> {
    Ranked::new(vec!["a", "b"])
}

fn ids(items: &[(&'static str, f64)]) -> Vec<&'static str> {
    items.iter().map(|(id, _)| *id).collect()
}

#[test]
fn no_lists_and_empty_lists_give_an_empty_result() {
    let none: [Ranked<&str>; 0] = [];
    let method = RankMethod::Rrf { k: 60.0 };
    assert!(
        fuse(&none, &method, &Options::new())
            .unwrap()
            .items
            .is_empty()
    );
    let empty = [Ranked::new(Vec::<&str>::new())];
    assert!(
        fuse(&empty, &method, &Options::new())
            .unwrap()
            .items
            .is_empty()
    );
    let empty_scored = [Scored::new(Vec::<(&str, f64)>::new())];
    for m in [
        ScoreMethod::CombSum,
        ScoreMethod::Dbsf,
        ScoreMethod::CombMax,
    ] {
        assert!(
            fuse(&empty_scored, &m, &Options::new())
                .unwrap()
                .items
                .is_empty()
        );
    }
}

#[test]
fn one_item_lists() {
    let one = [Ranked::new(vec!["a"])];
    let fused = fuse(&one, &RankMethod::Rrf { k: 60.0 }, &Options::new()).unwrap();
    assert_eq!(fused.items, vec![("a", 1.0 / 61.0)]);
    let one_s = [Scored::new(vec![("a", 5.0)])];
    // A one-item list is constant: min-max and DBSF give 0.5 (contract D16), standardised gives 0.
    assert_eq!(
        fuse(&one_s, &ScoreMethod::CombSum, &Options::new())
            .unwrap()
            .items,
        vec![("a", 0.5)]
    );
    assert_eq!(
        fuse(&one_s, &ScoreMethod::Dbsf, &Options::new())
            .unwrap()
            .items,
        vec![("a", 0.5)]
    );
    let std = ScoreMethod::Standardized {
        clip_min: -3.0,
        clip_max: 3.0,
    };
    assert_eq!(
        fuse(&one_s, &std, &Options::new()).unwrap().items,
        vec![("a", 0.0)]
    );
}

#[test]
fn bad_method_parameters_are_invalid_config() {
    for k in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        for m in [RankMethod::Rrf { k }, RankMethod::Isr { k }] {
            let err = fuse(&[two()], &m, &Options::new()).unwrap_err();
            assert!(
                matches!(err, FuseError::InvalidConfig { parameter: "k", .. }),
                "{err:?}"
            );
        }
    }
    for p in [f64::NAN, 0.0, 1.0] {
        let err = fuse(
            &[two()],
            &RankMethod::Rbc { persistence: p },
            &Options::new(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                FuseError::InvalidConfig {
                    parameter: "persistence",
                    ..
                }
            ),
            "{err:?}"
        );
    }
    let lo_gt_hi = ScoreMethod::Standardized {
        clip_min: -3.0,
        clip_max: -4.0,
    };
    let s = [Scored::new(vec![("a", 1.0), ("b", 2.0)])];
    let err = fuse(&s, &lo_gt_hi, &Options::new()).unwrap_err();
    assert!(
        matches!(
            err,
            FuseError::InvalidConfig {
                parameter: "clip_min",
                ..
            }
        ),
        "{err:?}"
    );
}

#[test]
fn huge_but_valid_parameters_are_accepted() {
    let fused = fuse(&[two()], &RankMethod::Rrf { k: 1e308 }, &Options::new()).unwrap();
    assert_eq!(ids(&fused.items), ["a", "b"]);
    let fused = fuse(
        &[two()],
        &RankMethod::Rbc {
            persistence: 1e-308,
        },
        &Options::new(),
    )
    .unwrap();
    assert_eq!(ids(&fused.items), ["a", "b"]);
}

#[test]
fn bad_weights_are_typed_errors() {
    let m = RankMethod::Rrf { k: 60.0 };
    let one = [two()];
    let weight = |w: f64| fuse(&one, &m, &Options::new().weights(vec![w])).unwrap_err();
    assert_eq!(
        weight(f64::NAN),
        FuseError::InvalidWeights(WeightProblem::NotFinite { index: 0 })
    );
    assert_eq!(
        weight(f64::INFINITY),
        FuseError::InvalidWeights(WeightProblem::NotFinite { index: 0 })
    );
    assert_eq!(
        weight(-1.0),
        FuseError::InvalidWeights(WeightProblem::Negative { index: 0 })
    );
    assert_eq!(
        weight(0.0),
        FuseError::InvalidWeights(WeightProblem::ZeroSum)
    );
    // A huge weight is fine; two of them overflow the sum, which is reported rather than turned into infinity.
    assert!(fuse(&one, &m, &Options::new().weights(vec![1e308])).is_ok());
    let two_lists = [two(), two()];
    let err = fuse(&two_lists, &m, &Options::new().weights(vec![1e308, 1e308])).unwrap_err();
    assert!(
        matches!(
            err,
            FuseError::InvalidConfig {
                parameter: "sum of weights",
                ..
            }
        ),
        "{err:?}"
    );
}

#[test]
fn non_finite_and_overflowing_scores_are_typed_errors() {
    let methods = [
        ScoreMethod::CombSum,
        ScoreMethod::Dbsf,
        ScoreMethod::Standardized {
            clip_min: -3.0,
            clip_max: 3.0,
        },
        ScoreMethod::CombMax,
    ];
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let list = [Scored::new(vec![("a", bad), ("b", 1.0)])];
        for m in &methods {
            let err = fuse(&list, m, &Options::new()).unwrap_err();
            assert_eq!(
                err,
                FuseError::NonFiniteScore { list: 0, index: 0 },
                "{m:?}"
            );
        }
    }
    let big = [Scored::new(vec![("a", 1e308), ("b", -1e308)])];
    for m in &methods[..3] {
        assert_eq!(
            fuse(&big, m, &Options::new()).unwrap_err(),
            FuseError::RangeOverflow { list: 0 },
            "{m:?}"
        );
    }
    // CombMax does not subtract, so the same list is fine.
    let fused = fuse(&big, &ScoreMethod::CombMax, &Options::new()).unwrap();
    assert_eq!(fused.items, vec![("a", 1e308), ("b", -1e308)]);
}

#[test]
fn a_repeated_id_is_a_duplicate_error() {
    let dup = [Ranked::new(vec!["a", "a"])];
    let err = fuse(&dup, &RankMethod::Borda, &Options::new()).unwrap_err();
    assert_eq!(err, FuseError::DuplicateId { list: 0, index: 1 });
}

#[test]
fn top_k_zero_and_huge() {
    let none = fuse(&[two()], &RankMethod::Borda, &Options::new().top_k(0)).unwrap();
    assert!(none.items.is_empty());
    let all = fuse(
        &[two()],
        &RankMethod::Borda,
        &Options::new().top_k(usize::MAX),
    )
    .unwrap();
    assert_eq!(all.items, vec![("a", 2.0), ("b", 1.0)]);
}

#[test]
fn an_empty_list_among_others_changes_no_score() {
    let alone = fuse(&[two(), two()], &RankMethod::Borda, &Options::new()).unwrap();
    let empty = Ranked::new(Vec::<&str>::new());
    let with_empty = fuse(&[two(), empty, two()], &RankMethod::Borda, &Options::new()).unwrap();
    assert_eq!(with_empty, alone);
    assert_eq!(with_empty.items, vec![("a", 4.0), ("b", 2.0)]);
}

#[test]
fn conflicts_ignore_top_k_and_need_the_id_in_a_list() {
    let options = Options::new().veto(["a", "z"]).force(["a", "z"]).top_k(0);
    let fused = fuse(&[two()], &RankMethod::Borda, &options).unwrap();
    assert!(fused.items.is_empty());
    assert_eq!(fused.conflicts, vec!["a"]);
}
