// Copyright (c) 2026 Eric Evans. SPDX-License-Identifier: MIT OR Apache-2.0
//! The easyants card (`easyants-card.toml`) shows lines of `examples/fuse_two_lists.rs`. This test turns red when those
//! lines change, so the card cannot drift from the example without someone deciding it should.

use std::fs;

/// The ten lines the card shows (`example_lines = [4, 13]`), as the card promises them.
const SHOWN: &str = "use sortant::fuse::{Ranked, rrf};

fn main() {
    let keyword = Ranked::new(vec![\"doc1\", \"doc2\", \"doc3\"]);
    let dense = Ranked::new(vec![\"doc2\", \"doc4\", \"doc1\"]);
    let fused = rrf(&keyword, &dense).unwrap();
    for (id, score) in fused.items {
        println!(\"{id}: {score:.5}\");
    }
}";

fn field<'a>(card: &'a str, key: &str) -> &'a str {
    let line = card
        .lines()
        .find(|l| l.starts_with(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("card has no `{key}`"));
    line.split_once(" = ").unwrap().1.trim()
}

#[test]
fn the_card_names_this_example_and_this_range() {
    let card = fs::read_to_string("easyants-card.toml").unwrap();
    assert_eq!(field(&card, "name"), "\"SortAnt\"");
    assert_eq!(field(&card, "status"), "\"ready\"");
    assert_eq!(
        field(&card, "example_path"),
        "\"examples/fuse_two_lists.rs\""
    );
    assert_eq!(field(&card, "example_lines"), "[4, 13]");
    assert_eq!(field(&card, "install_snippet"), "\"cargo add sortant\"");
}

#[test]
fn the_lines_the_card_shows_are_the_pinned_text() {
    let card = fs::read_to_string("easyants-card.toml").unwrap();
    assert_eq!(field(&card, "example_lines"), "[4, 13]");
    let source = fs::read_to_string("examples/fuse_two_lists.rs").unwrap();
    let lines: Vec<&str> = source.lines().collect();
    let shown = lines[3..13].join("\n");
    assert_eq!(shown, SHOWN);
    assert_eq!(shown.lines().count(), 10);
}
