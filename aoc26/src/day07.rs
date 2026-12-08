use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufWriter, Write},
    str::FromStr,
};

use itertools::Itertools;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<String> {
    let mut locations: HashMap<String, Location> = HashMap::new();

    for partial in input.lines().flat_map(Location::from_str) {
        assert!(partial.constraints.len() == 1);
        match locations.get_mut(&partial.name) {
            Some(l) => {
                l.constraints.extend(partial.constraints);
            }
            None => {
                locations.insert(partial.name.clone(), partial);
            }
        }
    }

    let (x, y) = resolve(&locations, "SHOVEL", &mut HashSet::new(), 0).unwrap();
    Ok(format!("{x},{y}"))
}

// X == NBG == Between(GWSP (?), NGNWH (?))
//
pub fn part02(input: &str) -> anyhow::Result<String> {
    println!("===");
    let mut locations: HashMap<String, Location> = HashMap::new();

    for partial in input.lines().flat_map(Location::from_str) {
        assert!(partial.constraints.len() == 1);
        match locations.get_mut(&partial.name) {
            Some(l) => {
                l.constraints.extend(partial.constraints);
            }
            None => {
                locations.insert(partial.name.clone(), partial);
            }
        }
    }

    // write graph
    // let mut f = BufWriter::new(File::create("graph.dot").unwrap());
    // writeln!(f, "digraph G {{").unwrap();
    // writeln!(f, "  x [color=purple];").unwrap();
    // for location in locations.values() {
    //     for c in &location.constraints {
    //         match c {
    //             Constraint::Offset(n, _, _) => {
    //                 writeln!(f, "  {n};").unwrap();
    //                 writeln!(f, "  {} -> {n} [color=blue];", location.name).unwrap();
    //             }
    //             Constraint::Between(a, b) => {
    //                 writeln!(f, "  {a};").unwrap();
    //                 writeln!(f, "  {b};").unwrap();
    //                 writeln!(f, "  {} -> {a} [color=red, style=dashed];", location.name).unwrap();
    //                 writeln!(f, "  {} -> {b} [color=red, style=dashed];", location.name).unwrap();
    //             }
    //             Constraint::Coordinates(_, _) => {
    //                 writeln!(f, "  {} [shape=box];", location.name).unwrap();
    //             }
    //         }
    //     }
    // }
    // writeln!(f, "}}").unwrap();

    Ok("".to_string())

    // ===

    // ===

    // create inverse nodes for offset constraints
    // for (_, location) in locations.clone() {
    //     for constraint in &location.constraints.clone() {
    //         if let Constraint::Offset(node, x, y) = constraint {
    //             let l = locations
    //                 .entry(node.clone())
    //                 .or_insert(Location::new(node.clone()));
    //             l.constraints
    //                 .insert(Constraint::Offset(location.name.clone(), *x * -1, *y * -1));
    //         }
    //     }
    // }

    // dbg!(&locations["NBG"]);

    // dbg!(walk_up(&locations, "X", &mut HashSet::new(), 0));

    // remove all aliases
    // let mut counts: HashMap<Constraint, (usize, Vec<String>)> = HashMap::new();
    // for location in locations.values() {
    //     for c in &location.constraints {
    //         let (count, names) = counts.entry(c.clone()).or_insert((0, vec![]));
    //         names.push(location.name.clone());
    //         *count += 1;
    //     }
    // }
    // for (_constraint, (count, names)) in counts.into_iter() {
    //     if count > 1 {
    //         // println!("{constraint:?} - {count} - {names:?}");
    //         let (mut name1, mut name2) = (names[0].clone(), names[1].clone());
    //         if name1 == "X" {
    //             (name2, name1) = (name1, name2);
    //         }
    //         replace(&mut locations, &name1, &name2);
    //         // println!("replaced {} -> {}", name1, name2);
    //     }
    // }
    //
    // dbg!(walk(&locations, "X", &mut HashSet::new(), 0));
    // dbg!(walk(&locations, "RTDM", &mut HashSet::new(), 0));
    // dbg!(walk(&locations, "FDSR", &mut HashSet::new(), 0));
    // todo!();
}

fn resolve(
    locations: &HashMap<String, Location>,
    name: &str,
    seen: &mut HashSet<String>,
    indent: usize,
) -> Option<(usize, usize)> {
    // println!("{}{name}", " ".repeat(indent));
    let location = locations.get(name)?;
    if !seen.insert(name.to_string()) {
        return None;
    }
    for constraint in &location.constraints {
        match constraint {
            Constraint::Coordinates(x, y) => {
                seen.remove(name);
                return Some((*x, *y));
            }
            Constraint::Offset(n, dx, dy) => match resolve(locations, n, seen, indent + 1) {
                Some((nx, ny)) => {
                    seen.remove(name);
                    return Some((nx.strict_add_signed(*dx), ny.strict_add_signed(*dy)));
                }
                None => continue,
            },
            Constraint::Between(a, b) => {
                let ra = resolve(locations, a, seen, indent + 1);
                let rb = resolve(locations, b, seen, indent + 1);
                if let (Some((ax, ay)), Some((bx, by))) = (ra, rb) {
                    seen.remove(name);
                    return Some(((ax + bx) / 2, (ay + by) / 2));
                } else {
                    continue;
                }
            }
        }
    }
    seen.remove(name);
    None
}

