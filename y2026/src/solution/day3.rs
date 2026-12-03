use std::{collections::HashSet, fs};

use crate::Solution;

pub struct Part1;
pub struct Part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Location {
    Ground,
    Tree,
}

impl From<u8> for Location {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Self::Tree,
            b'.' => Self::Ground,
            _ => unreachable!(),
        }
    }
}
//
// #[derive(Debug, Clone)]
// struct Row(Vec<Location>);
// impl Row {
//     fn iter(&self) -> slice::Iter<'_, Location> {
//         self.0.iter()
//     }
// }
//
// impl FromIterator<Location> for Row {
//     fn from_iter<I: IntoIterator<Item = Location>>(iter: I) -> Self {
//         Self(iter.into_iter().collect())
//     }
// }
//
// struct Grid(Vec<Row>);
//
// impl Grid {
//     fn iter(&self) -> slice::Iter<'_, Row> {
//         self.0.iter()
//     }
// }
//
// impl FromIterator<Row> for Grid {
//     fn from_iter<I: IntoIterator<Item = Row>>(iter: I) -> Self {
//         Self(iter.into_iter().collect())
//     }
// }
//

fn count_squares(grid: Vec<Vec<Location>>) -> i64 {
    let mut answer = 0;
    for (rownum, row) in grid.iter().enumerate() {
        for i in 0..row.len() {
            for j in (i + 1)..row.len() {
                if row[i] == Location::Tree
                    && row[j] == Location::Tree
                    && rownum + (j - i) < grid.len()
                    && grid[rownum + (j - i)][i] == Location::Tree
                    && grid[rownum + (j - i)][j] == Location::Tree
                {
                    answer += 1
                }
            }
        }
    }
    answer
}

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        let grid = read_input(filename);
        count_squares(grid)
    }
}

fn count_rotated_squares(grid: Vec<Vec<Location>>) -> i64 {
    let mut lookup = HashSet::new();
    let mut adj_list = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            if *value == Location::Tree {
                lookup.insert((i as isize, j as isize));
                adj_list.push((i as isize, j as isize));
            }
        }
    }
    // assume four vertices
    // v0 . v1
    // .  .  .
    // v3 . v2
    // we will always encounter v0 first,
    // considering the second vertex as v1, we check if v2 and v3 are also in lookup
    // a length l is now broken into l1 and l2 under rotation
    let mut answer = 0;
    for i in 0..adj_list.len() {
        for j in (i + 1)..adj_list.len() {
            let (r0, c0) = adj_list[i];
            let (r1, c1) = adj_list[j];
            if c1 <= c0 {
                continue;
            }
            let l1 = (c1 - c0) as isize;
            let l2 = (r1 - r0) as isize;
            let v2 = (r1 + l1, c1 - l2);
            let v3 = (r0 + l1, c0 - l2);

            if lookup.contains(&v2) && lookup.contains(&v3) {
                answer += 1
            }
        }
    }
    answer
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        let grid = read_input(filename);
        count_rotated_squares(grid)
    }
}

fn parse(input: &str) -> Vec<Vec<Location>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().bytes().map(Location::from).collect())
        .collect()
}

fn read_input(filename: &str) -> Vec<Vec<Location>> {
    parse(&fs::read_to_string(filename).expect(&format!("the {filename} to be present")))
}

#[test]
fn part1_works_on_sample_input_0() {
    let grid = parse("#...#\n.....\n.....\n.....\n#...#");
    assert_eq!(count_squares(grid), 1);
}

#[test]
fn part1_works_on_sample_input_1() {
    let grid = parse(".#..#\n.....\n.....\n.#..#\n.....");
    assert_eq!(count_squares(grid), 1)
}

#[test]
fn part1_works_on_sample_input_2() {
    let grid = parse(
        ".....
.....
.##..
.##..
.....",
    );
    assert_eq!(count_squares(grid), 1);
}

#[test]
fn part1_works_on_sample_input_3() {
    let grid = parse(
        "#.###
.##.#
##.##
.#.#.
.##.#",
    );
    assert_eq!(count_squares(grid), 1);
}

#[test]
fn part1_works_on_sample_input_4() {
    let grid = parse(
        "#..#
.##.
.##.
#..#",
    );
    assert_eq!(count_squares(grid), 2);
}

#[test]
fn part1_works_on_sample_input_5() {
    let grid = parse(
        "#...#
.....
..#.#
.....
#.#.#",
    );
    assert_eq!(count_squares(grid), 2);
}

#[test]
fn part1_works_on_sample_input_6() {
    let grid = parse(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    );
    assert_eq!(count_squares(grid), 2);
}

#[test]
fn part1_works_on_sample_input_7() {
    let grid = parse(
        ".##..
.##.#
.....
#.##.
..##.",
    );
    assert_eq!(count_squares(grid), 2);
}

#[test]
fn part1_works_on_sample_input_8() {
    let grid = parse(
        "#.#.#
.....
#.#.#
.....
#.#.#",
    );
    assert_eq!(count_squares(grid), 5);
}

#[test]
fn part1_works_on_sample_input_9() {
    let grid = parse(
        "#####
#####
#####
#####
#####",
    );
    assert_eq!(count_squares(grid), 30);
}

#[test]
fn part2_works_on_sample_input_0() {
    let grid = parse(
        "#...#
.....
.....
.....
#...#",
    );
    assert_eq!(count_rotated_squares(grid), 1);
}

#[test]
fn part2_works_on_sample_input_1() {
    let grid = parse(
        ".#...
....#
.....
#....
...#.",
    );
    assert_eq!(count_rotated_squares(grid), 1);
}

#[test]
fn part2_works_on_sample_input_2() {
    let grid = parse(
        "..#..
.....
#...#
.....
..#..",
    );
    assert_eq!(count_rotated_squares(grid), 1);
}

#[test]
fn part2_works_on_sample_input_3() {
    let grid = parse(
        "....#..
.......
#......
.......
......#
.......
..#....",
    );
    assert_eq!(count_rotated_squares(grid), 1);
}
