use std::str::FromStr;

use anyhow::Context;
use fxhash::FxHashSet;
use itertools::Itertools;
use num::Integer;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<usize> {
    let mut btns = parse_buttons(input);
    btns.push(Button::Nop);

    let mut seen = FxHashSet::default();

    for perm in btns.iter().cycle().take(btns.len() * 3).permutations(3) {
        let n = perm.iter().fold(0, |acc, btn| btn.press(acc));
        seen.insert(n);
    }
    Ok(seen.into_iter().sum())
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let btns = parse_buttons(input);

    let mut seen = FxHashSet::default();

    let mut q = vec![0];
    while let Some(n) = q.pop() {
        if !seen.insert(n) {
            continue;
        }

        btns.iter().for_each(|btn| q.push(btn.press(n)));
    }
    Ok(seen.into_iter().sum())
}

#[derive(Debug, Copy, Clone)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
    Nop,
}

impl Button {
    fn press(&self, mut state: usize) -> usize {
        let res = match self {
            Button::Nop => state,
            Button::Number(n) => state * 10 + n,
            Button::Multiply(n) => state * n,
            Button::Divide(n) => state / n,
            Button::Replace(n, m) => {
                if *n == 0 && state == 0 {
                    return *m;
                }

                let mut res = 0;
                let mut place = 1;
                while state > 0 {
                    let (q, r) = state.div_rem(&10);
                    state = q;
                    res += place * if r == *n { *m } else { r };
                    place *= 10;
                }
                res
            }
            Button::Oct => {
                let mut res = 0;
                let mut place = 1;
                while state > 0 {
                    let (q, r) = state.div_rem(&8);
                    state = q;
                    res += place * r;
                    place *= 10;
                }
                res
            }
            Button::Bksp => state / 10,
        };
        if res > 9999 { state } else { res }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ctx = || format!("invalid button {s}");
        let to_usize = |c: char| c.to_digit(10).unwrap() as usize;

        let s = s.trim_start_matches('[').trim_end_matches(']');
        let mut chars = s.chars();
        let c = chars.next().with_context(ctx)?;
        let btn = match c {
            '*' => Button::Multiply(to_usize(chars.next().with_context(ctx)?)),
            '/' => Button::Divide(to_usize(chars.next().with_context(ctx)?)),
            'o' => Button::Oct,
            'b' => Button::Bksp,
            '0'..='9' => {
                let n = to_usize(c);

                match chars.next() {
                    Some('-') => {
                        chars.next().with_context(ctx)?; // skip >
                        let (lhs, rhs) = (n, to_usize(chars.next().with_context(ctx)?));
                        Button::Replace(lhs, rhs)
                    }
                    None => Button::Number(n),
                    _ => panic!("invalid button {s}"),
                }
            }
            _ => panic!("char {c} unhandled"),
        };
        Ok(btn)
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .flat_map(Button::from_str)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day05.input.txt");

    #[test]
    fn test_button_press() {
        fn test(s: &str) {
            let (expected, buttons) = s.split_once(": ").unwrap();
            let expected: usize = expected.parse().unwrap();
            let buttons = buttons.replace("]", "] ");
            let buttons = parse_buttons(&buttons);
            let result = buttons.iter().fold(0, |acc, btn| btn.press(acc));
            assert_eq!(expected, result, "{s}");
        }

        test("1: [9][oct][bksp]");
        test("2: [9][/2][/2]");
        test("4: [9][/2]");
        test("5: [9][oct][/2]");
        test("8: [9][*9][bksp]");
        test("9: [9]");
        test("11: [9][oct]");
        test("13: [9][oct][oct]");
        test("36: [9][/2][*9]");
        test("40: [9][*9][/2]");
        test("49: [9][9][/2]");
        test("81: [9][*9]");
        test("89: [9][*9][1->9]");
        test("99: [9][9]");
        test("119: [9][oct][9]");
        test("121: [9][*9][oct]");
        test("143: [9][9][oct]");
        test("729: [9][*9][*9]");
        test("819: [9][*9][9]");
        test("891: [9][9][*9]");
        test("999: [9][9][9]");
    }

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(27045, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(40365486, ans);
    }
}
