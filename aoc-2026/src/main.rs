mod day01;
mod day02;

fn main() {

    let day = 2;

    match day {
        1 => {
            println!("result day 1 part 1: {}", day01::solve_part1());
            println!("result day 1 part 2: {}", day01::solve_part2())
        },
        2 => {
            println!("result day 2 part 1: {}", day02::solve_part1());
            println!("result day 1 part 2: {}", day02::solve_part2())
        },
        _ => {println!("no day specified")}
    }

}