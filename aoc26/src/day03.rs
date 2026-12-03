pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let trees = Trees::new(input);

    let mut squares = 0;
    for &(row, col) in trees.locations.iter() {
        for size in 1..trees.width - row.max(col) {
            if trees.contains([
                (row + size, col),
                (row, col + size),
                (row + size, col + size),
            ]) {
                squares += 1;
            }
        }
    }
    Ok(squares)
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let trees = Trees::new(input);

    // for every pair of trees (a, b) check if the other side of the square exists
    let mut squares = 0;
    for (i, &(ar, ac)) in trees.locations.iter().enumerate() {
        for &(br, bc) in &trees.locations[i + 1..] {
            if br == ar || bc < ac {
                continue;
            }
            let (dr, dc) = (br - ar, bc - ac);
            if ar < dc || bc + dr >= trees.width {
                continue;
            }
            if trees.contains([(ar - dc, ac + dr), (br - dc, bc + dr)]) {
                squares += 1;
            }
        }
    }
    Ok(squares)
}

struct Trees<'a> {
    bytes: &'a [u8],
    width: usize,
    locations: Vec<(usize, usize)>,
}

impl<'a> Trees<'a> {
    fn new(input: &'a str) -> Trees<'a> {
        let bytes = input.as_bytes();
        let width = bytes.iter().position(|&b| b == b'\n').unwrap();
        let stride = width + 1;
        let locations: Vec<(usize, usize)> = bytes
            .iter()
            .enumerate()
            .filter(|&(_, &b)| b == b'#')
            .map(|(i, _)| (i / stride, i % stride))
            .collect();

        Self {
            bytes,
            width,
            locations,
        }
    }

    fn contains(&self, positions: impl IntoIterator<Item = (usize, usize)>) -> bool {
        let stride = self.width + 1;
        positions
            .into_iter()
            .all(|(row, col)| self.bytes[row * stride + col] == b'#')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day03.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(270, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(821, ans);
    }
}
