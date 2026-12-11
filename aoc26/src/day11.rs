use std::str::FromStr;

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
        if let Some(new) = eval(stmt, acc) {
            acc = new;
        }
    }
    Ok(acc)
}

pub fn part02(input: &str) -> anyhow::Result<usize> {
    // let stmts = parse(input);
    // let mut acc = 2026;
    // for stmt in stmts {
    //     match stmt {
    //         Expr::If { cond, then } => todo!(),
    //         // acc = acc[prev] + N
    //         // acc[prev] = acc - N
    //         Expr::Add(rhs) => {
    //             acc = acc - eval(rhs, acc),
    //         }
    //         Expr::Sub(lhs) => {}
    //         _ => panic!(),
    //     }
    // }
    Ok(0)
}

type Number = isize;

#[derive(Debug)]
struct Cond {
    cmp: Cmp,
    rhs: Number,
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
    Acc,
    Num(Number),
    If { cond: Cond, then: Box<Expr> },
    Add(Number),
    Sub(Number),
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

fn eval(expr: Expr, acc: isize) -> Option<Number> {
    match expr {
        Expr::Num(n) => Some(n),
        Expr::Acc => Some(acc),
        Expr::If { cond, then } => {
            let proceed = match cond.cmp {
                Cmp::Lt => acc < cond.rhs,
                Cmp::Gt => acc > cond.rhs,
            };

            if proceed { eval(*then, acc) } else { None }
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
