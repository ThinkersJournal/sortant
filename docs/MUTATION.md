# Mutation checks (CONTRACT section 7)

One entry per stage: tool, command, ref, result, and every surviving mutant read.

## Step 4 shared pieces: `error`, `sort`, `order`, `input`, `norm`

`cargo-mutants 27.1.0`, `cargo mutants --file src/sort.rs --file src/order.rs --file src/input.rs --file src/norm.rs
--file src/error.rs --no-shuffle -j2`, at branch `core-shared` (2026-11-19). 84 mutants: **69 caught, 8 unviable,
3 timeouts, 4 missed.**

| Mutant | Verdict | Reading |
|---|---|---|
| `sort.rs` `while width < n` -> `<=` | equivalent | the extra pass has `mid == end == n`, copies the left run unchanged |
| `sort.rs` `while start < n` -> `<=` | equivalent | at `start == n` both runs are empty, nothing is merged |
| `norm.rs` `if s < min` -> `<=` | equivalent | assigns a value equal to the current one |
| `norm.rs` `if s > max` -> `>=` | equivalent | same |
| `sort.rs` `start += 2*width` -> `*=`, `2 * width` -> `2 / width`, `width *= 2` -> `/=` | caught as TIMEOUT | the loop no longer terminates |

No surviving mutant is a real gap. Re-run after any change to these files.

## Stage 1: `fuse` (`src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle -j3`, branch `stage1-methods` (2026-11-21).
First run: 90 mutants, 70 caught, 18 unviable, **2 missed**:

| Mutant | Verdict | Reading |
|---|---|---|
| `Scored::len` -> `1` | real gap | the accessor test only used a one-item list; added a three-item and an empty case |
| `total > 0.0` -> `>= 0.0` in weight normalisation | unreachable | `check_weights` rejects a zero sum; the guard only mattered for "no lists", where the loop is empty. Guard removed |

Re-run after both changes: 87 mutants, **69 caught, 18 unviable, 0 missed**. The unviable ones are mutants that do not
compile (return-type replacements on generic items). The differential tests are part of what kills the arithmetic
mutants (Borda `n - pos`, RRF rank offset); they are not a separate check.

## Stage 2: ISR (`src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle -j3`, branch `wrappers` at `833898a` (2026-11-21):
75 mutants, **61 caught, 14 unviable, 0 missed, 0 timeouts**. The count is lower than Stage 1's 87 and was not
investigated; the zero-missed result stands for the file as it is at this ref. The ISR arithmetic (`k + pos`, `sqrt`,
weight) is killed by the exact-value tests and `isr_agrees`.

## Stage 2: DBSF (`src/norm.rs` `dbsf`, `src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/norm.rs --file src/fuse.rs --no-shuffle -j3`, branch `wrappers`
(2026-11-21). First run: 156 mutants, 115 caught, 38 unviable, **3 missed**: `min_max` `<` -> `<=` and `>` -> `>=`
(equivalent, already read in the step 4 table) and `&&` -> `||` in `dbsf`'s overflow guard (real gap: a finite mean with
an infinite std from overflowing squares; added `dbsf_variance_overflow_with_finite_mean_is_range_overflow`). Re-run on
`src/norm.rs` alone after the fix: 44 mutants, 42 caught, the same 2 equivalents missed, 0 unviable. `fuse.rs` was not
re-run after the fix, which touched only a test.

## Stage 2: Standardized (`src/norm.rs` `standardize`, `src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/norm.rs --file src/fuse.rs --no-shuffle -j3`, branch `wrappers`
(2026-11-21), run before the AdditiveMultiTask test was added (that commit changed only a test and CONTRACT.md):
184 mutants, **144 caught, 38 unviable, 2 missed, 0 timeouts**. The 2 missed are the `min_max` `<` -> `<=` and
`>` -> `>=` mutants, equivalent and already read in the step 4 table. No new gap.

## Stage 2: CombMAX/MIN/MED/ANZ (`src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle -j3`, branch `wrappers` at `2991e87`
(2026-11-21): 154 mutants, **114 caught, 38 unviable, 0 missed, 2 timeouts**. The timeouts are both
`Ranked::contributions` replaced by `Ok(vec![])` / `Ok(vec![vec![]])`; a timeout counts as detected, but I did not
find out why those two hang instead of failing, so the cause is unread.

## Stage 2: RBC (`src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle -j3`, branch `wrappers` at `55593b0`
(2026-11-21): 171 mutants, **132 caught, 39 unviable, 0 missed, 0 timeouts**.

## Stage 2: Condorcet, Copeland, MedianRank (`src/pairwise.rs`, `src/fuse.rs`)

