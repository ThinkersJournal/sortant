# sortant

Rank fusion: combine several ranked lists into one decision. Published on crates.io; the 0.x versions may still change the API.

**What exists today.** The module `sortant::fuse` holds one entry point, the function `fuse(lists, &method, &Options)`, over ranked or scored lists, with
typed errors, f64 arithmetic that is bit-identical across platforms, a total tie-break order, no dependencies and no
`unsafe`. Rank methods: RRF, ISR, RBC, Borda, Condorcet, Copeland, median rank. Score methods: weighted, CombSUM, CombMNZ,
CombMAX/MIN/MED/ANZ, DBSF, standardised. Two-list wrappers `rrf`, `borda`, `weighted`, `combsum`, `combmnz`, `condorcet`, `copeland`, `median_rank`, `dbsf`, `combmax`, `combmin`, `combmed`, `combanz`, `isr` (`k = 1`), `rbc` (persistence 0.8) and `standardized` (clip -3 to 3); for another constant use `fuse` with `RankMethod::Isr { k }` (`k: f64`, as in `Rrf { k: 60.0 }`), `RankMethod::Rbc { persistence }` (`persistence: f64`) or `ScoreMethod::Standardized { clip_min, clip_max }`. The wrappers take their lists by reference and do not consume them. Each takes `&Ranked<Id>, &Ranked<Id>` (rank methods) or `&Scored<Id>, &Scored<Id>` (score methods), in list order, and returns `Result<Fused<Id>, FuseError>`. `Ranked` and `Scored` implement `Clone`, `Debug` and `PartialEq`. `persistence` must lie strictly between 0 and 1, and `clip_min` and `clip_max` are finite z-score limits with `clip_min <= clip_max` (for example `-2.0` and `2.0`). Ids can be any type that is `Clone + Eq + Hash`, such as `&str` or `String` (owned `String` ids go in as `Scored::new(vec![("a".to_string(), 1.0)])`), and `fused.items` returns them as given. Every method is
tested against rankops 0.5.1 where its behaviour is correct. rankops is the parity-test oracle (pinned `=0.5.1`), a
dev-dependency only, never a runtime dependency. The decisions are in
`docs/CONTRACT.md`; remaining work is in `ROADMAP.md`. The code began as a fork of rankops 0.3.0 and was rewritten method by
method; the old f32 API is gone.

**Quick start.** Two ranked lists, three lines (`examples/fuse_two_lists.rs`):

```rust
use sortant::fuse::{Ranked, rrf};

let keyword = Ranked::new(vec!["doc1", "doc2", "doc3"]);
let dense = Ranked::new(vec!["doc2", "doc4", "doc1"]);
let fused = rrf(&keyword, &dense).unwrap(); // fused.items: (id, score), best first
```

`rrf` is reciprocal rank fusion with `k = 60`. For more than two lists, weights, a veto, a cut-off or other methods, use
`fuse(&lists, &method, &options)` (`examples/fuse_options.rs`, run with `cargo run --example fuse_options`):

```rust
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

let lists = [
    Ranked::new(vec!["a", "b", "c"]),
    Ranked::new(vec!["b", "a", "d"]),
    Ranked::new(vec!["c", "a", "e"]),
];
// One weight per list, in list order (a wrong count is an error); a vetoed id is dropped from the output.
let options = Options::new().weights(vec![2.0, 1.0, 1.0]).veto(["b"]);
let fused = fuse(&lists, &RankMethod::Rrf { k: 60.0 }, &options).unwrap();
```

Scored lists (BM25 next to cosine, say) go through the same entry point. `Scored::new(vec![(id, f64)])` builds a list; the
`ScoreMethod` variant names the normaliser, there is no separate argument: `Weighted`, `CombSum` and `CombMnz` min-max each list,
`Dbsf` uses mean and standard deviation, `Standardized { clip_min, clip_max }` uses clamped z-scores, and `CombMax`, `CombMin`,
`CombMed`, `CombAnz` combine raw scores. Everything is in `sortant::fuse`.

