use std::collections::HashMap;
use aoc_2026::read_lines;

const INPUT_PATH: &str = "input/day01.txt";

fn fill_hashmap(items: &mut HashMap<u32, u32>) {
    if let Ok(lines) = read_lines(INPUT_PATH) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            let item: u32 = line.parse().unwrap();
            if items.contains_key(&item) {
                *items.get_mut(&item).unwrap() += 1;
            } else {
                items.insert(item, 1);
            }
        }
    }
}

pub fn solve_part1() -> u32 {
    let mut items: HashMap<u32, u32> = HashMap::new();
    fill_hashmap(&mut items);
    let mut items_vector: Vec<(&u32,&u32)> = items.iter().collect();
    items_vector.sort_by(|a, b| b.1.cmp(a.1));
    items_vector[0].0 * items_vector[1].0 * items_vector[2].0
}

pub fn solve_part2() -> u32 {
    let mut items: HashMap<u32, u32> = HashMap::new();
    fill_hashmap(&mut items);
    let mut items_vector: Vec<(&u32,&u32)> = items.iter().collect();
    items_vector.sort_by(|a, b| a.1.cmp(b.1));
    items_vector[0].0 * items_vector[1].0 * items_vector[2].0
}