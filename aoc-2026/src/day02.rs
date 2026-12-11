use aoc_2026::read_input_to_string;

const INPUT_PATH: &str = "input/day02.txt";

fn color_to_number(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

fn colors_to_numbers(program: &str) -> Vec<i32> {
    program.chars().map(|x| color_to_number(x)).collect::<Vec<i32>>()
}

fn get_distance(current: i32, next: i32) -> i32 {
    let mut distance = (next - current )% 6;
    if distance <= 0 {
        distance += 6;
    }
    distance
}

pub fn solve_part1() -> u32 {
    let program_string: String = read_input_to_string(INPUT_PATH);
    //let program_string: String = String::from("vbgyor");
    //let program_string: String = String::from("vvvvvv");
    let mut program = vec![0];
    program.append(&mut colors_to_numbers(program_string.as_str()));

    let mut total_distance : i32 = 0;
    for i in 0..program.len()-1 {
        total_distance += get_distance(program[i], program[i+1]);
    }
    total_distance as u32
}

pub fn solve_part2() -> u32 {
    let program_string: String = read_input_to_string(INPUT_PATH);
    let length = program_string.len() as u32;
    length*6 - 2 - 3*1
}