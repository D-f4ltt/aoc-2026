// https://adventofcode.com/2026/day/1
use std::fs;
use std::collections::HashMap;

fn text_to_int_vector(text : &str) -> Vec<u32>
{
    let mut ids : Vec<u32> = Vec::new();

    for line in text.lines()
    {
        let id_str = line.trim();

        if id_str.is_empty()
        {
            continue;
        }

        let id : u32 = id_str.parse().unwrap();

        ids.push(id);
    }

    return ids;
}

// List of (id, count), most common first
fn ids_by_count(input : &str) -> Vec<(u32, u32)>
{
    // ID Count
    let mut id_count_map : HashMap<u32, u32>  = HashMap::new();

    for id in text_to_int_vector(input)
    {
        let id_count = id_count_map.entry(id).or_insert(0);
        *id_count += 1;
    }

    // Sort by count
    let mut id_vec_by_count: Vec<(u32, u32)> = id_count_map.into_iter().collect();
    id_vec_by_count.sort_by(|a, b| b.1.cmp(&a.1));

    return id_vec_by_count;
}

fn part1(input : &str) -> u32
{
    let ids = ids_by_count(input);

    return ids[0].0 * ids[1].0 * ids[2].0;
}

fn part2(input : &str) -> u32
{
    let ids = ids_by_count(input);
    let last = ids.len() - 1;

    return ids[last].0 * ids[last - 1].0 * ids[last - 2].0;
}

fn main()
{
    let input = fs::read_to_string("calendar/01/input.txt").expect("can't read calendar/01/input.txt");

    if aoc::wants_part(1)
    {
        aoc::answer(1, part1(&input));
    }

    if aoc::wants_part(2)
    {
        aoc::answer(2, part2(&input));
    }
}
