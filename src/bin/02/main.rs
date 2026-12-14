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

fn main() {
    let file = fs::read_to_string("/home/manel/aoc-2026/src/bin/02/input.txt");

    if file.is_err()
    {
        print!("Invalid input file. Error: {}", file.unwrap_err());
        return;
    }

    let file_str = file.unwrap();
    let program = file_str.chars();

    let mut track : Track = Track::new();
    let mut total_steps : u32 = 0;

    for waypoint in program
    {
        total_steps += track.move_to(waypoint);
    }

    println!("Total steps: {}", total_steps);
}
