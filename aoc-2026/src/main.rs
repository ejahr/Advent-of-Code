mod day01;

fn main() {

    let day = 1;

    match day {
        1 => {
            println!("result day 1 part 1: {}", day01::solve_part1());
            println!("result day 1 part 2: {}", day01::solve_part2())
        },
        _ => {println!("no day specified")}
    }

}