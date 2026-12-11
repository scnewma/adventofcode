use std::{collections::HashMap, str::FromStr};

use anyhow::{Context, bail};

pub fn run(input: &str) -> anyhow::Result<crate::SolveInfo> {
    Ok(crate::SolveInfo {
        part01: part01(input)?.to_string(),
        part02: part02(input)?.to_string(),
    })
}

pub fn part01(input: &str) -> anyhow::Result<isize> {
    let stmts = parse(input);
    let mut scope = HashMap::new();
    scope.insert("acc".to_owned(), 2026);
    for stmt in stmts {
        if let Some(new) = eval(stmt, &scope) {
            scope.insert("acc".to_owned(), new);
        }
    }
    scope.get("acc").copied().context("this is really bad")
}

pub fn part02(_input: &str) -> anyhow::Result<usize> {
    Ok(0)
}

type Var = String;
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
    Var(Var),
    If { cond: Cond, then: Box<Expr> },
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn var_or_num(s: &str) -> Option<Self> {
        match s.chars().next()? {
            '0'..='9' | '-' => Some(Self::Num(s.parse().ok()?)),
            'a'..='z' | 'A'..='Z' => Some(Self::Var(s.to_owned())),
            _ => None,
        }
    }
}

fn parse(input: &str) -> Vec<Expr> {
    let mut exprs = Vec::new();
    for line in input.lines() {
        let mut words = line.split_whitespace().skip(2);
        let lhs = Expr::var_or_num(words.next().unwrap()).unwrap();
        let op = words.next().unwrap();
        let rhs = Expr::var_or_num(words.next().unwrap()).unwrap();

        let mut expr = match op {
            "+" => Expr::Add(Box::new(lhs), Box::new(rhs)),
            "-" => Expr::Sub(Box::new(lhs), Box::new(rhs)),
            _ => panic!("invalid op {op}"),
        };

        match words.next() {
            Some("if") => {
                let lhs = Expr::var_or_num(words.next().unwrap()).unwrap();
                let cmp: Cmp = words.next().unwrap().parse().unwrap();
                let rhs = Expr::var_or_num(words.next().unwrap()).unwrap();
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

fn eval(expr: Expr, scope: &HashMap<String, Number>) -> Option<Number> {
    match expr {
        Expr::Num(n) => Some(n),
        Expr::Var(v) => {
            if let Some(n) = scope.get(&v) {
                Some(*n)
            } else {
                panic!("unbound variable {v}");
            }
        }
        Expr::If { cond, then } => {
            let lhs = eval(*cond.lhs, scope);
            let rhs = eval(*cond.rhs, scope);
            let proceed = match cond.cmp {
                Cmp::Lt => lhs < rhs,
                Cmp::Gt => lhs > rhs,
            };

            if proceed { eval(*then, scope) } else { None }
        }
        Expr::Add(lhs, rhs) => Some(eval(*lhs, scope).unwrap() + eval(*rhs, scope).unwrap()),
        Expr::Sub(lhs, rhs) => Some(eval(*lhs, scope).unwrap() - eval(*rhs, scope).unwrap()),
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
