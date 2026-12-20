// https://adventofcode.com/2026/day/11
use std::fs;

fn part1(_input : &str) -> u64
{
    todo!()
}

fn part2(_input : &str) -> u64
{
    todo!()
}

fn main()
{
    let input = fs::read_to_string("calendar/11/input.txt").expect("can't read calendar/11/input.txt");

    if aoc::wants_part(1)
    {
        aoc::answer(1, part1(&input));
    }

    if aoc::wants_part(2)
    {
        aoc::answer(2, part2(&input));
    }
}
