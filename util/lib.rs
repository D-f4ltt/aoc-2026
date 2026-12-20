//! The two small helpers every day's `main` uses.

use std::{env, fmt::Display, fs, process};

/// Should this part run? `cargo day 02 1` runs only part 1, `cargo day 02` runs them all.
pub fn wants_part(part: u8) -> bool {
    let Some(text) = env::args().nth(1) else {
        return true;
    };
    let wanted: u8 = text.parse().unwrap_or_else(|_| {
        eprintln!("The part must be a number, not {text}");
        process::exit(2);
    });
    wanted == part
}

/// Prints an answer, and saves it in target/answers/ for `cargo aoc submit`.
pub fn answer(part: u8, value: impl Display) {
    println!("Part {part}: {value}");

    // The program is named after its day: 01, 02, ...
    let program = env::current_exe().unwrap();
    let day = program.file_stem().unwrap().to_str().unwrap();
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/target/answers");
    fs::create_dir_all(folder).unwrap();
    fs::write(format!("{folder}/{day}-{part}.txt"), value.to_string()).unwrap();
}
