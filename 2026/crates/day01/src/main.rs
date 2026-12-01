#![feature(test)]
use std::{
    cmp::Reverse,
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

fn part1(input: &[i64]) -> i64 {
    let mut input = input.to_vec();
    input.sort();
    let uniq = {
        let mut uniq = input.clone();
        uniq.dedup();
        uniq
    };
    let mut counts = uniq.clone().into_iter().map(|x| 0).collect::<Vec<_>>();
    for i in 0..uniq.len() {
        counts[i] = input.iter().filter(|&&x| x == uniq[i]).count();
    }
    let mut uniq_counts = uniq
        .iter()
        .copied()
        .map(|x| x as i64)
        .zip(counts.iter().copied().map(|x| x as i64))
        .collect::<Vec<(i64, i64)>>();
    uniq_counts.sort_by_key(|&(a, b)| Reverse(b));
    dbg!(&uniq_counts);
    uniq_counts[..3].iter().copied().map(|(a, b)| a).product()
}

fn part2(input: &[i64]) -> i64 {
    let mut input = input.to_vec();
    input.sort();
    let uniq = {
        let mut uniq = input.clone();
        uniq.dedup();
        uniq
    };
    let mut counts = uniq.clone().into_iter().map(|x| 0).collect::<Vec<_>>();
    for i in 0..uniq.len() {
        counts[i] = input.iter().filter(|&&x| x == uniq[i]).count();
    }
    let mut uniq_counts = uniq
        .iter()
        .copied()
        .map(|x| x as i64)
        .zip(counts.iter().copied().map(|x| x as i64))
        .collect::<Vec<(i64, i64)>>();
    uniq_counts.sort_by_key(|&(a, b)| b);
    dbg!(&uniq_counts);
    uniq_counts[..3].iter().copied().map(|(a, b)| a).product()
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
