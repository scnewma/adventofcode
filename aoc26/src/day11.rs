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
    //         Expr::Add(lhs, rhs) => todo!(),
    //         Expr::Sub(lhs, rhs) => {
    //             if let Expr::Acc == *lhs {
    //
    //             } else {
    //
    //             }
    //         }
    //         _ => panic!(),
    //     }
    // }
    Ok(0)
}

type Number = isize;

#[derive(Debug)]
struct Cond {
    cmp: Cmp,
    lhs: Box<Expr>,
    rhs: Box<Expr>,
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
    Num(Number),
    Acc,
    If { cond: Cond, then: Box<Expr> },
    Add(Box<Expr>),
    Sub(Box<Expr>),
}

impl Expr {
    fn acc_or_num(s: &str) -> Option<Self> {
        match s.chars().next()? {
            '0'..='9' | '-' => Some(Self::Num(s.parse().ok()?)),
            'a'..='z' | 'A'..='Z' => Some(Self::Acc),
            _ => None,
        }
    }
}

fn parse(input: &str) -> Vec<Expr> {
    let mut exprs = Vec::new();
    for line in input.lines() {
        let mut words = line.split_whitespace().skip(2);
        let lhs = Expr::acc_or_num(words.next().unwrap()).unwrap();
        let op = words.next().unwrap();
        let rhs = Expr::acc_or_num(words.next().unwrap()).unwrap();

        let mut expr = match op {
            // lhs is always acc in +
            "+" => Expr::Add(Box::new(rhs)),
            // rhs is always acc in -
            "-" => Expr::Sub(Box::new(lhs)),
            _ => panic!("invalid op {op}"),
        };

        match words.next() {
            Some("if") => {
                let lhs = Expr::acc_or_num(words.next().unwrap()).unwrap();
                let cmp: Cmp = words.next().unwrap().parse().unwrap();
                let rhs = Expr::acc_or_num(words.next().unwrap()).unwrap();
                expr = Expr::If {
                    cond: Cond {
                        cmp,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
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
            let lhs = eval(*cond.lhs, acc);
            let rhs = eval(*cond.rhs, acc);
            let proceed = match cond.cmp {
                Cmp::Lt => lhs < rhs,
                Cmp::Gt => lhs > rhs,
            };

            if proceed { eval(*then, acc) } else { None }
        }
        Expr::Add(rhs) => Some(acc + eval(*rhs, acc).unwrap()),
        Expr::Sub(lhs) => Some(eval(*lhs, acc).unwrap() - acc),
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
