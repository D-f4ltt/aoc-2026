//! Code shared by every day. Put reusable helpers (grids, parsing, ...) here
//! and call them from a day as `aoc::my_helper(...)`.

use std::{fmt::Display, fs, process, time::Instant};

/// Reads `inputs/<day>.txt`, runs both parts on it and prints answers and timings.
pub fn run<A: Display, B: Display>(
    day: u8,
    part1: impl Fn(&str) -> Option<A>,
    part2: impl Fn(&str) -> Option<B>,
) {
    let path = format!("{}/inputs/{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    let input = fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("Can't read {path}: {err}");
        eprintln!("Save your input there from https://adventofcode.com/2026/day/{day}/input");
        process::exit(1);
    });
    let input = input.trim_end_matches(['\r', '\n']);

    solve(1, input, part1);
    solve(2, input, part2);
}

fn solve<T: Display>(part: u8, input: &str, f: impl Fn(&str) -> Option<T>) {
    let start = Instant::now();
    let answer = f(input);
    let elapsed = start.elapsed();
    match answer {
        Some(answer) => println!("Part {part}: {answer}  ({elapsed:.1?})"),
        None => println!("Part {part}: not solved yet"),
    }
}
