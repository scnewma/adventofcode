pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<String> {
    let (seed, start, len) = parse_input(input);
    Ok(solve(seed, start, len))
}

pub fn part02(input: &str) -> anyhow::Result<String> {
    let (seed, start, len) = parse_input(input);
    Ok(solve(seed, start + 100_000_000_000_000, len))
}

fn solve(seed: &str, start: usize, len: usize) -> String {
    let mut res = String::new();
    for i in start..start + len {
        // intuition => (Step, StepOffset) == Step + (Step - StepOffset) - 1
        // So convert from global offset to (step,step_offset) working backwards until you get into
        // the seed characters
        let (mut step, mut step_offset) = offset(i - 1, seed.len());
        while step > 0 {
            let global_offset = step + (step - step_offset) - 1;
            (step, step_offset) = offset(global_offset, seed.len());
        }
        res.push(seed.chars().nth(step_offset).unwrap());
    }
    res
}

// offset produces a (step, step_offset) which locates the global_offset within a step
// TODO: this iterates 14m times per lookup, can probably be calculated directly
fn offset(global_offset: usize, seed_len: usize) -> (usize, usize) {
    if global_offset < seed_len {
        return (0, global_offset);
    }

    let mut hi = seed_len;
    let mut prev_hi = 0;
    let mut step = 1;
    while hi < global_offset + 1 {
        prev_hi = hi;
        hi += step;
        step += 1;
    }
    let step_offset = global_offset - prev_hi + 1;
    (step - 1, step_offset)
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
    use rstest::rstest;

    const INPUT: &str = include_str!("../inputs/day08.input.txt");

    #[rstest]
    #[case(0, (0, 0))]
    #[case(1, (0, 1))]
    #[case(2, (0, 2))]
    #[case(3, (0, 3))]
    #[case(4, (0, 4))]
    #[case(5, (1, 1))]
    #[case(6, (2, 1))]
    #[case(7, (2, 2))]
    #[case(8, (3, 1))]
    #[case(9, (3, 2))]
    #[case(10, (3, 3))]
    fn test_offset(#[case] n: usize, #[case] expected: (usize, usize)) {
        let actual = offset(n, 5);
        assert_eq!(expected, actual)
    }

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!("cjnrskcjnpwnrwcj", ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!("npwsknjnpwskcjrn", ans);
    }
}
