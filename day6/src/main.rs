//! Day 6 — Obscured Airfield.
//!
//!   text ──parse_wires──▶ Wires ──farthest_ring──▶ a score per light
//!        ──smallest score──▶ the light in the middle
//!
//!   Wires            [Jeff] a lookup table: light → the lights wired to it.
//!                            connect() is UNDIRECTED by design — one wire,
//!                            two arrows, so the caller never thinks about it.
//!   parse_wires      [Jeff, solo] two cuts: split_once('-'), then split(',')
//!   farthest_ring    [Jeff] frontier BFS: rings from a start light until
//!                            they run out; the ring count IS the distance
//!                            to the farthest light.
//!   part1            [Jeff] score every light, keep the smallest.
//!             ──▶ ★ 1500, accepted Dec 9.

use common::read_input;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default)]
struct Wires {
    connections: HashMap<u64, Vec<u64>>,
}

impl Wires {
    /// Record that 'a' and 'b' are wired together.
    /// Must be askable in either order afterwards.
    fn connect(&mut self, a: u64, b: u64) {
        self.connections.entry(a).or_default().push(b);
        self.connections.entry(b).or_default().push(a);
    }

    /// The lights one wire away from 'light'.
    fn neighbors(&self, light: u64) -> &[u64] {
        self.connections.get(&light).map_or(&[], |v| v)
    }
}

fn parse_wires(input: &str) -> Wires {
    let mut wires = Wires::default();
    for raw_wire in input.lines() {
        let Some((light, list)) = raw_wire.split_once('-') else {
            continue;
        };

        for id in list.split(',') {
            wires.connect(light.parse::<u64>().unwrap(), id.parse::<u64>().unwrap());
        }
    }

    wires
}

fn farthest_ring(wires: &Wires, start: u64) -> u64 {
    let mut pile = HashSet::from([start]);
    let mut frontier = HashSet::from([start]);
    let mut ring = 0;

    loop {
        let mut next: HashSet<u64> = HashSet::new();
        for light in &frontier {
            for n in wires.neighbors(*light) {
                if !pile.contains(n) {
                    next.insert(*n);
                }
            }
        }

        if next.is_empty() {
            return ring;
        }

        pile.extend(next.iter());
        frontier = next;
        ring += 1;
    }
}

fn part1(input: &str) -> u64 {
    let wires = parse_wires(input);
    let mut best_light = 0;
    let mut best_ring = u64::MAX;
    for light in wires.connections.keys() {
        let score = farthest_ring(&wires, *light);
        if score < best_ring {
            best_ring = score;
            best_light = *light;
        }
    }

    best_light
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_6.txt")?;
    println!("{}", part1(&raw_input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's own example. The published answer is 6.
    const EXAMPLE: &str = "7-8\n\
                           6-9,8\n\
                           1-4,6\n\
                           5-7,6,2\n\
                           9-2,4\n\
                           3-1\n\
                           8-3";

    #[test]
    fn example_middle_light_is_6() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn parse_wires_records_each_line() {
        let wires = parse_wires(EXAMPLE);
        assert!(wires.neighbors(5).contains(&7));
    }

    #[test]
    fn connect_is_askable_in_either_direction() {
        let mut wires = Wires::default();
        wires.connect(8, 3);
        assert!(wires.neighbors(8).contains(&3));
        assert!(wires.neighbors(3).contains(&8));
    }

    #[test]
    fn farthest_ring_from_6_is_2() {
        let wires = parse_wires(EXAMPLE);
        assert_eq!(farthest_ring(&wires, 6), 2);
    }
}
