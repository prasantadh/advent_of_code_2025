use crate::Solution;
use std::{
    collections::{HashMap, HashSet},
    fs,
    iter::successors,
};

pub struct Part1;
pub struct Part2;

type Light = i64;
type Wiring = HashMap<Light, HashSet<Light>>;

fn neighbours(wiring: &Wiring, light: Light) -> impl Iterator<Item = Light> + '_ {
    wiring.get(&light).into_iter().flatten().copied()
}

/* The frontiers of a breadth first search: each one is the set of lights
 * reachable in exactly n hops, paired with everything seen so far.
 * Unfolding stops when a frontier comes up empty, so the number of
 * frontiers past the source is the distance to the furthest light.
 */
fn frontiers(wiring: &Wiring, source: Light) -> impl Iterator<Item = HashSet<Light>> + '_ {
    successors(
        Some((HashSet::from([source]), HashSet::from([source]))),
        move |(seen, frontier)| {
            let next: HashSet<Light> = frontier
                .iter()
                .flat_map(|&light| neighbours(wiring, light))
                .filter(|light| !seen.contains(light))
                .collect();
            (!next.is_empty()).then(|| (seen.union(&next).copied().collect(), next))
        },
    )
    .map(|(_, frontier)| frontier)
}

fn eccentricity(wiring: &Wiring, source: Light) -> usize {
    frontiers(wiring, source).count() - 1
}

/* On a square grid the middle light is the one whose furthest neighbour
 * is as close as possible, i.e. the center of the graph.
 */
fn middle(wiring: &Wiring) -> Light {
    wiring
        .keys()
        .copied()
        .min_by_key(|&light| eccentricity(wiring, light))
        .expect("the manual to mention at least one light")
}

impl Solution for Part1 {
    fn solve(&self, filename: &str) -> i64 {
        middle(&read_input(filename))
    }
}

type Point = (i64, i64);
type Symmetry = fn(Point) -> Point;

/* The eight ways a square can sit on the lattice: four rotations,
 * each with and without a flip.
 */
const SYMMETRIES: [Symmetry; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-y, x),
    |(x, y)| (-x, -y),
    |(x, y)| (y, -x),
    |(x, y)| (y, x),
    |(x, y)| (-x, y),
    |(x, y)| (-y, -x),
    |(x, y)| (x, -y),
];

