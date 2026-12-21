// https://adventofcode.com/2026/day/3
use std::fs;

fn part1(_input : &str) -> u64
{
    let forest_map : Vec<&[u8]> = _input.lines().map(|row| row.as_bytes()).collect();
    let height = forest_map.len();
    let width = forest_map[0].len();
    let mut square_count = 0;

     for row in 0..height
    {
        for col in 0..width
        {
            if forest_map[row][col] == b'#'
            {
                for col2 in (col + 1)..width
                {
                    if forest_map[row][col2] == b'#'
                    {
                        let side_len: usize = col2 - col;
                        let bottom_row_index : usize = row + side_len;

                        if bottom_row_index > (height - 1)
                        {
                            continue;
                        }

                        if forest_map[bottom_row_index][col] == b'#' && forest_map[bottom_row_index][col2] == b'#'
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    return square_count;
}

fn part2(_input : &str) -> u64
{
    todo!()
}

fn main()
{
    let input = fs::read_to_string("calendar/03/input.txt").expect("can't read calendar/03/input.txt");

    if aoc::wants_part(1)
    {
        aoc::answer(1, part1(&input));
    }

    if aoc::wants_part(2)
    {
        aoc::answer(2, part2(&input));
    }
}
