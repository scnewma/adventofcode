use std::{fmt::Display, str::FromStr};

use anyhow::bail;

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<isize> {
    let stmts = parse(input);
    let mut acc = 2026;
    for stmt in stmts {
        if let Some(new) = eval(&stmt, acc) {
            acc = new;
        }
    }
    Ok(acc)
}

// foward with ranges
// MIN - MAX
// acc + X => MIN+X - MAX+X
// X - acc => (X-MAX) - (X-MIN)
// acc + X if acc < Y =>
//   for acc<Y => MIN+X - (Y-1)+X
//   for acc>=Y => Y-MAX
// acc + X if acc > Y =>
//   for acc>Y => (Y+1)+X - MAX+X
//   for acc<=Y => MIN - Y
// X - acc if acc < Y =>
//   for acc<Y => X-(Y-1) - X-MIN
//   for acc>=Y => Y - MAX
// X - acc if acc > Y =>
//   for acc>Y => (X-MAX) - (X-(Y+1))
//   for acc<=Y => MIN - Y

pub fn part02(input: &str) -> anyhow::Result<usize> {
    let stmts = parse(input);
    for stmt in stmts.iter().rev() {
        let mut next = vec![];
        for acc in accs {
            match &stmt {
                Expr::If { cond, then } => {
                    if !cond.eval(acc) {
                        next.push(acc);
                    }

                    let prev = match **then {
                        Expr::Add(rhs) => acc - rhs,
                        Expr::Sub(lhs) => lhs - acc,
                        _ => {
                            unreachable!("we don't support nested if statements around these parts")
                        }
                    };
                    if cond.eval(prev) {
                        next.push(prev);
                    }
                }
                // acc = acc[prev] + N
                // acc[prev] = acc - N
                Expr::Add(rhs) => {
                    next.push(acc - rhs);
                }
                // acc = N - acc[prev]
                // acc + acc[prev] = N
                // acc[prev] = N - acc
                Expr::Sub(lhs) => {
                    next.push(lhs - acc);
                }
            }
        }

        accs = next;
    }

    Ok(accs.len())
}

type Number = isize;

#[derive(Debug)]
struct Cond {
    cmp: Cmp,
    rhs: Number,
}

impl Cond {
    fn eval(&self, acc: isize) -> bool {
        match self.cmp {
            Cmp::Lt => acc < self.rhs,
            Cmp::Gt => acc > self.rhs,
        }
    }
}

impl Display for Cond {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let op = match self.cmp {
            Cmp::Lt => "<",
            Cmp::Gt => ">",
        };
        write!(f, "acc {op} {}", self.rhs)
    }
}

#[derive(Debug)]
enum Cmp {
    Lt,
    Gt,
}

impl FromStr for Cmp {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "<" => Ok(Cmp::Lt),
            ">" => Ok(Cmp::Gt),
            _ => bail!("{s} not a valid Cmp"),
        }
    }
}

#[derive(Debug)]
enum Expr {
    If { cond: Cond, then: Box<Expr> },
    Add(Number),
    Sub(Number),
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::If { cond, then } => write!(f, "{then} if {cond}"),
            Expr::Add(rhs) => write!(f, "acc + {rhs}"),
            Expr::Sub(lhs) => write!(f, "{lhs} - acc"),
        }
    }
}

fn parse(input: &str) -> Vec<Expr> {
    let mut exprs = Vec::new();
    for line in input.lines() {
        let mut words = line.split_whitespace().skip(2);
        let (lhs, op, rhs) = (
            words.next().unwrap(),
            words.next().unwrap(),
            words.next().unwrap(),
        );

        let mut expr = match op {
            // lhs is always acc in +
            "+" => Expr::Add(rhs.parse().unwrap()),
            // rhs is always acc in -
            "-" => Expr::Sub(lhs.parse().unwrap()),
            _ => panic!("invalid op {op}"),
        };

        match words.next() {
            Some("if") => {
                let (_, op, rhs) = (
                    words.next().unwrap(),
                    words.next().unwrap(),
                    words.next().unwrap(),
                );
                expr = Expr::If {
                    cond: Cond {
                        cmp: op.parse().unwrap(),
                        rhs: rhs.parse().unwrap(),
                    },
                    then: Box::new(expr),
                }
            }
            Some(w) => panic!("expected end of statement or if, got {w}"),
            None => (),
        }

        exprs.push(expr);
    }
    exprs
}

fn eval(expr: &Expr, acc: isize) -> Option<Number> {
    match expr {
        Expr::If { cond, then } => {
            if cond.eval(acc) {
                eval(then, acc)
            } else {
                None
            }
        }
        Expr::Add(rhs) => Some(acc + rhs),
        Expr::Sub(lhs) => Some(lhs - acc),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../inputs/day11.input.txt");

    #[test]
    fn test_part_one() {
        let ans = part01(INPUT).unwrap();
        assert_eq!(11223038, ans);
    }

    #[test]
    fn test_part_two() {
        let ans = part02(INPUT).unwrap();
        assert_eq!(0, ans);
    }
}
