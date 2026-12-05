use crate::Solution;
use std::{collections::HashSet, fs, iter::once};

pub struct Part1;
pub struct Part2;

#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Number(i32),
    Multiply(i32),
    Div(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        let token = value.trim().trim_start_matches('[').trim_end_matches(']');
        match token {
            "oct" => Operation::Octal,
            "bksp" => Operation::Backspace,
            _ => {
                if let Some(rest) = token.strip_prefix('*') {
                    Operation::Multiply(rest.parse().expect("a number after *"))
                } else if let Some(rest) = token.strip_prefix('/') {
                    Operation::Div(rest.parse().expect("a number after /"))
                } else if let Some((from, to)) = token.split_once("->") {
                    Operation::Replace(
                        from.parse().expect("a number before ->"),
                        to.parse().expect("a number after ->"),
                    )
                } else {
                    Operation::Number(token.parse().expect("a number"))
                }
            }
        }
    }
}

impl Operation {
    fn apply(&self, value: i64) -> i64 {
        match *self {
            Operation::Number(n) if value == 0 => n as i64,
            Operation::Number(n) => value * 10 + n as i64,
            Operation::Multiply(n) => value * n as i64,
            Operation::Div(n) => value / n as i64,
            Operation::Replace(from, to) => format!("{value}")
                .replace(&format!("{from}"), &format!("{to}"))
                .parse()
                .expect("digits to be a number"),
            Operation::Octal => format!("{value:o}").parse().expect("digits to be a number"),
            Operation::Backspace => value / 10,
        }
    }
}

fn reachable(operations: &[Operation], presses: usize, value: i64) -> Vec<i64> {
    match presses {
        0 => vec![value],
        _ => {
            once(value)
                .chain(operations.iter().flat_map(|operation| {
                    reachable(operations, presses - 1, operation.apply(value))
                }))
                .collect()
        }
    }
}

fn sum_reachable(operations: Vec<Operation>, presses: usize) -> i64 {
    HashSet::<i64>::from_iter(reachable(&operations, presses, 0))
        .iter()
        .sum()
}

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        sum_reachable(read_input(filename), 3)
    }
}

fn press(operation: &Operation, value: i64, limit: i64) -> i64 {
    match operation.apply(value) {
        next if next > limit => value,
        next => next,
    }
}

fn saturate(operations: &[Operation], limit: i64, values: HashSet<i64>) -> HashSet<i64> {
    let next: HashSet<i64> = values
        .iter()
        .flat_map(|&value| {
            operations
                .iter()
                .map(move |operation| press(operation, value, limit))
        })
        .chain(values.iter().copied())
        .collect();
    if next.len() == values.len() {
        next
    } else {
        saturate(operations, limit, next)
    }
}

fn sum_displayable(operations: Vec<Operation>, digits: u32) -> i64 {
    saturate(&operations, 10i64.pow(digits) - 1, HashSet::from([0]))
        .iter()
        .sum()
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        sum_displayable(read_input(filename), 4)
    }
}

fn parse(input: &str) -> Vec<Operation> {
    input.split_whitespace().map(Operation::from).collect()
}

fn read_input(filename: &str) -> Vec<Operation> {
    parse(&fs::read_to_string(filename).expect(&format!("the {filename} to be present")))
}

#[test]
fn operations_behave_like_the_examples() {
    assert_eq!(Operation::from("[3]").apply(0), 3);
    assert_eq!(Operation::from("[3]").apply(3), 33);
    assert_eq!(Operation::from("[*11]").apply(0), 0);
    assert_eq!(Operation::from("[*11]").apply(123), 1353);
    assert_eq!(Operation::from("[/7]").apply(118), 16);
    assert_eq!(Operation::from("[/7]").apply(16), 2);
    assert_eq!(Operation::from("[1->8]").apply(101), 808);
    assert_eq!(Operation::from("[0->8]").apply(0), 8);
    assert_eq!(Operation::from("[oct]").apply(123), 173);
    assert_eq!(Operation::from("[oct]").apply(173), 255);
    assert_eq!(Operation::from("[bksp]").apply(26), 2);
    assert_eq!(Operation::from("[bksp]").apply(2), 0);
    assert_eq!(Operation::from("[bksp]").apply(0), 0);
}

#[test]
fn part1_works_on_the_example_buttons() {
    let operations = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
    assert_eq!(sum_reachable(operations, 3), 4268);
}

#[test]
fn part2_works_on_the_example_buttons() {
    let operations = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
    assert_eq!(sum_displayable(operations, 4), 35332647);
}

#[test]
fn one_press_reaches_every_button_once() {
    let operations = parse("[3] [*11] [bksp]");
    assert_eq!(sum_reachable(operations, 1), 3);
}
