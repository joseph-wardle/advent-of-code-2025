pub mod day01;

pub fn run(day: u8, part: u8, input: &str) -> Result<String, String> {
    match (day, part) {
        (1, 1) => Ok(day01::part1(input).to_string()),
        (1, 2) => Ok(day01::part2(input).to_string()),
        _ => Err("solution not implemented".to_string()),
    }
}
