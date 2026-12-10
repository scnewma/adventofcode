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
    // print_grid(&grid);

    Ok(print_time(&grid))
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    Ok(0)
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

    fn invert(&self) -> Direction {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }

    fn pick(&self, neighbors: &(char, char, char, char)) -> char {
        match self {
            Direction::Left => neighbors.0,
            Direction::Right => neighbors.1,
            Direction::Up => neighbors.2,
            Direction::Down => neighbors.3,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Wire {
    H,  // -
    V,  // |
    TL, // F
    TR, // 7
    BL, // L
    BR, // J
}

impl Wire {
    fn connects_to(&self) -> [Direction; 2] {
        use Direction::*;
        match self {
            Wire::H => [Left, Right],
            Wire::V => [Up, Down],
            Wire::TL => [Right, Down],
            Wire::TR => [Left, Down],
            Wire::BL => [Up, Right],
            Wire::BR => [Left, Up],
        }
    }

    fn connects_to2(&self) -> (bool, bool, bool, bool) {
        match self {
            Wire::H => (true, true, false, false),
            Wire::V => (false, false, true, true),
            Wire::TL => (false, true, false, true),
            Wire::TR => (true, false, false, true),
            Wire::BL => (false, true, true, false),
            Wire::BR => (true, false, true, false),
        }
    }

    fn cannot_connect_to(&self) -> [Direction; 2] {
        use Direction::*;
        match self {
            Wire::H => [Up, Down],
            Wire::V => [Left, Right],
            _ => {
                let [a, b] = self.connects_to();
                [a.invert(), b.invert()]
            }
        }
    }

    fn from_char(ch: char) -> Option<Wire> {
        use Wire::*;
        match ch {
            '-' => Some(H),
            '|' => Some(V),
            'F' => Some(TL),
            '7' => Some(TR),
            'L' => Some(BL),
            'J' => Some(BR),
            _ => None,
        }
    }

    fn to_char(&self) -> char {
        use Wire::*;
        match self {
            H => '-',
            V => '|',
            TL => 'F',
            TR => '7',
            BL => 'L',
            BR => 'J',
        }
    }
}

macro_rules! dbg_if {
       ($cond:expr, $($arg:tt)*) => {
           if $cond {
               println!($($arg)*);
           }
       };
   }

fn repair_traces(grid: &mut Grid) -> usize {
    let mut changes = 0;

    let height = grid.len();
    let width = grid[0].len();

    for (row, col) in iproduct!(0..height, 0..width) {
        let debug = row == 0 && col == 1;
        let debug = false;

        let cell = grid[row][col];
        if cell != '.' {
            continue;
        }

        if debug {
            print_grid(grid);
            println!();
        }

        dbg_if!(debug, "{row},{col}");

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

// LRUD
fn repair(neighbors: &(char, char, char, char)) -> Option<char> {
    // println!(" {} ", neighbors.2);
    // println!("{}@{}", neighbors.0, neighbors.1);
    // println!(" {} ", neighbors.3);

    use Direction::*;

    let banned = (
        neighbors.0 == '#'
            || Wire::from_char(neighbors.0)
                .is_some_and(|wire| !wire.connects_to().contains(&Right)),
        neighbors.1 == '#'
            || Wire::from_char(neighbors.1).is_some_and(|wire| !wire.connects_to().contains(&Left)),
        neighbors.2 == '#'
            || Wire::from_char(neighbors.2).is_some_and(|wire| !wire.connects_to().contains(&Down)),
        neighbors.3 == '#'
            || Wire::from_char(neighbors.3).is_some_and(|wire| !wire.connects_to().contains(&Up)),
    );

    let forced = (
        Wire::from_char(neighbors.0).is_some_and(|wire| wire.connects_to().contains(&Right)),
        Wire::from_char(neighbors.1).is_some_and(|wire| wire.connects_to().contains(&Left)),
        Wire::from_char(neighbors.2).is_some_and(|wire| wire.connects_to().contains(&Down)),
        Wire::from_char(neighbors.3).is_some_and(|wire| wire.connects_to().contains(&Up)),
    );

    const ALL_WIRES: [Wire; 6] = [Wire::H, Wire::V, Wire::TL, Wire::TR, Wire::BL, Wire::BR];
    for possible_wire in ALL_WIRES {
        let connects_to = possible_wire.connects_to2();
        if connects_to == forced {
            return Some(possible_wire.to_char());
        }
        let (l, r, u, d) = connects_to;
        let wire_banned = (!l, !r, !u, !d);
        if wire_banned == banned {
            return Some(possible_wire.to_char());
        }
    }
    None
}

fn print_grid(grid: &Grid) {
    for r in 0..grid.len() {
        (0..grid[0].len()).for_each(|c| {
            print!("{}", grid[r][c]);
        });
        println!();
    }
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

    // #[test]
    // fn test_part_one() {
    //     let ans = part01(INPUT).unwrap();
    //     assert_eq!(0, ans);
    // }
    //
    // #[test]
    // fn test_part_two() {
    //     let ans = part02(INPUT).unwrap();
    //     assert_eq!(0, ans);
    // }
}