const ANCHORS: [(Light, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn shift((x, y): Point, (dx, dy): Point) -> Point {
    (x + dx, y + dy)
}

fn side(lights: usize) -> i64 {
    (1i64..)
        .find(|n| (n * n) as usize >= lights)
        .filter(|n| (n * n) as usize == lights)
        .expect("the lights to unfold into a square grid")
}

fn corners(wiring: &Wiring) -> impl Iterator<Item = Light> + '_ {
    wiring
        .iter()
        .filter(|(_, connections)| connections.len() == 2)
        .map(|(&light, _)| light)
}

fn distances(wiring: &Wiring, source: Light) -> HashMap<Light, i64> {
    frontiers(wiring, source)
        .enumerate()
        .flat_map(|(hops, frontier)| frontier.into_iter().map(move |light| (light, hops as i64)))
        .collect()
}

/* With one corner at the origin and another at (n-1, 0), a light at (x, y)
 * sits d = x + y hops from the first and e = (n-1-x) + y from the second,
 * so two breadth first searches pin down every coordinate at once.
 */
fn layout(wiring: &Wiring) -> HashMap<Light, Point> {
    let n = side(wiring.len());
    let origin = corners(wiring).min().expect("the grid to have corners");
    let from_origin = distances(wiring, origin);
    let across = corners(wiring)
        .filter(|corner| from_origin[corner] == n - 1)
        .min()
        .expect("a corner along the same side as the origin");
    let from_across = distances(wiring, across);
    from_origin
        .iter()
        .map(|(&light, &d)| {
            let e = from_across[&light];
            (light, ((d - e + n - 1) / 2, (d + e - n + 1) / 2))
        })
        .collect()
}

/* The lights with IDs 1, 2 and 3 name the orientation: the offset follows
 * from the first of them, and only one symmetry lands the other two.
 */
fn align(coordinates: &HashMap<Light, Point>, anchors: &[(Light, Point)]) -> (Symmetry, Point) {
    let placed = |symmetry: Symmetry, light: Light| symmetry(coordinates[&light]);
    SYMMETRIES
        .into_iter()
        .find_map(|symmetry| {
            let (light, target) = anchors[0];
            let (x, y) = placed(symmetry, light);
            let offset = (target.0 - x, target.1 - y);
            anchors
                .iter()
                .all(|&(light, target)| shift(placed(symmetry, light), offset) == target)
                .then_some((symmetry, offset))
        })
        .expect("one of the eight orientations to line up the anchors")
}

fn locate(wiring: &Wiring, anchors: &[(Light, Point)], light: Light) -> Point {
    let coordinates = layout(wiring);
    let (symmetry, offset) = align(&coordinates, anchors);
    shift(symmetry(coordinates[&light]), offset)
}

impl Solution for Part2 {
    fn solve(&self, filename: &str) -> i64 {
        let (x, y) = locate(&read_input(filename), &ANCHORS, 2026);
        println!("Coordinates: {x},{y}");
        0
    }
}

fn parse(input: &str) -> Wiring {
    input
        .trim()
        .lines()
        .flat_map(|line| {
            let (light, connections) = line
                .trim()
                .split_once('-')
                .expect("an id, a dash, then its connections");
            let light: Light = light.trim().parse().expect("the id to be a number");
            connections.split(',').map(move |other| {
                (
                    light,
                    other.trim().parse().expect("a connection to be a number"),
                )
            })
        })
        .flat_map(|(light, other)| [(light, other), (other, light)])
        .fold(Wiring::new(), |mut wiring, (light, other)| {
            wiring.entry(light).or_default().insert(other);
            wiring
        })
}

fn read_input(filename: &str) -> Wiring {
    parse(&fs::read_to_string(filename).expect(&format!("the {filename} to be present")))
}

#[cfg(test)]
const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

#[test]
fn connections_are_not_directional() {
    let wiring = parse("1-2,3");
    assert_eq!(wiring[&2], HashSet::from([1]));
    assert_eq!(wiring[&3], HashSet::from([1]));
    assert_eq!(wiring[&1], HashSet::from([2, 3]));
}

#[test]
fn eccentricity_measures_the_furthest_light() {
    /* 4--9--2
     * |  |  |
     * 1--6--5
     * |  |  |
     * 3--8--7
     */
    let wiring = parse(EXAMPLE);
    assert_eq!(eccentricity(&wiring, 6), 2);
    assert_eq!(eccentricity(&wiring, 9), 3);
    assert_eq!(eccentricity(&wiring, 4), 4);
}

#[test]
fn part1_works_on_the_example_manual() {
    assert_eq!(middle(&parse(EXAMPLE)), 6);
}

#[cfg(test)]
const EXAMPLE_ANCHORS: [(Light, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

#[test]
fn the_layout_is_a_square_lattice() {
    let coordinates = layout(&parse(EXAMPLE));
    let spread = |axis: fn(&Point) -> i64| {
        let mut values: Vec<i64> = coordinates.values().map(|point| axis(point)).collect();
        values.sort();
        values.dedup();
        values
    };
    assert_eq!(spread(|point| point.0), vec![0, 1, 2]);
    assert_eq!(spread(|point| point.1), vec![0, 1, 2]);
    assert_eq!(coordinates.len(), 9);
}

#[test]
fn the_anchors_land_where_the_manual_wants_them() {
    let wiring = parse(EXAMPLE);
    for (light, target) in EXAMPLE_ANCHORS {
        assert_eq!(locate(&wiring, &EXAMPLE_ANCHORS, light), target);
    }
}

#[test]
fn part2_works_on_the_example_manual() {
    assert_eq!(locate(&parse(EXAMPLE), &EXAMPLE_ANCHORS, 7), (12, 22));
    /* light 6 is the middle one, so it sits between the three anchors */
    assert_eq!(locate(&parse(EXAMPLE), &EXAMPLE_ANCHORS, 6), (11, 21));
}
