# Advent of Code 2026 - Learning Rust (on Arch, btw)

![Advent of Code](https://img.shields.io/badge/Advent%20of%20Code-2026-009900?style=flat-square&logo=adventofcode&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)
![Arch Linux](https://img.shields.io/badge/Arch%20Linux-1793D1?style=flat-square&logo=archlinux&logoColor=white)

These are my first real steps in Rust. Everyone needs a challenge, right?

Expect some weird, non-idiomatic implementations along the way. The main focus here is raw execution speed for **Advent of Tryhard**, so clean code might occasionally lose out to shaving off a few microseconds.

## Workflow

For each puzzle, I usually prototype the algorithm in JavaScript in the Browser Console at Advent of Code first to get a working solution quickly. Once that's done, I port the logic over to Rust and focus on optimizing the data structures, loops, and overall runtime.

## Progress & Benchmarks

| Day | Puzzle | Part 1 | Part 2 | Runtime |
| :---: | :--- | :---: | :---: | :---: |
| 01 | [Day 1](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ | 54.555µs |
| 02 | [Day 2](https://adventofcode.com/2026/day/2) | ☆ | ☆ | - |
| 03 | [Day 3](https://adventofcode.com/2026/day/3) | ☆ | ☆ | - |

## Usage

Run a specific day using the helper script:

```bash
./run.sh <day>
```

## Disclaimer on the use of AI Tooling

Some helper utilities (timing.rs and run.sh) were written with AI assistance. No AI was or will be used for solving or optimizing the actual puzzles.