To use a scored list where ranks are wanted (a rank method), `Scored::into_ranked()` takes the list by value and returns `Result<Ranked<Id>, FuseError>`: it
checks the list the way `fuse` does (a NaN or infinite score is `NonFiniteScore`, a repeated id is `DuplicateId`, both with list
index 0) and orders the ids by score, highest first, equal scores in input order.

```rust
use sortant::fuse::Scored;

let ranked = Scored::new(vec![("a", 1.0), ("b", 3.0), ("c", 1.0), ("d", 2.0)]).into_ranked().unwrap();
assert_eq!(ranked.as_slice(), ["b", "d", "a", "c"]);
```

```rust
use sortant::fuse::{Options, ScoreMethod, Scored, fuse};

let bm25 = Scored::new(vec![("a", 12.0), ("b", 7.5), ("c", 1.0)]);
let cosine = Scored::new(vec![("b", 0.9), ("c", 0.4)]);
let options = Options::new().weights(vec![2.0, 1.0]);
let fused = fuse(&[bm25, cosine], &ScoreMethod::CombSum, &options).unwrap();
assert_eq!(fused.items.len(), 3);
```

`top_k(3)` takes a `usize`; `veto` and `force` take any iterator of ids of the same type as the lists' ids (an array, a `Vec`); `weights` takes a `Vec<f64>`, and a weight of `0.0` on one list is valid (that list adds nothing, and an id found only in such a list still appears in `items` with score 0; only all weights zero is an error). Errors are the typed `FuseError`, imported as `sortant::error::FuseError` (not from `sortant::fuse`); it is `#[non_exhaustive]`, so a `match` on it needs a wildcard arm (it implements `Debug` and `Display`; variants such as `LengthMismatch`, `NonFiniteScore`,
`DuplicateId`, `InvalidWeights`, `InvalidConfig`, `RangeOverflow`); a `weights` list of the wrong length is `LengthMismatch { expected, got }`, shown as `expected length 2, got 1`. A non-finite score is shown as `score 1 of list 0 is NaN or infinite` and a repeated id as `item 1 of list 0 repeats an id already in that list` (`index` and `list` as in the variant). Weights that are all zero are shown as `all weights are zero`, and an `InvalidConfig` value prints as Rust prints an `f64` (`1.5` as `1.5`, `1.0` as `1`). `Fused` implements `Clone`, `Debug` and `PartialEq`. A configuration value out of range is `InvalidConfig { parameter, value }` (`parameter` is a `&'static str` such as `"persistence"`, `value` the `f64` refused), shown as ``configuration `persistence` = 1 is out of range``. `k` of `Rrf` and `Isr` must be finite and greater than 0 (`parameter` is `"k"`), and `persistence` of `Rbc` must lie strictly between 0 and 1. Min-max
normalisation maps each list's lowest score to 0 and highest to 1, so the lowest item of a list adds 0 from it (a list whose
scores are all equal normalises to 0.5).

```rust
use sortant::fuse::{Options, ScoreMethod, Scored, fuse};

let lists = [
    Scored::new(vec![("a", 10.0), ("b", 6.0), ("c", 2.0)]),
    Scored::new(vec![("b", 0.9), ("c", 0.5), ("d", 0.1)]),
];
let all = fuse(&lists, &ScoreMethod::Dbsf, &Options::new()).unwrap();
let vetoed = fuse(&lists, &ScoreMethod::Dbsf, &Options::new().veto(["a"])).unwrap();
// The vetoed id is only dropped: every other score is unchanged.
let without_a: Vec<_> = all.items.iter().filter(|(id, _)| *id != "a").cloned().collect();
assert_eq!(vetoed.items, without_a);

// A zero weight is valid: that list adds nothing.
let zero = fuse(&lists, &ScoreMethod::CombSum, &Options::new().weights(vec![1.0, 0.0])).unwrap();
let first_only = fuse(&lists[..1], &ScoreMethod::CombSum, &Options::new()).unwrap();
assert_eq!(zero.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["a", "b", "c", "d"]);
assert_eq!(&zero.items[..3], &first_only.items[..]);
```

