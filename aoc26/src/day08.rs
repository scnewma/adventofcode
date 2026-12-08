pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<String> {
    let (seed, start, len) = parse_input(input);
    let padded = pad(seed, start + len);
    Ok(padded[start - 1..start - 1 + len].to_string())
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    Ok(0)
}

fn pad(password: &str, len: usize) -> String {
    let mut padded = password.to_string();
    let mut step = 1;
    while padded.len() < len {
        let start = step - 1;
        padded.reserve(step);
        for i in (start..start + step).rev() {
            padded.push(padded.as_bytes()[i] as char);
        }

        step += 1;
    }
    padded
}

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    (
        lines.next().unwrap().split_whitespace().nth(1).unwrap(),
        lines
            .next()
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap()
            .parse::<usize>()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap()
            .parse::<usize>()
            .unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day08.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!("", ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(0, ans);
    }
}
