// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! Force and veto ids, see a conflict reported, and fuse by pairwise majority (Condorcet).

use sortant::fuse::{Options, RankMethod, Ranked, condorcet, fuse};

fn main() {
    let lists = [
        Ranked::new(vec!["a", "b", "c", "d"]),
        Ranked::new(vec!["b", "c", "a", "e"]),
    ];

    // "e" is forced to the front, "d" is vetoed, and "c" is in both sets: veto beats force and "c" is reported.
    let options = Options::new().force(["e", "c"]).veto(["d", "c"]);
    let fused = fuse(&lists, &RankMethod::Rrf { k: 60.0 }, &options).unwrap();
    println!(
        "items: {:?}",
        fused.items.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    );
    println!("conflicts: {:?}", fused.conflicts);

    // Condorcet: an id ranks higher the more other ids it beats in a majority of the lists.
    let fused = condorcet(&lists[0], &lists[1]).unwrap();
    for (id, score) in &fused.items {
        println!("{id}: {score}");
    }
}