fn walk(
    locations: &HashMap<String, Location>,
    name: &str,
    seen: &mut HashSet<String>,
    indent: usize,
) -> Option<(usize, usize)> {
    println!("{}{name}", " ".repeat(indent));
    let location = locations.get(name)?;
    if let Some(coords) = resolve(locations, name, &mut HashSet::new(), 0) {
        return Some(coords);
    }

    // walk other nodes at same location
    if !seen.insert(name.to_string()) {
        return None;
    }

    for location in locations.values() {
        if location.references(name) {
            dbg!(location);
        }
    }

    seen.remove(name);

    None
}

fn walk_up(
    locations: &HashMap<String, Location>,
    name: &str,
    seen: &mut HashSet<String>,
    indent: usize,
) -> Option<(usize, usize)> {
    println!("{}{name}", " ".repeat(indent));
    let location = locations.get(name)?;
    if let Some(coords) = resolve(locations, name, &mut HashSet::new(), 0) {
        return Some(coords);
    }

    // walk other nodes at same location
    if !seen.insert(name.to_string()) {
        return None;
    }
    for constraint in &location.constraints {
        println!("{}{constraint:?}", " ".repeat(indent));
        for node in locations.values() {
            if node.name == name {
                continue;
            }

            if node.constraints.contains(constraint) && !seen.contains(&node.name) {
                let res = walk_up(locations, &node.name, seen, indent + 1);
                if res.is_some() {
                    return res;
                }
            }
        }
    }
    seen.remove(name);

    None
}

fn replace(locations: &mut HashMap<String, Location>, old: &str, new: &str) {
    locations.remove(old);
    for (_, location) in locations.iter_mut() {
        let mut new_constraints = HashSet::new();
        for constraint in location.constraints.iter() {
            new_constraints.insert(match constraint {
                Constraint::Offset(n, x, y) => {
                    Constraint::Offset(if n == old { new.to_string() } else { n.clone() }, *x, *y)
                }
                Constraint::Between(a, b) => Constraint::Between(
                    if a == old { new.to_string() } else { a.clone() },
                    if b == old { new.to_string() } else { b.clone() },
                ),
                c => c.clone(),
            });
        }
        location.constraints = new_constraints;
    }
}

#[derive(Debug, Clone)]
struct Location {
    name: String,
    constraints: HashSet<Constraint>,
}

impl Location {
    fn new(name: String) -> Location {
        Location {
            name,
            constraints: HashSet::new(),
        }
    }

    fn references(&self, var: &str) -> bool {
        self.constraints.iter().any(|c| c.references(var))
    }

    fn alias(&self, var: &str) -> Option<String> {
        let cs: Vec<_> = self
            .constraints
            .iter()
            .filter(|c| c.references(var))
            .collect();
        assert!(cs.len() <= 1);

        let var_c = cs[0];

        let mut aliases = Vec::new();
        for c in &self.constraints {
            use Constraint::*;
            match (c, var_c) {
                (Offset(a, ax, ay), Offset(v, vx, vy)) if ax == vx && ay == vy && a != v => {
                    aliases.push(a);
                }
                _ => continue,
            }
        }
        assert!(aliases.len() <= 1);
        if aliases.is_empty() {
            None
        } else {
            Some(aliases[0].to_string())
        }
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Constraint {
    Coordinates(usize, usize),
    Offset(String, isize, isize),
    Between(String, String),
}

impl Constraint {
    fn references(&self, var: &str) -> bool {
        match self {
            Constraint::Coordinates(_, _) => false,
            Constraint::Offset(n, _, _) => n == var,
            Constraint::Between(a, b) => a == var || b == var,
        }
    }
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let name = s.split_whitespace().next().unwrap().to_string();

        let constraint = if s.contains("is at") {
            let (x, y) = s
                .split_whitespace()
                .last()
                .unwrap()
                .split(',')
                .map(|s| s.parse::<usize>().unwrap())
                .collect_tuple()
                .unwrap();
            Constraint::Coordinates(x, y)
        } else if s.contains("is between") {
            let mut words = s.split_whitespace().skip(3);
            let n1 = words.next().unwrap().to_string();
            words.next().unwrap(); // skip and
            let n2 = words.next().unwrap().to_string();
            Constraint::Between(n1, n2)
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
            Constraint::Offset(n, dx, dy)
        };

        Ok(Location {
            name,
            constraints: HashSet::from_iter([constraint]),
        })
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
        assert_eq!("", ans);
    }
}
