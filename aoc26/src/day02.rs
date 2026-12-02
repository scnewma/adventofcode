use std::cmp::Ordering;

use anyhow::Context;
use itertools::Itertools;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let mut dist = 0;
    let mut curr = 0;
    for next_waypoint in input.trim().chars() {
        let next = index_of(next_waypoint);
        dist += distance(curr, next);
        curr = next;
    }
    Ok(dist)
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let wp_counts = input.trim().chars().counts();
    let mut wp_counts = [
        wp_counts.get(&'r').cloned().unwrap_or(0),
        wp_counts.get(&'o').cloned().unwrap_or(0),
        wp_counts.get(&'y').cloned().unwrap_or(0),
        wp_counts.get(&'g').cloned().unwrap_or(0),
        wp_counts.get(&'b').cloned().unwrap_or(0),
        wp_counts.get(&'v').cloned().unwrap_or(0),
    ];

    let mut dist = 0;
    let mut curr = 0;
    let mut remaining = wp_counts.iter().sum::<usize>();
    while remaining != 0 {
        // walk backwards from curr to find the highest move
        let next_i = (0..WAYPOINTS.len())
            .map(|offset| (curr + WAYPOINTS.len() - offset) % WAYPOINTS.len())
            .find(|&i| wp_counts[i] > 0)
            .unwrap();

        dist += distance(curr, next_i);
        curr = next_i;
        wp_counts[next_i] -= 1;
        remaining -= 1;
    }
    Ok(dist)
}

fn index_of(wp: char) -> usize {
    WAYPOINTS
        .into_iter()
        .position(|w| w == wp)
        .with_context(|| format!("unknown waypoint \"{wp:}\""))
        .unwrap()
}

fn distance(curr: usize, next: usize) -> usize {
    match next.cmp(&curr) {
        Ordering::Less => next + 6 - curr,
        Ordering::Equal => 6,
        Ordering::Greater => next - curr,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day02.input.txt");

    #[test]
    fn test_part_one_examples() {
        assert_eq!(11, part01("roygbv").unwrap(), "roygbv");
        assert_eq!(30, part01("vbgyor").unwrap(), "vbgyor");
        assert_eq!(35, part01("vvvvvv").unwrap(), "vvvvvv");
    }

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(3268, ans);
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(33, part02("vrvbvg").unwrap(), "vrvbvg");
        assert_eq!(55, part02("groovyyoyo").unwrap(), "groovyyoyo");
        assert_eq!(
            103,
            part02("roygbvroygbvroygbv").unwrap(),
            "roygbvroygbvroygbv"
        );
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(5575, ans);
    }
}
