use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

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

pub fn part02(input: &str) -> anyhow::Result<String> {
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
            locations.push(HashSet::<usize>::from_iter([*v]));
        }
    }

    // let light_id = 7; // example
    // let known_locations = [(11, 20), (10, 22), (12, 20)]; // example
    let light_id = 2026;
    let known_locations = [(47, 30), (29, 59), (56, 35)];

    let mut candidates: HashSet<_> = candidate_locations(1, light_id, known_locations[0], &edges)
        .intersection(&candidate_locations(
            2,
            light_id,
            known_locations[1],
            &edges,
        ))
        .copied()
        .collect();
    candidates = candidates
        .intersection(&candidate_locations(
            3,
            light_id,
            known_locations[2],
            &edges,
        ))
        .copied()
        .collect();

    // we have a range of candidates, we now trim the invalid ones based on expected vs actual
    // distance of nighbors to the target light

    let actual: HashMap<[isize; 3], usize> = edges[&light_id]
        .iter()
        .map(|&neighbor| {
            std::array::from_fn(|i| {
                distance(neighbor, i + 1, &edges) as isize
                    - distance(light_id, i + 1, &edges) as isize
            })
        })
        .counts();

    candidates.retain(|&(x, y)| {
        let expected: HashMap<[isize; 3], usize> = [(0, 1), (0, -1), (1, 0), (-1, 0)]
            .iter()
            .map(|&(dx, dy)| {
                std::array::from_fn(|i| {
                    let (kx, ky) = known_locations[i];
                    manhattan_distance((x.strict_add_signed(dx), y.strict_add_signed(dy)), (kx, ky))
                        as isize
                        - manhattan_distance((x, y), (kx, ky)) as isize
                })
            })
            .counts();

        // can every neighbor take a distinct actual direction
        actual
            .iter()
            .all(|(deltas, amount)| expected.get(deltas).copied().unwrap_or(0) >= *amount)
    });
    // TODO: This contains 3 answers and I guessed from there.
    dbg!(&candidates);
    println!("{:?}", edges[&2026]);
    assert!(candidates.len() == 1);
    let (x, y) = candidates.into_iter().next().unwrap();
    Ok(format!("{x},{y}"))
}

fn candidate_locations(
    start_id: usize,
    end_id: usize,
    (sx, sy): (usize, usize),
    edges: &HashMap<usize, Vec<usize>>,
) -> HashSet<(usize, usize)> {
    println!("== id: {start_id}");
    let mut res = HashSet::new();
    let dist = dbg!(distance(start_id, end_id, edges));
    for dx in 0..=dist {
        let dy = dist - dx;
        res.insert((sx + dx, sy + dy));
        res.insert((sx + dx, sy - dy));
        res.insert((sx - dx, sy + dy));
        res.insert((sx - dx, sy - dy));
    }
    res
}

fn distance(start: usize, end: usize, edges: &HashMap<usize, Vec<usize>>) -> usize {
    let mut q = VecDeque::new();
    q.push_back((start, 0));
    let mut seen = HashSet::new();
    while let Some((v, dist)) = q.pop_front() {
        dbg!((v, dist));
        if v == end {
            return dist;
        }
        if !seen.insert(v) {
            continue;
        }
        for u in &edges[&v] {
            q.push_back((*u, dist + 1));
        }
    }
    panic!("not found")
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

fn manhattan_distance((x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> usize {
    x1.abs_diff(x2) + y1.abs_diff(y2)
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
        assert_eq!("46,38", ans);
    }
}
