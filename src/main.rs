use std::env;
use std::error::Error;

mod util;
mod days;

fn main() {
    if let Err(err) = real_main() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1); // skip program name

    let day: u8 = args
        .next()
        .ok_or("usage: aoc-2025 <day> [part]")?
        .parse()
        .map_err(|_| "day must be an integer between 1 and 25")?;

    let part: u8 = args
        .next()
        .map(|s| s.parse().map_err(|_| "part must be 1 or 2"))
        .transpose()?
        .unwrap_or(1);

    let input = util::read_input(day)?;

    let answer = days::run(day, part, &input)
        .map_err(|msg| format!("day {day} part {part}: {msg}"))?;

    println!("{answer}");
    Ok(())
}
