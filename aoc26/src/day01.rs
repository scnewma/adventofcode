use fxhash::FxHashMap;
use itertools::Itertools;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<u32> {
    solve::<true>(input)
}

pub fn part02(input: &str) -> anyhow::Result<u32> {
    solve::<false>(input)
}

fn solve<const REVERSE: bool>(input: &str) -> anyhow::Result<u32> {
    let mut counts = FxHashMap::<u32, usize>::default();
    for line in input.lines() {
        let n = line.parse::<u32>()?;
        *counts.entry(n).or_default() += 1;
    }

    Ok(counts
        .into_iter()
        .sorted_by(|a, b| {
            if REVERSE {
                b.1.cmp(&a.1)
            } else {
                a.1.cmp(&b.1)
            }
        })
        .take(3)
        .map(|(n, _)| n)
        .product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day01.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(118738980, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(151461720, ans);
    }
}
