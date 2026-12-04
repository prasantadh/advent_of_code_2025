use crate::Solution;
use std::fs;

pub struct Part1;
pub struct Part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl From<u8> for Color {
    fn from(value: u8) -> Self {
        match value {
            b'r' => Color::Red,
            b'o' => Color::Orange,
            b'y' => Color::Yellow,
            b'g' => Color::Green,
            b'b' => Color::Blue,
            b'v' => Color::Violet,
            b'?' => Color::Any,
            _ => unreachable!("oops! encountered an unexpected color"),
        }
    }
}

fn minsequence(barcode: &[Color]) -> i64 {
    for bucket_size in 1..(barcode.len() + 1) {
        if barcode
            .iter()
            .enumerate()
            .filter_map(|(i, color)| match color {
                Color::Any => None,
                _ => Some((i % bucket_size, color)),
            })
            .try_fold(vec![Color::Any; bucket_size], |mut acc, (i, &color)| {
                if acc[i] == Color::Any || acc[i] == color {
                    acc[i] = color;
                    Ok(acc)
                } else {
                    Err(())
                }
            })
            .is_ok()
        {
            return bucket_size as i64;
        }
    }
    unreachable!()
}

fn sum_minimum_sequence(barcodes: Vec<Vec<Color>>) -> i64 {
    let mut answer = 0;
    for barcode in barcodes.iter() {
        answer += minsequence(barcode);
    }
    answer
}

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        let barcodes = read_input(filename);
        sum_minimum_sequence(barcodes)
    }
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        let barcodes = read_input(filename);
        minsequence(&barcodes.iter().flatten().copied().collect::<Vec<Color>>())
    }
}

fn parse(input: &str) -> Vec<Vec<Color>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().bytes().map(Color::from).collect())
        .collect()
}

fn read_input(filename: &str) -> Vec<Vec<Color>> {
    parse(&fs::read_to_string(filename).expect(&format!("the {filename} to be present")))
}

/* The code below was generated with help from Claude
 * when asked to suggest what the haskell style of code
 * would look like for the challenge.
 * I quite liked it so wanted to keep it.
 * But the tests are hooked in after the fact that the problem was solved
 * and might fails for others.
 */
pub struct HaskellyPart1;

fn merge(mut acc: Vec<Color>, chunk: &[Color]) -> Option<Vec<Color>> {
    for (slot, &color) in acc.iter_mut().zip(chunk) {
        match (*slot, color) {
            (_, Color::Any) => {}
            (Color::Any, c) => *slot = c,
            (s, c) if s != c => return None,
            _ => {}
        }
    }
    Some(acc)
}

fn min_instructions(barcode: &[Color]) -> usize {
    (1..=barcode.len())
        .find(|&p| {
            barcode
                .chunks(p)
                .try_fold(vec![Color::Any; p], merge)
                .is_some()
        })
        .unwrap_or(0)
}

impl Solution for HaskellyPart1 {
    fn solve(&self, filename: &str) -> i64 {
        read_input(filename)
            .iter()
            .map(|b| min_instructions(b) as i64)
            .sum()
    }
}

#[test]
fn test_haskelly_part1_works() {
    let solver = HaskellyPart1;
    let answer = solver.solve("data/day4/sample0.txt");
    assert_eq!(answer, 7947)
}

pub struct HaskellyPart2;
impl Solution for HaskellyPart2 {
    fn solve(&self, filename: &str) -> i64 {
        min_instructions(&read_input(filename).concat()) as i64
    }
}

#[test]
fn test_haskelly_part2_works() {
    let solver = HaskellyPart2;
    let answer = solver.solve("data/day4/sample0.txt");
    assert_eq!(answer, 1759)
}
