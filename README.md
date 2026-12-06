# Advent of Code

My solutions to [Advent of Code](https://adventofcode.com/) puzzles, written in Rust.

## About Advent of Code

Advent of Code is a yearly Advent calendar of small programming puzzles, created by Eric Wastl.
Every December a new puzzle unlocks each day. Each puzzle has two parts, and the second part
unlocks after you solve the first. Each solved part earns one ⭐. You can solve the puzzles
in any programming language.

## Progress

| Year | Stars |
|------|-------|
| [2020](#2020) | ⭐ 2 |
|------|-------|
| [2022](#2022) | ⭐ 2 |
|------|-------|
| [2026](#2026) | ⭐ 5 |

### 2020

| Day | Part 1 | Part 2 | Solution |
|-----|:------:|:------:|----------|
| 01 | ⭐ | ⭐ | [day_01](2020/day_01/src/main.rs) |

### 2022

| Day | Part 1 | Part 2 | Solution |
|-----|:------:|:------:|----------|
| 01 | ⭐ | ⭐ | [day_01](2022/day_01/src/main.rs) |

### 2026

| Day | Part 1 | Part 2 | Solution |
|-----|:------:|:------:|----------|
| 01 | ⭐ | ⭐ | [day_01](2026/day_01/src/main.rs) |
| 02 | ⭐ | ⭐ | [day_02](2026/day_02/src/main.rs) |


| 05 | ⭐ |   | [day_02](2026/day_02/src/main.rs) |

## Repository layout

```text
<year>/day_<NN>/          # one Cargo project per day
  src/main.rs             # solution
  src/files/input.txt     # puzzle input (git-ignored, not published)
```

## Running a solution

```sh
cd 2026/day_01
cargo run --release
```

Put your own puzzle input in `src/files/input.txt` first. Inputs are not committed,
because Advent of Code asks people not to share them.
