mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

use std::time::Instant;

fn print_ans(task_nro : String, fname : String, func: impl Fn(String) -> String) {
    let now = Instant::now();
    let ans = func(fname);
    println!("{} ans: {} , Time taken: {} millis ({} micros)", task_nro, ans, now.elapsed().as_millis(), now.elapsed().as_micros())
}

fn main() {
    let now = Instant::now();

    print_ans(String::from("Task 1 part 1"), String::from("input/day1.txt"), day1::part1);
    print_ans(String::from("Task 1 part 2"), String::from("input/day1.txt"), day1::part2);
    print_ans(String::from("Task 2 part 1"), String::from("input/day2.txt"), day2::part1);
    print_ans(String::from("Task 2 part 2"), String::from("input/day2.txt"), day2::part2);
    print_ans(String::from("Task 3 part 1"), String::from("input/day3.txt"), day3::part1);
    print_ans(String::from("Task 3 part 2"), String::from("input/day3.txt"), day3::part2);
    print_ans(String::from("Task 4 part 1"), String::from("input/day4.txt"), day4::part1);
    print_ans(String::from("Task 4 part 2"), String::from("input/day4.txt"), day4::part2);
    print_ans(String::from("Task 5 part 1"), String::from("input/day5.txt"), day5::part1);
    print_ans(String::from("Task 5 part 2"), String::from("input/day5.txt"), day5::part2);
    print_ans(String::from("Task 6 part 1"), String::from("input/day6.txt"), day6::part1);
    print_ans(String::from("Task 6 part 2"), String::from("input/day6.txt"), day6::part2);

    println!("Full time: {} millis ({} micros)", now.elapsed().as_millis(), now.elapsed().as_micros())
}
