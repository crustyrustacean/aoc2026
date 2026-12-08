//! Day 6 — Obscured Airfield.
//!
//! Jeff writes the solution. This file is scaffolding only: an entry
//! point, the input contract, and an example gate that is currently
//! failing on purpose.

use common::read_input;
use std::collections::HashMap;

#[derive(Debug, Default)]
struct Wires {
    connections: HashMap<u64, Vec<u64>>,
}

impl Wires {
    /// Record that 'a' and 'b' are wired together.
    /// Must be askable in either order afterwards.
    fn connect(&mut self, a: u64, b: u64) {
        todo!()
    }

    /// The lights one wire away from 'light'.
    fn neighbors(&self, light: u64) -> &[u64] {
        todo!()
    }
}

fn parse_wires(input: &str) -> Wires {
    let raw_wires = input.lines().collect::<Vec<&str>>();
    for raw_wire in raw_wires {
        let Some((light, list)) = raw_wire.split_once('-') else {
            continue;
        };
        println!("light = {:?}, list = {:?}", light, list);
        for id in list.split(',') {
            println!("     id = {:?}", id);
        }
    }

    Wires::default()
}

fn part1(input: &str) -> u64 {
    let wires = parse_wires(input);
    println!("{:?}", wires);

    0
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
}
