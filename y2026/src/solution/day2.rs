use core::{convert::From, iter::Iterator};
use std::{
    fs,
    ops::{Index, IndexMut, Sub},
};

use crate::Solution;

pub struct Part1;
pub struct Part2;

const PATH: &str = "roygbv";

fn travel(instruction: &str) -> i64 {
    let mut answer = 0;
    let mut path = PATH.as_bytes().iter().cycle();
    path.next(); // we start by standing on red so it doesn't count
    for next in instruction.as_bytes().iter() {
        while let Some(waypoint) = path.next() {
            answer += 1;
            if waypoint == next {
                break;
            }
        }
    }
    answer
}

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        let instruction = read_input(filename);
        travel(&instruction)
    }
}

// for part 2, colors organized by the furthest they are from each other
#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
enum Color {
    Red = 0,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange, /*
            Red = 0,
            Orange,
            Yellow,
            Green,
            Blue,
            Violet,
                */
}

impl From<&u8> for Color {
    fn from(byte: &u8) -> Self {
        match byte {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

impl Sub for Color {
    type Output = isize;
    fn sub(self, rhs: Self) -> Self::Output {
        (rhs as isize) - (self as isize)
    }
}

#[derive(Debug, Default)]
struct ByColor([usize; 6]);

impl Index<Color> for ByColor {
    type Output = usize;
    fn index(&self, color: Color) -> &Self::Output {
        &self.0[color as usize]
    }
}

impl IndexMut<Color> for ByColor {
    fn index_mut(&mut self, c: Color) -> &mut Self::Output {
        &mut self.0[c as usize]
    }
}

fn rearrange(instruction: &str) -> i64 {
    let mut counts = ByColor::default();
    for color in instruction.as_bytes().iter().map(Color::from) {
        counts[color] += 1;
    }
    println!("{:?}", counts);
    // ^ gave [150, 197, 0, 262, 115, 258]
    let mut answer = 0;
    let mut prev = 0;
    for (i, &count) in counts.0.iter().enumerate() {
        if count != 0 {
            answer += (6 - (i - prev)) as i64 + 6 * (count as i64 - 1);
            prev = i
        }
    }
    answer
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        let instruction = read_input(filename);
        rearrange(&instruction)
    }
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename)
        .expect(&format!("{} is present as puzzle input", filename))
        .trim()
        .to_string()
}

#[test]
fn test_sample_input1_works() {
    assert_eq!(travel("roygbv"), 11);
}

#[test]
fn test_sample_input2_works() {
    assert_eq!(travel("vbgyor"), 30);
}

#[test]
fn test_sample_input3_works() {
    assert_eq!(travel("vvvvvv"), 35);
}

#[test]
fn test_part2_on_sample_input1() {
    assert_eq!(rearrange("rrbbyy"), 32)
}

#[test]
fn test_part2_on_sample_input2() {
    assert_eq!(rearrange("vrvbvg"), 33)
}

#[test]
fn test_part2_on_sample_input3() {
    assert_eq!(rearrange("groovyyoyo"), 55)
}

#[test]
fn test_part2_on_sample_input4() {
    assert_eq!(rearrange("roygbvroygbvroygbv"), 103);
}
