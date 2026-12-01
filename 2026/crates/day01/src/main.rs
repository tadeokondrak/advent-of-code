#![feature(test)]
use std::{
    collections::HashMap,
    io::{self, Read},
};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input = input.trim();
    let parsed = parse(&input);
    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed));
}

fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn solve(input: &[i64], mut cmp: impl FnMut(i64) -> i64) -> i64 {
    let mut uniq_counts = input
        .iter()
        .fold(HashMap::new(), |mut counts: HashMap<i64, i64>, &x| {
            *counts.entry(x).or_default() += 1;
            counts
        })
        .into_iter()
        .collect::<Vec<(i64, i64)>>();
    uniq_counts.sort_by_key(|&(_, b)| cmp(b));
    uniq_counts
        .iter()
        .copied()
        .take(3)
        .map(|(a, _)| a)
        .product()
}

fn part1(input: &[i64]) -> i64 {
    solve(input, &mut |x: i64| -x)
}

fn part2(input: &[i64]) -> i64 {
    solve(input, &mut |x: i64| x)
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(TEST_INPUT)), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(TEST_INPUT)), 193050);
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
        b.iter(|| assert_eq!(part1(test::black_box(&parsed)), 399060480));
    }

    #[bench]
    fn real_p2(b: &mut test::Bencher) {
        let input = std::fs::read_to_string("input").unwrap();
        let parsed = parse(&input);
        b.iter(|| assert_eq!(part2(test::black_box(&parsed)), 539944710));
    }
}
