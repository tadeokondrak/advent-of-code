#![feature(test)]
use std::{
    collections::HashSet,
    io::{self, Read},
};
use util::{Grid, point};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input = input.trim();
    let parsed = parse(&input);
    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed));
}

fn parse(input: &str) -> Grid<bool> {
    Grid::parse(input.trim(), |x| x == '#')
}

fn part1(grid: &Grid<bool>) -> i64 {
    let mut count = 0;
    for x in 0..grid.width as i32 {
        for y in 0..grid.height as i32 {
            if grid.get(point(x, y)).copied().unwrap() {
                for size in 1.. {
                    let pts = [
                        point(x + size, y),
                        point(x, y + size),
                        point(x + size, y + size),
                    ];
                    if pts.iter().all(|pt| grid.get(*pt) == None) {
                        break;
                    }
                    if pts.iter().all(|pt| grid.get(*pt) == Some(&true)) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn part2(grid: &Grid<bool>) -> i64 {
    const ARBITRARY_CONSTANT: i32 = 97;
    let mut found = HashSet::new();
    for x in 0..grid.width as i32 {
        for y in 0..grid.height as i32 {
            for size in 1..grid.width as i32 {
                for skew in 0..=ARBITRARY_CONSTANT {
                    let pts = [
                        point(x + skew, y),
                        point(x + size, y + skew),
                        point(x, y + size - skew),
                        point(x + size - skew, y + size),
                    ];

                    //if pts.iter().all(|pt| matches!(grid.get(*pt), Some(&_))) {
                    //    eprintln!("{newgrid:?}");
                    //}
                    if pts.iter().all(|pt| grid.get(*pt) == Some(&true)) {
                        let mut newgrid = Grid::new(grid.width, grid.height);
                        for ele in pts.iter() {
                            if let Some(p) = newgrid.get_mut(*ele) {
                                *p = true;
                            }
                        }
                        found.insert(newgrid);
                    }
                }
            }
        }
    }
    found.len() as i64
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;

    const TEST_INPUT: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(TEST_INPUT)), 30);
        assert_eq!(
            part1(&parse(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )),
            5
        );
    }

    #[test]
    fn test_part2() {
        let cases = [
            "#...#
.....
.....
.....
#...#",
            ".#...
....#
.....
#....
...#.",
            "..#..
.....
#...#
.....
..#..",
            "....#..
.......
#......
.......
......#
.......
..#....",
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            "#.###
.##.#
##.##
.#.#.
.##.#",
            "#######
#######
#######
#######
#######
#######
#######",
        ];
        let counts = [1, 1, 1, 1, 6, 6, 5, 196];
        for (case, count) in cases.iter().copied().zip(counts.iter().copied()).skip(3) {
            assert_eq!(part2(&parse(case)), count, "\n{case}");
        }
    }

    #[bench]
    fn parsing(b: &mut test::Bencher) {
        let input = std::fs::read_to_string("input").unwrap();
        b.iter(|| drop(test::black_box(parse(&input))));
    }

    #[bench]
    fn real_p1(b: &mut test::Bencher) {
        let input = std::fs::read_to_string("input").unwrap();
        let parsed = parse(&input);
        b.iter(|| assert_eq!(part1(test::black_box(&parsed)), 281));
    }

    #[bench]
    fn real_p2(b: &mut test::Bencher) {
        let input = std::fs::read_to_string("input").unwrap();
        let parsed = parse(&input);
        b.iter(|| assert_eq!(part2(test::black_box(&parsed)), 944));
    }
}