`cargo-mutants 27.1.0`, `cargo mutants --file src/pairwise.rs --file src/fuse.rs --no-shuffle -j3`, branch `wrappers`
at `9f96067` (2026-11-21): 300 mutants, 216 caught, 59 unviable, **5 missed**. Three were equivalent: in
`preference_weights`, `x < y` -> `<=`, `y < x` -> `<=` and the guard `y < x` -> `true`, because two different items in
one list never share a position (duplicates are an error, D10) and `i == j` pairs are skipped. The other two,
`k + 1 < pts.len()` -> `<=` / `k * 1 <`, were unreachable-equal (half the weight cannot be reached at the last
entry because the total is non-zero) but would have indexed past the end if reached, so the code was changed to
`pts.get(k + 1)`. Re-run on `src/pairwise.rs` alone after that change: 93 mutants, 76 caught, 14 unviable, 3 missed (the
three equivalents above). `fuse.rs` was not re-run after the change.

## Re-run on `src/fuse.rs` at 0.2.7 (2026-12-17)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle -j3`, from `origin/main` 58771ef plus docs/CI/lock
changes only (branch `lane/dec17`): 183 mutants, **138 caught, 45 unviable, 0 missed, 0 timeouts**. This is the first
`fuse.rs` run after the DBSF fix and the pairwise `pts.get(k + 1)` change. The two `Ranked::contributions` timeouts
recorded for CombMAX/MIN/MED/ANZ (cause unread) did not recur: in this run both are listed in caught.txt (timeout.txt is empty)
so the earlier timeouts were load-dependent (a loaded box), not a hang in the code; I did not reproduce the old timing to prove that. The ISR count of 75 was not re-investigated here.

