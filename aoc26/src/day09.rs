use itertools::{Itertools, iproduct};

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

type Grid = Vec<Vec<char>>;

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let mut grid = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    while repair_traces(&mut grid) > 0 {}

    Ok(print_time(&grid))
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let mut grid = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    while repair_traces(&mut grid) > 0 {}
    if !repair_traces2(&mut grid) {
        panic!("no solution found");
    }

    Ok(print_time(&grid))
}

fn print_time(grid: &Grid) -> usize {
    let height = grid.len();
    let width = grid[0].len();

    let mut microsecs = 0;
    for (row, col) in iproduct!(0..height, 0..width) {
        let pos_factor = 1 + row + 1000 * col;
        let base = match grid[row][col] {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        microsecs += base * pos_factor;
    }
    microsecs
}

#[derive(Debug, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn translate(&self, grid: &Grid, row: usize, col: usize) -> Option<(usize, usize)> {
        let (dr, dc) = match self {
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
        };

        let height = grid.len();
        let width = grid[0].len();

        match (row.checked_add_signed(dr), col.checked_add_signed(dc)) {
            (None, _) | (_, None) => None,
            (Some(nr), Some(nc)) => {
                if nr >= height || nc >= width {
                    None
                } else {
                    Some((nr, nc))
                }
            }
        }
    }
}
fn repair_traces(grid: &mut Grid) -> usize {
    let mut changes = 0;

    let height = grid.len();
    let width = grid[0].len();

    for (row, col) in iproduct!(0..height, 0..width) {
        let cell = grid[row][col];
        if cell != '.' {
            continue;
        }

        let neighbors: (char, char, char, char) = [
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ]
        .into_iter()
        .map(|dir| match dir.translate(grid, row, col) {
            None => '#',
            Some((r, c)) => grid[r][c],
        })
        .collect_tuple()
        .unwrap();

        if let Some(new) = repair(&neighbors) {
            grid[row][col] = new;
            changes += 1;
        }
    }

    changes
}

fn repair_traces2(grid: &mut Grid) -> bool {
    let Some((row, col)) = next_empty(grid) else {
        return true;
    };

    let neighbors: (char, char, char, char) = [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ]
    .into_iter()
    .map(|dir| match dir.translate(grid, row, col) {
        None => '#',
        Some((r, c)) => grid[r][c],
    })
    .collect_tuple()
    .unwrap();

    let (l, r, u, d) = neighbors;

    let forced = (
        matches!(l, '-' | 'F' | 'L'),
        matches!(r, '-' | '7' | 'J'),
        matches!(u, '|' | 'F' | '7'),
        matches!(d, '|' | 'L' | 'J'),
    );
    let open = (
        !matches!(l, '#' | '|' | '7' | 'J'),
        !matches!(r, '#' | '|' | 'F' | 'L'),
        !matches!(u, '#' | '-' | 'L' | 'J'),
        !matches!(d, '#' | '-' | 'F' | '7'),
    );

    const ALL_WIRES: [char; 6] = ['-', '|', 'F', '7', 'L', 'J'];
    for wire in ALL_WIRES {
        let mask = wire_mask(wire);

        let (fl, fr, fu, fd) = forced;
        let (ol, or, ou, od) = open;
        let (ml, mr, mu, md) = mask;

        let fits = (fl && ml, fr && mr, fu && mu, fd && md) == forced
            && (ol && ml, or && mr, ou && mu, od && md) == mask;
        if fits {
            grid[row][col] = wire;
            if is_connected(grid, row, col) && next_empty(grid).is_some() {
                grid[row][col] = '.';
                return false;
            }

            if repair_traces2(grid) {
                return true;
            }
            grid[row][col] = '.';
        }
    }

    false
}

fn is_connected(grid: &Grid, start_row: usize, start_col: usize) -> bool {
    let (mut row, mut col) = (start_row, start_col);
    let mut prev: Option<(usize, usize)> = None;
    loop {
        if (row, col) == (start_row, start_col) && prev.is_some() {
            return true;
        }

        let mask = wire_mask(grid[row][col]);
        let mut allowed_dirs = Vec::new();
        if mask.0 {
            allowed_dirs.push(Direction::Left);
        }
        if mask.1 {
            allowed_dirs.push(Direction::Right);
        }
        if mask.2 {
            allowed_dirs.push(Direction::Up);
        }
        if mask.3 {
            allowed_dirs.push(Direction::Down);
        }

        let next = allowed_dirs.into_iter().find(|dir| {
            dir.translate(grid, row, col)
                .is_some_and(|(nr, nc)| grid[nr][nc] != '.' && Some((nr, nc)) != prev)
        });

        prev = Some((row, col));
        match next {
            Some(dir) => {
                (row, col) = dir.translate(grid, row, col).unwrap();
            }
            None => break,
        }
    }
    false
}

fn next_empty(grid: &Grid) -> Option<(usize, usize)> {
    let height = grid.len();
    let width = grid[0].len();
    iproduct!(0..height, 0..width).find(|&(row, col)| grid[row][col] == '.')
}

// (left, right, up, down) connections -> wire
fn wire_for(conn: (bool, bool, bool, bool)) -> Option<char> {
    match conn {
        (true, true, false, false) => Some('-'),
        (false, false, true, true) => Some('|'),
        (false, true, false, true) => Some('F'),
        (true, false, false, true) => Some('7'),
        (false, true, true, false) => Some('L'),
        (true, false, true, false) => Some('J'),
        _ => None,
    }
}

fn wire_mask(wire: char) -> (bool, bool, bool, bool) {
    match wire {
        '-' => (true, true, false, false),
        '|' => (false, false, true, true),
        'F' => (false, true, false, true),
        '7' => (true, false, false, true),
        'L' => (false, true, true, false),
        'J' => (true, false, true, false),
        _ => unreachable!("wire \"{wire}\" unknown"),
    }
}

// LRUD
fn repair(&(l, r, u, d): &(char, char, char, char)) -> Option<char> {
    let forced = (
        matches!(l, '-' | 'F' | 'L'),
        matches!(r, '-' | '7' | 'J'),
        matches!(u, '|' | 'F' | '7'),
        matches!(d, '|' | 'L' | 'J'),
    );
    let open = (
        !matches!(l, '#' | '|' | '7' | 'J'),
        !matches!(r, '#' | '|' | 'F' | 'L'),
        !matches!(u, '#' | '-' | 'L' | 'J'),
        !matches!(d, '#' | '-' | 'F' | '7'),
    );
    wire_for(forced).or_else(|| wire_for(open))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const INPUT: &str = include_str!("../inputs/day09.input.txt");

    #[rstest]
    #[case("#.#.", Some('F'))]
    #[case("F.#|", Some('7'))]
    #[case("....", None)]
    fn test_repair(#[case] input: &str, #[case] expected: Option<char>) {
        assert!(input.len() == 4, "invalid test case");
        let neighbors: (char, char, char, char) = input.chars().collect_tuple().unwrap();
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
