// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! Checks for rustdoc sentences that no other test pinned (docs/RUSTDOC-CLAIMS.md).

use sortant::fuse::{Options, RankMethod, Ranked, fuse};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Two one-item lists under Borda give `a` and `b` the same score, so the tie-break decides their order.
fn tied() -> [Ranked<&'static str>; 2] {
    [Ranked::new(vec!["a"]), Ranked::new(vec!["b"])]
}

fn ids(items: &[(&'static str, f64)]) -> Vec<&'static str> {
    items.iter().map(|(id, _)| *id).collect()
}

#[test]
fn a_ranker_that_repeats_an_id_counts_its_first_position() {
    let lists = tied();
    let plain = fuse(&lists, &RankMethod::Borda, &Options::new()).unwrap();
    assert_eq!(ids(&plain.items), ["a", "b"]);
    assert_eq!(plain.items[0].1, plain.items[1].1);
    // `b` is at positions 0 and 2, `a` at 1: the first position puts `b` ahead of `a`; the last would put `a` ahead.
    let ranker = Ranked::new(vec!["b", "a", "b"]);
    let options = Options::new().tie_break_ranker(&ranker);
    let fused = fuse(&lists, &RankMethod::Borda, &options).unwrap();
    assert_eq!(ids(&fused.items), ["b", "a"]);
}

#[test]
fn a_tie_break_closure_that_panics_propagates_through_fuse() {
    let lists = tied();
    // Control: the same call with a closure that does not panic returns `Ok`, and the closure runs.
    let options = Options::new().tie_break_by(|x: &&str, y: &&str| y.cmp(x));
    let fused = fuse(&lists, &RankMethod::Borda, &options).unwrap();
    assert_eq!(ids(&fused.items), ["b", "a"]);
    let panicking = Options::new().tie_break_by(|_: &&str, _: &&str| panic!("caller closure"));
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        fuse(&lists, &RankMethod::Borda, &panicking).map(|f| f.items.len())
    }));
    assert!(outcome.is_err());
}

#[test]
fn k_and_persistence_ranges_are_the_ones_the_readme_states() {
    use sortant::error::FuseError;
    let lists = [Ranked::new(vec!["a", "b"])];
    let run = |m: RankMethod| fuse(&lists, &m, &Options::new()).map(|f| f.items.len());
    // Controls: values inside the stated ranges are accepted.
    assert_eq!(run(RankMethod::Rrf { k: 0.5 }).unwrap(), 2);
    assert_eq!(run(RankMethod::Isr { k: 1.0 }).unwrap(), 2);
    assert_eq!(run(RankMethod::Rbc { persistence: 0.5 }).unwrap(), 2);
    for k in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for m in [RankMethod::Rrf { k }, RankMethod::Isr { k }] {
            match run(m) {
                Err(FuseError::InvalidConfig { parameter, .. }) => assert_eq!(parameter, "k"),
                other => panic!("k = {k}: {other:?}"),
            }
        }
    }
    for persistence in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
        match run(RankMethod::Rbc { persistence }) {
            Err(FuseError::InvalidConfig { parameter, .. }) => assert_eq!(parameter, "persistence"),
            other => panic!("persistence = {persistence}: {other:?}"),
        }
    }
}