## Re-run of all four files at `--jobs 1` (2026-12-18)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --file src/norm.rs --file src/pairwise.rs --file src/error.rs
--no-shuffle --jobs 1`, at `5e54b87` (0.2.10; `src/` is identical at 0.2.11). `CARGO_TARGET_DIR` unset, so the
worktree's own `target/` (one job, nothing shared). 344 mutants: **278 caught, 59 unviable, 5 missed, 2 timeouts**
(a timeout counts as detected). Reason for the run: the earlier runs used `-j2`/`-j3`, and a shared target dir can hide
a miss at higher job counts.

| File | Earlier run (jobs) | Now at jobs 1 |
|---|---|---|
| `fuse.rs` | 138 caught, 45 unviable, 0 missed, 0 timeouts (`-j3`, 2026-12-17) | 137 caught, 45 unviable, 0 missed, 1 timeout |
| `norm.rs` | 42 caught, 2 missed of 44 (`-j3`, 2026-11-21) | 65 caught, 2 missed (67 mutants) |
| `pairwise.rs` | 76 caught, 14 unviable, 3 missed (`-j3`, 2026-11-21) | 76 caught, 14 unviable, 3 missed |
| `error.rs` | 3 timeouts and 4 missed were for the whole step-4 group (`-j2`) | 0 caught, 1 timeout (`FuseError` Display `Ok(Default::default())`) |

No mutant recorded as caught is now missed, so nothing is corrected to missed. The 5 missed are exactly the
equivalents already read: `norm.rs:24` `<` -> `<=` and `norm.rs:27` `>` -> `>=` (`min_max`), and `pairwise.rs:38`
`<` -> `<=`, `pairwise.rs:39` `<` -> `<=` and the match guard `y < x` -> `true` (`preference_weights`). The one
change in the fuse count is `Ranked::as_slice` -> `Vec::leak(Vec::new())`, caught before, now a timeout (still detected;
it is load-dependent like the earlier `contributions` timeouts, not reproduced). The November runs did not record whether
the target dir was shared: target-dir sharing not recorded. The norm and error counts differ from November because those
files and their tests have changed since; the old per-file numbers are not like for like.

## Re-run of `sort.rs`, `order.rs`, `input.rs` at `--jobs 1` (2026-12-19)

`cargo-mutants 27.1.0`, `cargo mutants --file src/<file>.rs --no-shuffle --jobs 1`, one file per run, at `ded9b47`
(0.2.12), `CARGO_TARGET_DIR` unset (the worktree's own `target/`, nothing shared). These three files had no run since the
2026-11-19 `-j2` group run.

| File | Mutants | Caught | Unviable | Missed | Timeouts |
|---|---|---|---|---|---|
| `sort.rs` | 48 | 41 | 1 | 2 | 4 |
| `order.rs` | 9 | 5 | 4 | 0 | 0 |
| `input.rs` | 8 | 5 | 3 | 0 | 0 |

`sort.rs` missed, by name: `sort.rs:22:17` `while width < n` -> `<=` and `sort.rs:24:21` `while start < n` -> `<=`. Both are
the equivalents already read in the step 4 table (the extra pass or iteration merges two empty runs). `sort.rs` timeouts
(detected): `sort.rs:28:21` `l < mid` -> `>` in the merge loop, `sort.rs:49:19` `start += 2 * width` -> `*=`,
`sort.rs:49:24` `2 * width` -> `2 / width`, and `sort.rs:52:15` `width *= 2` -> `/=`; the last three are the ones the
November table lists, and `sort.rs:28:21` is new to the record. Re-run alone on 2026-12-27 (`cargo mutants --file src/sort.rs
--re "sort.rs:28:21: replace < with > "  --jobs 1 --timeout 600`, cargo-mutants 27.1.0, at `da7185d`, `CARGO_TARGET_DIR` unset): the
unmutated baseline took 25 s to build and 10 s to test; the mutant was **caught by a failing test (exit 101) after 1.6 s of
test time**, not by a timeout. The mutant terminates; the earlier run's timeout was a loaded-box artefact (the limit that run used
was not recorded, so the load cause is inferred, not measured). No surviving mutant is a real gap, so no test was added.

## Re-run of `src/fuse.rs` after the eight new wrappers, at `--jobs 1` (2026-12-20)

`cargo-mutants 27.1.0`, `cargo mutants --file src/fuse.rs --no-shuffle --jobs 1`, at `5c8d0d0` (the 0.2.14 `src/`; the
merge `cc0e55f` differs only in version, lock and changelog), `CARGO_TARGET_DIR` unset (the worktree's own `target/`).
215 mutants: **138 caught, 77 unviable, 0 missed, 0 timeouts.** Against the 2026-12-17 run (183 mutants, 138 caught, 45
unviable, 0 missed): the 32 new mutants are all unviable (they sit in the new wrapper bodies, which cargo-mutants
cannot replace with a value that compiles), and the caught count is unchanged. So the wrapper bodies add no mutant
the tests could miss; their behaviour is pinned by `remaining_wrappers_equal_fuse` and their doctests, which a
mutant-free body cannot weaken. The earlier `Ranked::as_slice` timeout seen at `--jobs 1` on 0.2.10 did not recur.
This run came after the 0.2.14 merge, not before it.

## Run of `src/fuse.rs` with the 16 wrappers at `--jobs 1` (2026-12-20)

cargo-mutants 27.1.0, `--jobs 1`, `CARGO_TARGET_DIR` unset, run at head `957347a` of `lane/wrap3`. `src/fuse.rs` is
byte-identical at the head of #24, `7cd200e` (`git diff 957347a 7cd200e -- src/fuse.rs` is empty); a later doc-comment-only change to two `ScoreMethod` lines is the only difference after that. Slot waits: 11322 s
for the mutation slot, 1106 s for the build slot.

| File | Mutants | Caught | Unviable | Missed | Timeouts |
|---|---|---|---|---|---|
| `fuse.rs` | 228 | 139 | 89 | 0 | 0 |

No mutant was missed and none timed out, so no test was added. The 13 mutants beyond the 215 of the eight-wrapper run
are the three parameter wrappers (`isr`, `rbc`, `standardized`); 1 more caught, 12 more unviable.

## Kill tests for the `norm.rs` and `pairwise.rs` survivors, and the `--jobs 1` rerun (2026-12-21)

Tests added at `bf7fa87`. `norm.rs:24` `s < min` -> `<=`: `a_later_negative_zero_does_not_replace_a_positive_zero_minimum`
compares bits of `min_max(&[0.0, -0.0, 1.0])`. `pairwise.rs:38`, `:39` and the guard `y < x` -> `true`:
`equal_positions_prefer_neither` calls `preference_weights` with equal positions, which the public API cannot reach.

Rerun: cargo-mutants 27.1.0, `cargo mutants --file src/norm.rs --file src/pairwise.rs --no-shuffle --jobs 1`, at
`9a50d0a` (the `src/` of #24 apart from `cargo fmt`), `CARGO_TARGET_DIR` unset. Slot waits 21292 s (mutation) and 718 s
(build). **160 mutants: 145 caught, 14 unviable, 1 missed, 0 timeouts.** The one missed mutant is `src/norm.rs:27:14`
`>` -> `>=` in `min_max`. All three `pairwise.rs` survivors and `norm.rs:24` are now caught.

`norm.rs:27` stays an equivalent, reasoned, not proven (the mutant was not hand-applied): the only difference is the zero
sign of `max`, which changes only `range = max - min`, and a zero range cannot reach that line because `max == min`
returns `0.5` first; a non-zero range is the same number either way.

Second run on the same two files, 2026-12-25: `cargo mutants --file src/norm.rs --file src/pairwise.rs --no-shuffle -j2`,
the `src/` at `f3c387d` (the log does not print the commit; the worktree was at `f3c387d` and nothing was pushed after
submit). **160 mutants: 145 caught, 14 unviable, 1 missed**, the same `src/norm.rs:27:14`. Equivalent, reasoned from the
code, not proven by a test: `min_max` takes `f64`, `max` is read only by `max == min` (`0.0` and `-0.0` compare equal) and
by `max - min` as the minuend, so when `max` is a zero and `min` is below it, `0 - min` and `-0 - min` are the same bits,
and when `min` is also a zero the `max == min` branch returns before the subtraction. NaN is excluded by `check_scored`,
and `s > max` and `s >= max` are both false for NaN.

`src/fuse.rs` rerun, 2026-12-26: `cargo mutants --file src/fuse.rs --no-shuffle -j2` at `436c8e2` (the SHA of the worktree when
submitted, saved beside the log; `--list` printed 228 first). **228 mutants: 139 caught, 89 unviable, 0 missed**, the same
counts as the `957347a` run. `src/fuse.rs` changed between the two only in doc comments and doctests.
