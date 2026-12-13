# Advent of Code 2026

My solutions in Rust.

## Setup (once per machine)

On Ubuntu:

```bash
sudo apt update && sudo apt install -y git gh
gh auth login
gh repo clone aoc-2026 ~/aoc-2026
cd ~/aoc-2026
./setup.sh
```

`setup.sh` installs whatever is missing (C linker, Rust), sets up git, and checks
that the project builds.

## Solving a day

1. Save your puzzle input as `inputs/01.txt`.
2. Write the solution in `src/bin/01.rs`.
3. Check it against the puzzle's example: `cargo test --bin 01`
4. Get the answers: `cargo day 01`

Helpers used by more than one day go in `src/lib.rs`.

## Switching machines

```bash
git pull                                      # before you start
git add -A && git commit -m "Day 1" && git push   # when you stop
```

Inputs are not in git, because Advent of Code asks people not to share them.
Save the input again on the other machine. If you ever make this repo public,
take the pasted puzzle examples out of the tests first, history included.

## Days

| Day | Code | Part 1 | Part 2 |
| --- | --- | :-: | :-: |
| [1](https://adventofcode.com/2026/day/1) | [01.rs](src/bin/01.rs) | | |
| [2](https://adventofcode.com/2026/day/2) | [02.rs](src/bin/02.rs) | | |
| [3](https://adventofcode.com/2026/day/3) | [03.rs](src/bin/03.rs) | | |
| [4](https://adventofcode.com/2026/day/4) | [04.rs](src/bin/04.rs) | | |
| [5](https://adventofcode.com/2026/day/5) | [05.rs](src/bin/05.rs) | | |
| [6](https://adventofcode.com/2026/day/6) | [06.rs](src/bin/06.rs) | | |
| [7](https://adventofcode.com/2026/day/7) | [07.rs](src/bin/07.rs) | | |
| [8](https://adventofcode.com/2026/day/8) | [08.rs](src/bin/08.rs) | | |
| [9](https://adventofcode.com/2026/day/9) | [09.rs](src/bin/09.rs) | | |
| [10](https://adventofcode.com/2026/day/10) | [10.rs](src/bin/10.rs) | | |
| [11](https://adventofcode.com/2026/day/11) | [11.rs](src/bin/11.rs) | | |
| [12](https://adventofcode.com/2026/day/12) | [12.rs](src/bin/12.rs) | | |
