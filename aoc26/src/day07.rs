use std::{collections::HashMap, str::FromStr};

use itertools::Itertools;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<String> {
    let locations: HashMap<_, _> = input
        .lines()
        .flat_map(Location::from_str)
        .map(|l| (l.name.to_string(), l))
        .collect();

    let (x, y) = resolve(&locations, "SHOVEL");
    Ok(format!("{x},{y}"))
}

pub fn part02(_input: &str) -> anyhow::Result<usize> {
    Ok(0)
}

fn resolve(locations: &HashMap<String, Location>, name: &str) -> (usize, usize) {
    let location = locations.get(name).unwrap();
    match &location.loc_type {
        LocationType::Coordinates(x, y) => (*x, *y),
        LocationType::Offset(n, dx, dy) => {
            let (nx, ny) = resolve(locations, &n);
            (nx.strict_add_signed(*dx), ny.strict_add_signed(*dy))
        }
        LocationType::Between(a, b) => {
            let (ax, ay) = resolve(locations, &a);
            let (bx, by) = resolve(locations, &b);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    }
}

#[derive(Debug)]
struct Location {
    name: String,
    loc_type: LocationType,
}

#[derive(Debug)]
enum LocationType {
    Coordinates(usize, usize),
    Offset(String, isize, isize),
    Between(String, String),
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let name = s.split_whitespace().next().unwrap().to_string();

        let loc_type = if s.contains("is at") {
            let (x, y) = s
                .split_whitespace()
                .last()
                .unwrap()
                .split(',')
                .map(|s| s.parse::<usize>().unwrap())
                .collect_tuple()
                .unwrap();
            LocationType::Coordinates(x, y)
        } else if s.contains("is between") {
            let mut words = s.split_whitespace().skip(3);
            let n1 = words.next().unwrap().to_string();
            words.next().unwrap(); // skip and
            let n2 = words.next().unwrap().to_string();
            LocationType::Between(n1, n2)
        } else {
            let (dx, dy) = s
                .split_whitespace()
                .nth(2)
                .unwrap()
                .split(',')
                .map(|s| s.trim_start_matches('+'))
                .map(|s| s.parse::<isize>().unwrap())
                .collect_tuple()
                .unwrap();
            let n = s.split_whitespace().last().unwrap().to_string();
            LocationType::Offset(n, dx, dy)
        };

        Ok(Location { name, loc_type })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day07.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!("19379,10762", ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(0, ans);
    }
}
