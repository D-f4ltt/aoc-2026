// https://adventofcode.com/2026/day/1
use std::fs;
use std::collections::HashMap;

fn file_to_int_vector(path : &str) -> Option<Vec<u32>>
{
    let file = fs::read_to_string(path);

    if file.is_err()
    {
        print!("Invalid input file. Error: {}", file.unwrap_err());
        return None;
    }

    let mut ids : Vec<u32> = Vec::new();
    let file_str = file.unwrap();

    for line in file_str.lines()
    {
        let id_str = line.trim();

        if id_str.is_empty()
        {
            continue;
        }

        let id : u32 = id_str.parse().unwrap();

        ids.push(id);
    }

    return Some(ids);
}

fn main() {
    let path  = "/home/manel/aoc-2026/src/bin/01/input.txt";

    let id_vector_opt = file_to_int_vector(path);

    if id_vector_opt.is_none()
    {
        print!("Failed, no id vector acquired");
        return;
    }

    // ID Count
    let id_vector = id_vector_opt.unwrap();
    let mut id_count_map : HashMap<u32, u32>  = HashMap::new();

    for id in id_vector
    {
        let id_count = id_count_map.entry(id).or_insert(0);
        *id_count += 1;
    }

    // ID top 3 gather
    let mut id_vec_by_count: Vec<(u32, u32)> = id_count_map.into_iter().collect();
    id_vec_by_count.sort_by(|a, b| b.1.cmp(&a.1));

    // Multiply
    let highest = false;
    let result;
    if highest
    {
        result = id_vec_by_count[0].0 * id_vec_by_count[1].0 * id_vec_by_count[2].0;
    }
    else
    {
        let id_vec_len = id_vec_by_count.len() - 1;
        result = id_vec_by_count[id_vec_len].0 * id_vec_by_count[id_vec_len - 1].0 * id_vec_by_count[id_vec_len - 2].0;
    }

    println!("Result: {}", result);

    return;
}
