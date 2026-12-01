use std::collections::HashMap;
use std::fs;

use crate::Solution;

pub struct Part1;
pub struct Part2;

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        let mut frequencies = count_frequencies(&read_input(filename));
        frequencies.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        frequencies.iter().take(3).map(|(n, _)| *n as i64).product()
    }
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        let mut frequencies = count_frequencies(&read_input(filename));
        frequencies.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        frequencies.iter().take(3).map(|(n, _)| *n as i64).product()
    }
}

fn count_frequencies(numbers: &[u32]) -> Vec<(u32, usize)> {
    numbers
        .iter()
        .fold(HashMap::new(), |mut counts, &number| {
            *counts.entry(number).or_insert(0usize) += 1;
            counts
        })
        .into_iter()
        .collect()
}

fn read_input(filename: &str) -> Vec<u32> {
    fs::read_to_string(filename)
        .unwrap_or_else(|_| panic!("Should have been able to read {} as input file", filename))
        .trim()
        .split("\n")
        .filter_map(|number| number.trim().parse().ok())
        .collect()
}
