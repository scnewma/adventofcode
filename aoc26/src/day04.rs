pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<usize> {
    Ok(input.lines().map(cost).sum())
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let barcode = input.replace('\n', "");
    Ok(cost(&barcode))
}

fn cost(barcode: &str) -> usize {
    let chars: Vec<_> = barcode.chars().collect();
    (1..=barcode.len())
        .find(|win_size| matches(&chars, *win_size))
        .expect("no answer found")
}

// compares non-overlapping windows of characters to verify that they are compatible.
// ?r?g?v??, 3
//   compares [?r?, g?v, ??]
//   transposed comparison:
//      [?g?] => g
//      [r??] => r
//      [?v?] => v
//
// Two non-wildcards that are not equal are not compatible
//   ?gr => incompatible
fn matches(chars: &[char], win_size: usize) -> bool {
    let mut chunks = chars.chunks(win_size);
    let mut mask = chunks.next().unwrap().to_vec();
    chunks.all(|window| {
        for (i, mc) in mask.iter_mut().enumerate() {
            let wc = *window.get(i).unwrap_or(&'?');
            if *mc == '?' {
                *mc = wc;
            } else if *mc != wc && wc != '?' {
                // incompatible character
                return false;
            }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day04.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(7835, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(1832, ans);
    }
}
