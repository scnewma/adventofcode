use std::collections::{HashMap, HashSet};

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let mut edges = HashMap::<usize, Vec<usize>>::new();
    for line in input.lines() {
        let (lhs, rhs) = line.split_once('-').unwrap();
        let lhs = lhs.parse::<usize>()?;
        for v in rhs.split(',') {
            let v = v.parse::<usize>()?;
            edges.entry(lhs).or_default().push(v);
            edges.entry(v).or_default().push(lhs);
        }
    }

    let mut locations = Vec::new();
    for (v, us) in edges.iter() {
        if us.len() == 2 {
            locations.push(HashSet::from_iter([*v]));
        }
    }

    loop {
        let intersection = locations
            .clone()
            .into_iter()
            .reduce(|acc, set| acc.intersection(&set).copied().collect::<HashSet<usize>>())
            .unwrap();
        if !intersection.is_empty() {
            assert!(intersection.len() == 1);
            return Ok(*intersection.iter().next().unwrap());
        }

        locations = advance(&locations, &edges);
    }
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    Ok(0)
}

fn advance(
    locations: &[HashSet<usize>],
    edges: &HashMap<usize, Vec<usize>>,
) -> Vec<HashSet<usize>> {
    let mut next = Vec::new();
    for location in locations {
        let mut next_loc = HashSet::new();
        for v in location {
            for u in &edges[v] {
                next_loc.insert(*u);
            }
        }
        next.push(next_loc);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day06.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(246, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(0, ans);
    }
}
