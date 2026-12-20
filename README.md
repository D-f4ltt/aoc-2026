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

Run these from the repo folder:

1. `cargo aoc update 2` downloads the puzzle to `calendar/02/challenge.md`, and your
   input to `calendar/02/input.txt` if it isn't there yet.
2. Fill in `part1` in `calendar/02/main.rs`.
3. `cargo day 02 1` runs only part 1. `cargo day 02` runs both.
4. `cargo aoc submit 2 1` runs part 1 and sends the answer. Without the last
   number, it sends the first part you haven't solved yet.
5. Run `cargo aoc update 2` again to add part 2 to `challenge.md`.

The code behind these commands is in `util/`.

### Session cookie

Needed for your input, part 2 and submitting. It lasts about a month.

1. Log in at https://adventofcode.com in your browser.
2. Open dev tools (Ctrl+Shift+I) → Application (Storage in Firefox) → Cookies →
   `session`, and copy its value.
3. Run `nano .aoc-session` in this folder, paste it and save. Git ignores this file.

## Switching machines

```bash
git pull                                      # before you start
git add -A && git commit -m "Day 1" && git push   # when you stop
```

## Days

| Day | Code | Part 1 | Part 2 |
| --- | --- | :-: | :-: |
| [1](https://adventofcode.com/2026/day/1) | [01/main.rs](calendar/01/main.rs) | | |
| [2](https://adventofcode.com/2026/day/2) | [02/main.rs](calendar/02/main.rs) | | |
| [3](https://adventofcode.com/2026/day/3) | [03/main.rs](calendar/03/main.rs) | | |
| [4](https://adventofcode.com/2026/day/4) | [04/main.rs](calendar/04/main.rs) | | |
| [5](https://adventofcode.com/2026/day/5) | [05/main.rs](calendar/05/main.rs) | | |
| [6](https://adventofcode.com/2026/day/6) | [06/main.rs](calendar/06/main.rs) | | |
| [7](https://adventofcode.com/2026/day/7) | [07/main.rs](calendar/07/main.rs) | | |
| [8](https://adventofcode.com/2026/day/8) | [08/main.rs](calendar/08/main.rs) | | |
| [9](https://adventofcode.com/2026/day/9) | [09/main.rs](calendar/09/main.rs) | | |
| [10](https://adventofcode.com/2026/day/10) | [10/main.rs](calendar/10/main.rs) | | |
| [11](https://adventofcode.com/2026/day/11) | [11/main.rs](calendar/11/main.rs) | | |
| [12](https://adventofcode.com/2026/day/12) | [12/main.rs](calendar/12/main.rs) | | |
