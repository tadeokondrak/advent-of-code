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

fn index_to_color(index: usize) -> char {
    b"roygbv"[index % 6] as char
}

fn color_to_index(color: char) -> usize {
    b"roygbv"
        .iter()
        .copied()
        .position(|d| color == d as char)
        .unwrap()
}

fn advance(position: usize, instruction_color: char) -> usize {
    (0..6)
        .cycle()
        .skip(position)
        .take(6)
        .map(index_to_color)
        .position(|waypoint| waypoint == instruction_color)
        .map(|count| if count == 0 { 6 } else { count })
        .unwrap()
}

fn part1(input: &[char]) -> usize {
    input.into_iter().fold(0, |position, &instruction| {
        position + advance(position, instruction)
    })
}

fn part2(input: &[char]) -> usize {
    let mut position = 0;
    let mut counts = [0usize; 6];
    for &x in input {
        counts[color_to_index(x)] += 1;
    }
    while counts.iter().any(|&count| count > 0) {
        let best_color_index;
        (best_color_index, position) = counts
            .iter()
            .enumerate()
            .filter(|&(_, &v)| v > 0)
            .map(|(color_index, _)| {
                let new_position = position + advance(position, index_to_color(color_index));
                (color_index, new_position)
            })
            .max_by_key(|&(_, position)| position)
            .unwrap();
        counts[best_color_index] -= 1;
    }
    position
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