The result is `Fused { items, conflicts }`, both public fields: `items` is `(id, score)`, best first, except that forced ids
(`force`) come before all others, ordered among themselves by score; `veto` removes ids after every score is computed, so a vetoed id still counts in the other ids' normalisation and the remaining scores are the ones the unvetoed run gives; `top_k` then cuts the list, so forced ids
use up slots; `top_k(0)` is not an error, it returns `Ok` with no `items`. `conflicts` holds the ids named in both `veto` and `force` that appear in at least one list (an id in no list is never reported), whatever `top_k` is; those ids are vetoed, so they are not in `items`. A forced id keeps its own
fused score, so scores need not fall steadily down `items`. For the summing methods (RRF, ISR, RBC, Borda, Weighted, CombSUM, DBSF, standardised) an id missing from a list contributes 0 from it; CombMAX, CombMIN, CombMED and CombANZ look only at the lists that contain the id (a CombMIN score is the smallest of those lists' weighted scores, never 0 because of a missing list). An empty list is valid and contributes nothing (an empty list among others changes no score; with no lists, or only empty ones, `items` is empty). A `force` id that is in none of the lists adds nothing to `items` (it is not an error, and `conflicts` stays empty). Method variants without parameters are unit variants
(`RankMethod::Borda`, `ScoreMethod::Dbsf`); only some, such as `RankMethod::Rrf { k }`, carry fields.

An id named in both `veto` and `force` is vetoed, and reported in `conflicts`:

```rust
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

let lists = [Ranked::new(vec!["a", "b"]), Ranked::new(vec!["b", "c"])];
let options = Options::new().veto(["b"]).force(["b"]);
let fused = fuse(&lists, &RankMethod::Rrf { k: 60.0 }, &options).unwrap();
assert_eq!(fused.conflicts, ["b"]);
assert!(fused.items.iter().all(|(id, _)| *id != "b"));
```

Rank methods (`RankMethod`) take `Ranked` lists; score methods (`ScoreMethod`) take `Scored` lists of `(id, f64)` and normalise
different scales. `Options` setters: `weights`, `veto`, `force`, `top_k`, `tie_break_ranker`, `tie_break_by`. Items with equal fused scores keep the order in which they first appear in the input lists unless you set a tie-break:
`tie_break_by` takes a closure `Fn(&Id, &Id) -> std::cmp::Ordering + 'static` (`Less` puts the first argument first; with `&str` ids annotate the parameters: `|x: &&str, y: &&str| x.cmp(y)`), and
`tie_break_ranker(&ranked)` takes a `Ranked` list and orders tied items by their position in it (ids it lacks come last). Only one tie-break is active: the setter called last replaces the earlier one. Errors:
`NonFiniteScore { list, index }` is a NaN or infinite score, `DuplicateId { list, index }` an id repeated inside one list (`index` is the position of the second occurrence),
`InvalidWeights(WeightProblem)` a negative, non-finite or all-zero `weights` (`WeightProblem::Negative { index }`, `NotFinite { index }`, `ZeroSum`), `LengthMismatch { expected, got }` a
`weights` list that does not match the number of lists, `InvalidConfig { parameter, value }` a method parameter out of
range, and `RangeOverflow { list }` a list whose highest minus lowest score overflows during min-max normalisation (for example `1e308` and `-1e308` under CombSUM). `list` and `index` are `usize` and count from 0; `parameter` is a `&'static str` and `value` an `f64`. `Standardized` with `clip_min > clip_max` is `InvalidConfig { parameter: "clip_min", value: <the clip_min given> }`; a non-finite clip is `InvalidConfig` with that clip's own name. `weights` multiply each list's scores before the method combines them: the min-max normalised scores for most methods, the raw scores for CombMAX, CombMIN, CombMED and CombANZ (Weighted rescales the weights to sum to 1; the others use them as given). `WeightProblem` is imported as `sortant::error::WeightProblem` and is `#[non_exhaustive]` like `FuseError`; `Fused<Id>` (the result type) is in `sortant::fuse`. `Options<Id>` is generic over the id type, the same as `Ranked<Id>`; an exact tie is easy to make with a cyclic rotation such as `[a,b,c]`, `[b,c,a]`, `[c,a,b]` under RRF. Ids need only be
`Clone + Eq + Hash`; bad input is a typed `FuseError`, never a panic. Full API: `cargo doc --open`.

**Signature.** `fuse(lists: &[L], method: &M, options: &Options<Id>) -> Result<Fused<Id>, FuseError>`, where `L` is `Ranked<Id>` with `M = RankMethod`, or `Scored<Id>` with `M = ScoreMethod`; `Fused<Id>` has `items: Vec<(Id, f64)>` and `conflicts: Vec<Id>`. One call takes one kind of list, so a helper over both kinds is two functions (or a generic over `Source<Id>`).

**Import paths.** `sortant::fuse`: `fuse`, the two-list wrappers, `Ranked`, `Scored`, `Options`, `RankMethod`, `ScoreMethod`, `Fused`, `Source`.
`sortant::error`: `FuseError`, `WeightProblem`. (`sortant::norm`, `sortant::order`, `sortant::sort` and `sortant::input` hold helpers.)

A helper that works for both list kinds names the bound `L: Source<Id, Method = M>` (`Source` is in `sortant::fuse`):

```rust
use sortant::error::FuseError;
use sortant::fuse::{Fused, Options, RankMethod, Ranked, ScoreMethod, Scored, Source, fuse};
use std::hash::Hash;

fn run<Id, L, M>(lists: &[L], method: &M, options: &Options<Id>) -> Result<Fused<Id>, FuseError>
where
    Id: Clone + Eq + Hash,
    L: Source<Id, Method = M>,
{
    fuse(lists, method, options)
}

let ranked = [Ranked::new(vec!["a".to_string(), "b".to_string()])];
assert_eq!(run(&ranked, &RankMethod::Borda, &Options::new()).unwrap().items.len(), 2);
let scored = [Scored::new(vec![("a".to_string(), 1.0), ("b".to_string(), 2.0)])];
assert_eq!(run(&scored, &ScoreMethod::CombSum, &Options::new()).unwrap().items.len(), 2);
```

Definitions behind the numbers (`pos` counts from 0, `rank` from 1; every contribution is multiplied by the list's weight):
RRF adds `1 / (k + rank)`; ISR adds `1 / sqrt(k + pos)`; RBC adds `(1 - p) * p^pos`; Borda adds `n - pos` for a list of `n` items;
DBSF turns each list into `z = (s - mean) / std` (population standard deviation) clamped to `[-3, 3]`, then `z / 6 + 0.5`
(a list with `std <= 1e-9` gives 0.5); CombMED is the median of the id's scores over the lists that contain it (for two
values, their mean); CombANZ is the mean of the id's non-zero scores over the lists that contain it (all zero gives 0).
Standardised does the same z-scores clamped to `[clip_min, clip_max]` and adds them as they are, with no `z / 6 + 0.5` and an absent id adding 0 (a list with `std <= 1e-9` gives 0 for every id).
For the pairwise rank methods, one list prefers the id with the better position, and an id present in a list beats one absent from it, a list holding neither id prefers neither; an id beats another when the lists preferring it carry more than half the total weight of all the lists. Condorcet's score is the number of other ids the id beats; Copeland's is its wins minus its losses (a pair with equal weight on both sides counts for neither); MedianRank's is `1 / (1 + median)` of the id's 0-based positions, where a list without the id counts as position `longest list length + 1` (the longest of all the input lists). The median is weighted: sort the id's positions, take the first position where the cumulative list weight reaches half the total, and if it reaches exactly half, the midpoint of that position and the next one (so it can be fractional); equal positions from different lists add their weights.

```rust
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

// Hand-checked on [m, n, o] and [n, o, p]. n beats o and p in both lists that hold them, but against m the lists split 1 to 1
// (list 1 prefers m, list 2 prefers n because m is absent there), which is not more than half; so n beats 2 ids. o beats only p,
// and m beats nobody (against p the lists split 1 to 1 as well). Copeland: n wins against o and p and ties m (+2); o beats p,
// loses to n and ties m (0); m ties all three (0); p loses to n and o and ties m (-2).
let lists = [Ranked::new(vec!["m", "n", "o"]), Ranked::new(vec!["n", "o", "p"])];
let condorcet = fuse(&lists, &RankMethod::Condorcet, &Options::new()).unwrap().items;
assert_eq!(condorcet, [("n", 2.0), ("o", 1.0), ("m", 0.0), ("p", 0.0)]);
let copeland = fuse(&lists, &RankMethod::Copeland, &Options::new()).unwrap().items;
assert_eq!(copeland, [("n", 2.0), ("m", 0.0), ("o", 0.0), ("p", -2.0)]);

// MedianRank with weights [1, 2, 1] on [1, 2, 3, 4], [2, 4, 1] and [4, 3, 2]; a list without the id counts as position 5 (4 + 1).
// Hand-checked: id 2 has positions 1 (weight 1), 0 (weight 2), 2 (weight 1), sorted 0, 1, 2; the cumulative weight is 2 after
// position 0, exactly half of 4, so the median is the midpoint of 0 and 1, 0.5, and the score is 1 / 1.5. Id 3 has positions
// 2, 5 (absent, weight 2) and 1, sorted 1, 2, 5; the cumulative weight is exactly half at 2, so the median is (2 + 5) / 2 = 3.5
// and the score is 1 / 4.5. Id 4 (positions 3, 1, 0) has median 1, id 1 (positions 0, 2, 5) has median 2.
let ranked = [Ranked::new(vec![1u32, 2, 3, 4]), Ranked::new(vec![2, 4, 1]), Ranked::new(vec![4, 3, 2])];
let median = fuse(&ranked, &RankMethod::MedianRank, &Options::new().weights(vec![1.0, 2.0, 1.0])).unwrap().items;
assert_eq!(median, [(2, 0.6666666666666666), (4, 0.5), (1, 0.3333333333333333), (3, 0.2222222222222222)]);
```

What each score method returns, as exact values. List A is `a: 10, b: 4, c: 1`, list B is `b: 0.8, c: 0.2, d: 0.5`, weights `[2.0, 0.5]`
(`id` is missing from a list: CombMAX/MIN/MED/ANZ use only the lists that contain it; CombMNZ is the sum of the min-max
normalised, weighted scores times the number of lists that contain the id; with no `weights` every list has weight 1):

```rust
use sortant::fuse::{Options, RankMethod, Ranked, ScoreMethod, Scored, fuse};

fn scores(method: ScoreMethod) -> Vec<(&'static str, f64)> {
    let lists = [
        Scored::new(vec![("a", 10.0), ("b", 4.0), ("c", 1.0)]),
        Scored::new(vec![("b", 0.8), ("c", 0.2), ("d", 0.5)]),
    ];
    fuse(&lists, &method, &Options::new().weights(vec![2.0, 0.5])).unwrap().items
}

// Hand-checked against the definitions (exact fractions, then rounded to f64): CombMNZ b = (2 * 3/9 + 0.5 * 1) * 2 = 2.3333...,
// CombMNZ d = (0.5 * 0.5) * 1 = 0.25, CombMAX a = 2 * 10 = 20, CombMIN b = min(2 * 4, 0.5 * 0.8) = 0.4. The printed
// digits differ from the exact fractions by at most 1 ulp (b: ...333 vs ...335, d: 0.24999999999999994 vs 0.25) because the
// operations run in one fixed order, the same on every platform.
assert_eq!(scores(ScoreMethod::CombMax), [("a", 20.0), ("b", 8.0), ("c", 2.0), ("d", 0.25)]);
assert_eq!(scores(ScoreMethod::CombMin), [("a", 20.0), ("b", 0.4), ("d", 0.25), ("c", 0.1)]);
assert_eq!(scores(ScoreMethod::CombMed), [("a", 20.0), ("b", 4.2), ("c", 1.05), ("d", 0.25)]);
assert_eq!(scores(ScoreMethod::CombAnz), [("a", 20.0), ("b", 4.2), ("c", 1.05), ("d", 0.25)]);
assert_eq!(
    scores(ScoreMethod::CombMnz),
    [("b", 2.333333333333333), ("a", 2.0), ("d", 0.24999999999999994), ("c", 0.0)]
);
assert_eq!(
    scores(ScoreMethod::CombSum),
    [("a", 2.0), ("b", 1.1666666666666665), ("d", 0.24999999999999994), ("c", 0.0)]
);
assert_eq!(
    scores(ScoreMethod::Weighted),
    [("a", 0.8), ("b", 0.4666666666666667), ("d", 0.09999999999999998), ("c", 0.0)]
);

// DBSF, no weights. Hand-checked: list A has mean 5 and population std sqrt(14) (deviations 5, -1, -4; variance 42/3),
// so a = 0.5 + 5/(6 * sqrt(14)) = 0.7227177...; list B has mean 0.5 and std sqrt(0.06) = 0.2449490 (deviations 0.3, -0.3, 0),
// so its b is 0.5 + 0.3/(6 * 0.244949) = 0.7041241 and its d is 0.5. The id b is in both lists:
// b = (0.5 - 1/(6 * sqrt(14))) + 0.7041241 = 0.4554565 + 0.7041241 = 1.1595806 (the printed digits agree to 7 places;
// the rest depends on the fixed operation order). c = 0.3218258 + 0.2958759 = 0.6177017.
let dbsf_lists = [
    Scored::new(vec![("a", 10.0), ("b", 4.0), ("c", 1.0)]),
    Scored::new(vec![("b", 0.8), ("c", 0.2), ("d", 0.5)]),
];
let dbsf = fuse(&dbsf_lists, &ScoreMethod::Dbsf, &Options::new()).unwrap().items;
assert_eq!(
    dbsf,
    [("b", 1.1595806049131943), ("a", 0.722717701593687), ("c", 0.617701693493119), ("d", 0.5)]
);

// CombANZ skips zero scores: z is 0 in list A and 0.3 in list B, so its score is 0.3 (not 0.15).
let anz = fuse(
    &[
        Scored::new(vec![("x", 6.0), ("y", 3.0), ("z", 0.0)]),
        Scored::new(vec![("y", 0.9), ("z", 0.3), ("w", 0.6)]),
    ],
    &ScoreMethod::CombAnz,
    &Options::new(),
)
.unwrap()
.items;
assert_eq!(anz.last(), Some(&("z", 0.3)));

// Rank methods on [a, b, c] and [b, c, d], no weights.
let ranked = [Ranked::new(vec!["a", "b", "c"]), Ranked::new(vec!["b", "c", "d"])];
// Hand-checked: RRF b = 1/(60+2) + 1/(60+1) = 0.0325224748810153, c = 1/63 + 1/62 = 0.0320020481310804, a = 1/61, d = 1/63;
// Borda gives `n - position` per list (n = 3): a = 3, b = 2 + 3 = 5, c = 1 + 2 = 3, d = 0 + 1 = 1.
let rrf = fuse(&ranked, &RankMethod::Rrf { k: 60.0 }, &Options::new()).unwrap().items;
assert_eq!(
    rrf,
    [
        ("b", 0.03252247488101534),
        ("c", 0.03200204813108039),
        ("a", 0.01639344262295082),
        ("d", 0.015873015873015872),
    ]
);
let borda = fuse(&ranked, &RankMethod::Borda, &Options::new()).unwrap().items;
assert_eq!(borda, [("b", 5.0), ("a", 3.0), ("c", 3.0), ("d", 1.0)]);
```

Breaking a tie on equal fused scores. Three lists in a cyclic rotation give `a`, `b` and `c` exactly equal scores; without a
tie-break they keep first-appearance order (`c`, `a`, `b`):

```rust
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

let lists = [
    Ranked::new(vec!["c", "a", "b"]),
    Ranked::new(vec!["a", "b", "c"]),
    Ranked::new(vec!["b", "c", "a"]),
];
let method = RankMethod::Rrf { k: 60.0 };

let plain = fuse(&lists, &method, &Options::new()).unwrap();
assert_eq!(plain.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["c", "a", "b"]);

// With `&str` ids the closure parameters are `&&str`: annotate them.
let by_id = Options::new().tie_break_by(|x: &&str, y: &&str| x.cmp(y));
let sorted = fuse(&lists, &method, &by_id).unwrap();
assert_eq!(sorted.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["a", "b", "c"]);

// A ranker orders tied items by its own order; ids it lacks come last.
let ranker = Ranked::new(vec!["b", "a"]);
let by_ranker = Options::new().tie_break_ranker(&ranker);
let ranked = fuse(&lists, &method, &by_ranker).unwrap();
assert_eq!(ranked.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["b", "a", "c"]);

// Only the setter called last applies.
let ranker_then_by = Options::new().tie_break_ranker(&ranker).tie_break_by(|x: &&str, y: &&str| x.cmp(y));
let first = fuse(&lists, &method, &ranker_then_by).unwrap();
assert_eq!(first.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["a", "b", "c"]);
let by_then_ranker = Options::new().tie_break_by(|x: &&str, y: &&str| x.cmp(y)).tie_break_ranker(&ranker);
let second = fuse(&lists, &method, &by_then_ranker).unwrap();
assert_eq!(second.items.iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["b", "a", "c"]);
```

Without the annotations the closure does not compile, because the id type is not known when the closure is checked:

```rust,compile_fail
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

let lists = [Ranked::new(vec!["a", "b"])];
let options = Options::new().tie_break_by(|x, y| x.cmp(y));
let _ = fuse(&lists, &RankMethod::Borda, &options);
```

Handling errors: match the variants you care about, and keep a catch-all arm (`FuseError` and `WeightProblem` are `#[non_exhaustive]`):

```rust
use sortant::error::{FuseError, WeightProblem};
use sortant::fuse::{Options, RankMethod, Ranked, fuse};

let lists = [Ranked::new(vec!["a", "b"])];
let options = Options::new().weights(vec![-1.0]);
match fuse(&lists, &RankMethod::Borda, &options) {
    Err(FuseError::InvalidWeights(WeightProblem::Negative { index })) => assert_eq!(index, 0),
    Err(FuseError::InvalidWeights(_)) => unreachable!("the weight is negative"),
    other => panic!("unexpected: {other:?}"),
}
```

**Dependency.** `cargo add sortant`, or in `Cargo.toml`:

```toml
sortant = "0.2"
```

Minimum Rust version 1.89 (library and tests). The crate has no dependencies.

**Origin and credit.** See `NOTICE` and `PROVENANCE.md` for the pinned upstream, the per-file derivation table and
what was changed.

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT licence (`LICENSE-MIT`), at your
option.
