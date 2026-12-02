#![feature(test)]
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input = input.trim();
    let parsed = parse(&input);
    println!("Part 1: {}", part1(&parsed));
    println!("Part 2: {}", part2(&parsed));
}

fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

const ALPHABET: &[u8] = b"roygbv";

fn at(n: usize) -> char {
    return ALPHABET[n % 6] as char;
}

fn part1(input: &[char]) -> i64 {
    let mut pos = 0;
    let mut dist = 0;
    for &c in input {
        if c == at(pos) {
            pos += 6;
            dist += 6;
            continue;
        }
        while at(pos) != c {
            dist += 1;
            pos += 1;
        }
    }
    dist
}

fn part2(input: &[char]) -> i64 {
    let mut input = input.to_vec();
    let mut pos = 0;
    let mut dist = 0;
    while !input.is_empty() {
        let mut options = input
            .iter()
            .copied()
            .map(|c| {
                if c == at(pos) {
                    return (c, pos + 6, dist + 6);
                }
                let mut _pos = pos;
                let mut _dist = dist;
                while at(_pos) != c {
                    _dist += 1;
                    _pos += 1;
                }
                (c, _pos, _dist)
            })
            .collect::<Vec<_>>();
        options.sort_by_key(|(_, _, dist)| -dist);
        let (best_option, new_pos, new_dist) = options[0];
        input.swap_remove(input.iter().position(|&c| c == best_option).unwrap());
        pos = new_pos;
        dist = new_dist;
    }
    dist
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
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
        b.iter(|| assert_eq!(part1(test::black_box(&parsed)), 3701));
    }

    #[bench]
    fn real_p2(b: &mut test::Bencher) {
        let input = std::fs::read_to_string("input").unwrap();
        let parsed = parse(&input);
        b.iter(|| assert_eq!(part2(test::black_box(&parsed)), 6091));
    }
}
