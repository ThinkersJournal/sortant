// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences the census (docs/README-CENSUS.md) found with no assertion behind them.

use sortant::error::FuseError;
use sortant::fuse::{Options, RankMethod, Ranked, Scored, fuse};
use std::fs;

fn lists() -> [Ranked<&'static str>; 2] {
    [
        Ranked::new(vec!["a", "b", "c"]),
        Ranked::new(vec!["c", "a"]),
    ]
}

fn ids(items: &[(&'static str, f64)]) -> Vec<&'static str> {
    items.iter().map(|(id, _)| *id).collect()
}

#[test]
fn veto_and_force_take_a_vec_as_well_as_an_array() {
    let plain = fuse(&lists(), &RankMethod::Borda, &Options::new()).unwrap();
    assert_eq!(ids(&plain.items), ["a", "c", "b"]);
    let options = Options::new().veto(vec!["a"]).force(vec!["b"]);
    let fused = fuse(&lists(), &RankMethod::Borda, &options).unwrap();
    assert_eq!(ids(&fused.items), ["b", "c"]);
    assert!(fused.conflicts.is_empty());
}

#[test]
fn a_force_id_in_no_list_adds_nothing_and_reports_no_conflict() {
    let options = Options::new().force(["zzz"]);
    let fused = fuse(&lists(), &RankMethod::Borda, &options).unwrap();
    assert_eq!(ids(&fused.items), ["a", "c", "b"]);
    assert!(fused.conflicts.is_empty());
}

#[test]
fn an_infinite_score_through_into_ranked_is_non_finite() {
    for bad in [f64::INFINITY, f64::NEG_INFINITY] {
        let err = Scored::new(vec![("a", 1.0), ("b", bad)])
            .into_ranked()
            .unwrap_err();
        assert_eq!(err, FuseError::NonFiniteScore { list: 0, index: 1 });
    }
}

/// The part of `Cargo.toml` between `[header]` and the next table header.
fn table(manifest: &str, header: &str) -> String {
    let mut inside = false;
    let mut out = String::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.trim() == header;
        } else if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[test]
fn the_manifest_matches_the_readme_dependency_and_version_sentences() {
    let manifest = fs::read_to_string("Cargo.toml").unwrap();
    // Control: the helper finds a table that is known to have content.
    assert!(table(&manifest, "[lints.rust]").contains("unsafe_code"));
    // "The crate has no dependencies."
    assert_eq!(table(&manifest, "[dependencies]").trim(), "");
    // "pinned =0.5.1, a dev-dependency only".
    let dev = table(&manifest, "[dev-dependencies]");
    assert!(dev.contains("rankops = \"=0.5.1\""));
    // "Minimum Rust version 1.89" and `sortant = "0.2"`.
    assert!(manifest.contains("rust-version = \"1.89\""));
    assert!(manifest.contains("\nversion = \"0.2."));
}
