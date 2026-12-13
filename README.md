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

1. Save your puzzle input as `src/bin/01/input.txt`.
2. Write the solution in `src/bin/01/main.rs`.
3. Run it: `cargo day 01`

## Switching machines

```bash
git pull                                      # before you start
git add -A && git commit -m "Day 1" && git push   # when you stop
```

Inputs are not in git, because Advent of Code asks people not to share them.
Save the input again on the other machine.

## Days

| Day | Code | Part 1 | Part 2 |
| --- | --- | :-: | :-: |
| [1](https://adventofcode.com/2026/day/1) | [01/main.rs](src/bin/01/main.rs) | | |
| [2](https://adventofcode.com/2026/day/2) | [02/main.rs](src/bin/02/main.rs) | | |
| [3](https://adventofcode.com/2026/day/3) | [03/main.rs](src/bin/03/main.rs) | | |
| [4](https://adventofcode.com/2026/day/4) | [04/main.rs](src/bin/04/main.rs) | | |
| [5](https://adventofcode.com/2026/day/5) | [05/main.rs](src/bin/05/main.rs) | | |
| [6](https://adventofcode.com/2026/day/6) | [06/main.rs](src/bin/06/main.rs) | | |
| [7](https://adventofcode.com/2026/day/7) | [07/main.rs](src/bin/07/main.rs) | | |
| [8](https://adventofcode.com/2026/day/8) | [08/main.rs](src/bin/08/main.rs) | | |
| [9](https://adventofcode.com/2026/day/9) | [09/main.rs](src/bin/09/main.rs) | | |
| [10](https://adventofcode.com/2026/day/10) | [10/main.rs](src/bin/10/main.rs) | | |
| [11](https://adventofcode.com/2026/day/11) | [11/main.rs](src/bin/11/main.rs) | | |
| [12](https://adventofcode.com/2026/day/12) | [12/main.rs](src/bin/12/main.rs) | | |
