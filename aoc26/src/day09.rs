pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

const ALL_WIRES: [u8; 6] = *b"-|F7LJ";

const L: u8 = 1 << 3;
const R: u8 = 1 << 2;
const U: u8 = 1 << 1;
const D: u8 = 1;

struct Grid {
    cells: Vec<u8>,
    stride: usize,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let stride = input.find('\n').map_or(input.len(), |w| w + 1);
        let mut cells = input.as_bytes().to_vec();
        for c in &mut cells {
            if *c == b'\n' {
                *c = b'#';
            }
        }
        Self { cells, stride }
    }

    fn offsets(&self) -> [(isize, u8); 4] {
        let s = self.stride as isize;
        [(-1, L), (1, R), (-s, U), (s, D)]
    }

    fn at(&self, i: usize) -> u8 {
        self.cells.get(i).copied().unwrap_or(b'#')
    }

    fn next_empty(&self, from: usize) -> Option<usize> {
        self.cells[from..]
            .iter()
            .position(|&c| c == b'.')
            .map(|p| p + from)
    }

    fn neighbors(&self, i: usize) -> (u8, u8, u8, u8) {
        let [l, r, u, d] = self
            .offsets()
            .map(|(off, _)| self.at(i.wrapping_add_signed(off)));
        (l, r, u, d)
    }
}

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let mut grid = Grid::parse(input);
    while repair_traces(&mut grid) > 0 {}
    Ok(print_time(&grid))
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let mut grid = Grid::parse(input);
    while repair_traces(&mut grid) > 0 {}
    if !repair_traces2(&mut grid, 0) {
        panic!("no solution found");
    }
    Ok(print_time(&grid))
}

fn print_time(grid: &Grid) -> usize {
    grid.cells
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let pos_factor = 1 + i / grid.stride + 1000 * (i % grid.stride);
            let base = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            base * pos_factor
        })
        .sum()
}

fn repair_traces(grid: &mut Grid) -> usize {
    let mut changes = 0;
    for i in 0..grid.cells.len() {
        if grid.cells[i] != b'.' {
            continue;
        }
        if let Some(new) = repair(&grid.neighbors(i)) {
            grid.cells[i] = new;
            changes += 1;
        }
    }
    changes
}

fn repair_traces2(grid: &mut Grid, from: usize) -> bool {
    let Some(i) = grid.next_empty(from) else {
        return true;
    };

    let (forced, open) = constraints(&grid.neighbors(i));

    for wire in ALL_WIRES {
        let mask = wire_mask(wire);
        if forced & mask == forced && open & mask == mask {
            grid.cells[i] = wire;

            if is_connected(grid, i) && grid.next_empty(i).is_some() {
                continue;
            }
            if repair_traces2(grid, i) {
                return true;
            }
        }
    }
    grid.cells[i] = b'.';

    false
}

fn is_connected(grid: &Grid, start: usize) -> bool {
    let mut i = start;
    let mut prev = usize::MAX;
    loop {
        let mask = wire_mask(grid.cells[i]);
        let next = grid
            .offsets()
            .into_iter()
            .filter(|&(_, bit)| mask & bit != 0)
            .map(|(off, _)| i.wrapping_add_signed(off))
            .find(|&n| n != prev && grid.cells.get(n).is_some_and(|&c| c != b'.'));

        let Some(n) = next else {
            return false;
        };
        prev = i;
        i = n;
        if i == start {
            return true;
        }
    }
}

fn wire_for(mask: u8) -> Option<u8> {
    ALL_WIRES.into_iter().find(|&w| wire_mask(w) == mask)
}

fn wire_mask(wire: u8) -> u8 {
    match wire {
        b'-' => L | R,
        b'|' => U | D,
        b'F' => R | D,
        b'7' => L | D,
        b'L' => R | U,
        b'J' => L | U,
        _ => unreachable!("wire \"{}\" unknown", wire as char),
    }
}

fn repair(neighbors: &(u8, u8, u8, u8)) -> Option<u8> {
    let (forced, open) = constraints(neighbors);
    wire_for(forced).or_else(|| wire_for(open))
}

fn constraints(&(l, r, u, d): &(u8, u8, u8, u8)) -> (u8, u8) {
    let forced = (matches!(l, b'-' | b'F' | b'L') as u8) << 3
        | (matches!(r, b'-' | b'7' | b'J') as u8) << 2
        | (matches!(u, b'|' | b'F' | b'7') as u8) << 1
        | matches!(d, b'|' | b'L' | b'J') as u8;
    let open = (!matches!(l, b'#' | b'|' | b'7' | b'J') as u8) << 3
        | (!matches!(r, b'#' | b'|' | b'F' | b'L') as u8) << 2
        | (!matches!(u, b'#' | b'-' | b'L' | b'J') as u8) << 1
        | !matches!(d, b'#' | b'-' | b'F' | b'7') as u8;
    (forced, open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;
    use rstest::rstest;

    const INPUT: &str = include_str!("../inputs/day09.input.txt");

    #[rstest]
    #[case("#.#.", Some(b'F'))]
    #[case("F.#|", Some(b'7'))]
    #[case("....", None)]
    fn test_repair(#[case] input: &str, #[case] expected: Option<u8>) {
        assert!(input.len() == 4, "invalid test case");
        let neighbors: (u8, u8, u8, u8) = input.bytes().collect_tuple().unwrap();
        assert_eq!(expected, repair(&neighbors));
    }

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(7900614718, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(8724107804, ans);
    }
}
