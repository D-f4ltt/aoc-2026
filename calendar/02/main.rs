// https://adventofcode.com/2026/day/2
use std::fs;

struct Track
{
    waypoints: [char; 6],
    current_position: usize,
}

impl Track
{
    fn new() -> Track
    {
        Track
        {
            waypoints: ['r', 'o', 'y', 'g', 'b', 'v'],
            current_position: 0
        }
    }

    fn move_to(&mut self, target : char) -> u32
    {
        let waypoints_len = self.waypoints.len();
        let mut steps = 0;

        loop
        {
            self.current_position = (self.current_position + 1) % waypoints_len;

            steps += 1;

            if self.current_waypoint() == target
            {
                return steps;
            }
        }
    }

    fn current_waypoint(&mut self) -> char
    {
        return self.waypoints[self.current_position];
    }
}

fn part1(input : &str) -> u32
{
    let mut track = Track::new();
    let mut total_steps : u32 = 0;

    for waypoint in input.trim().chars()
    {
        total_steps += track.move_to(waypoint);
    }

    return total_steps;
}

fn part2(input : &str) -> u32
{
    let mut rearranged_program = String::new();

    for waypoint in "rvbgyo".chars()
    {
        let count = input.matches(waypoint).count();
        let waypoint_str : String = waypoint.to_string().repeat(count);
        rearranged_program.push_str(&waypoint_str);
    }

    return part1(&rearranged_program);
}

fn main()
{
    let input = fs::read_to_string("calendar/02/input.txt").expect("can't read calendar/02/input.txt");

    if aoc::wants_part(1)
    {
        aoc::answer(1, part1(&input));
    }

    if aoc::wants_part(2)
    {
        aoc::answer(2, part2(&input));
    }
}
