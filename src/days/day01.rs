pub fn part1(input: &str) -> u32 {
    let input: Vec<i32> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let line = line.trim();

            // Split into direction ("L"/"R") and the numeric part
            let (dir_str, num_str) = line.split_at(1);
            let magnitude: i32 = num_str
                .parse()
                .map_err(|e| format!("invalid number in {line:?}: {e}"))?;

            let value = match dir_str {
                "L" => -magnitude, // Left = negative
                "R" => magnitude,  // Right = positive
                other => return Err(format!("invalid direction {other:?} in {line:?}")),
            };

            Ok(value)
        })
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    let mut dial = 50;
    let mut password = 0;
    for change in input {
        dial = (dial + change).rem_euclid(100);
        if dial == 0 {
            password += 1;
        }
    }

    password
}

pub fn part2(input: &str) -> i32 {
    let moves: Vec<i32> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let line = line.trim();

            // Split into direction ("L"/"R") and the numeric part
            let (dir_str, num_str) = line.split_at(1);
            let magnitude: i32 = num_str
                .parse()
                .map_err(|e| format!("invalid number in {line:?}: {e}"))?;

            let value = match dir_str {
                "L" => -magnitude, // Left = negative
                "R" => magnitude,  // Right = positive
                other => return Err(format!("invalid direction {other:?} in {line:?}")),
            };

            Ok(value)
        })
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    let mut dial: i32 = 50;
    let mut password = 0;
    for change in moves {
        let step = if change >= 0 { 1 } else { -1 };
        for _ in 0..change.abs() {
            dial = (dial + step).rem_euclid(100);
            if dial == 0 {
                password += 1;
            }
        }
    }

    password
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
