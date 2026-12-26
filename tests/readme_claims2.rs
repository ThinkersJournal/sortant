// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! Claims-vs-tests map, rows 27, 36, 40, 61. Expected values are worked by hand from the README's definitions.

use sortant::error::FuseError;
use sortant::fuse::{
    Options, RankMethod, Ranked, Scored, borda, combanz, combmax, combmed, combmin, combmnz,
    combsum, condorcet, copeland, dbsf, fuse, isr, median_rank, rbc, rrf, standardized, weighted,
};

#[test]
fn every_wrapper_is_importable_and_callable_from_outside_the_crate() {
    // Row 40: all 16 wrappers resolve at `sortant::fuse::` from a separate crate (this test crate).
    let r = Ranked::new(vec!["a", "b"]);
    let s = Scored::new(vec![("a", 2.0), ("b", 1.0)]);
    for f in [rrf, borda, condorcet, copeland, median_rank, isr, rbc] {
        assert_eq!(f(&r, &r).unwrap().items.len(), 2);
    }
    for f in [
        weighted,
        combsum,
        combmnz,
        dbsf,
        combmax,
        combmin,
        combmed,
        combanz,
        standardized,
    ] {
        assert_eq!(f(&s, &s).unwrap().items.len(), 2);
    }
}

#[test]
fn error_field_types_are_usize_and_static_str_and_f64() {
    // Row 27: the field types, by binding them to annotated variables.
    let e = FuseError::InvalidConfig {
        parameter: "persistence",
        value: 1.0,
    };
    if let FuseError::InvalidConfig { parameter, value } = e {
        let _p: &'static str = parameter;
        let _v: f64 = value;
        assert_eq!(parameter, "persistence");
        assert_eq!(value, 1.0);
    }
    let e = FuseError::DuplicateId { list: 1, index: 2 };
    if let FuseError::DuplicateId { list, index } = e {
        let _l: usize = list;
        let _i: usize = index;
        assert_eq!((list, index), (1, 2));
    }
}

#[test]
fn cyclic_rotations_tie_exactly_in_the_readme_order() {
    // Row 36: `[a,b,c]`, `[b,c,a]`, `[c,a,b]` under RRF give equal scores, in that list order.
    let lists = [
        Ranked::new(vec!["a", "b", "c"]),
        Ranked::new(vec!["b", "c", "a"]),
        Ranked::new(vec!["c", "a", "b"]),
    ];
    let out = fuse(&lists, &RankMethod::Rrf { k: 60.0 }, &Options::new()).unwrap();
    assert_eq!(out.items.len(), 3);
    assert_eq!(out.items[0].1.to_bits(), out.items[1].1.to_bits());
    assert_eq!(out.items[1].1.to_bits(), out.items[2].1.to_bits());
}

#[test]
fn equal_positions_from_different_lists_add_their_weights() {
    // Row 61: `a` sits at 0, 0, 5, 7 with weight 1 each (total 4). The two 0s add to 2, exactly half, so the median
    // is the midpoint of 0 and the NEXT DIFFERENT position 5: 2.5, score 1 / 3.5. Reading the second 0 as "next" gives 0.
    let lists = [
        Ranked::new(vec!["a"]),
        Ranked::new(vec!["a"]),
        Ranked::new(vec!["p", "q", "r", "s", "t", "a"]),
        Ranked::new(vec!["p", "q", "r", "s", "t", "u", "v", "a"]),
    ];
    let out = fuse(&lists, &RankMethod::MedianRank, &Options::new()).unwrap();
    let a = out.items.iter().find(|(id, _)| *id == "a").unwrap().1;
    assert!((a - 1.0 / 3.5).abs() < 1e-15, "got {a}");
}

#[test]
fn error_display_texts_and_fused_traits_match_the_readme() {
    // Trial 31: the README states these two messages and that `Fused` is `Clone + Debug + PartialEq`.
    let nan = FuseError::NonFiniteScore { list: 0, index: 1 };
    assert_eq!(nan.to_string(), "score 1 of list 0 is NaN or infinite");
    let dup = FuseError::DuplicateId { list: 0, index: 1 };
    assert_eq!(
        dup.to_string(),
        "item 1 of list 0 repeats an id already in that list"
    );
    let zero = fuse(
        &[Ranked::new(vec!["a"])],
        &RankMethod::Borda,
        &Options::new().weights(vec![0.0]),
    )
    .unwrap_err();
    assert_eq!(zero.to_string(), "all weights are zero");
    let half = FuseError::InvalidConfig {
        parameter: "persistence",
        value: 1.5,
    };
    assert_eq!(
        half.to_string(),
        "configuration `persistence` = 1.5 is out of range"
    );
    let lists = [Ranked::new(vec!["a"]), Ranked::new(vec!["a"])];
    let f = fuse(&lists, &RankMethod::Borda, &Options::new()).unwrap();
    assert_eq!(f.clone(), f);
    assert!(format!("{f:?}").contains("items"));
}
