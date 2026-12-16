// src/main.rs

use common::read_input;

#[derive(Debug)]
struct Part1 {
    output: u64,
}

#[derive(Debug)]
struct Part2 {
    output: u64,
}

impl std::fmt::Display for Part1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Three most common IDs: {}", self.output)
    }
}

impl std::fmt::Display for Part2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Product of the three least common IDs: {}", self.output)
    }
}

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

fn count_of(ids: &[u64], target: u64) -> usize {
    let mut count = 0;
    for id in ids.into_iter() {
        if *id == target {
            count += 1
        }
    }

    count
}

fn distinct_ids(ids: &[u64]) -> Vec<u64> {
    let mut distinct: Vec<u64> = Vec::new();
    for id in ids.into_iter() {
        if !distinct.contains(id) {
            distinct.push(*id)
        }
    }

    distinct
}

fn id_count_pairs(ids: &[u64]) -> Vec<(u64, usize)> {
    let mut pairs: Vec<(u64, usize)> = Vec::new();
    for id in distinct_ids(ids) {
        pairs.push((id, count_of(&ids, id)))
    }

    pairs
}

fn parse_ids(input: &str) -> Vec<u64> {
    let mut ids: Vec<u64> = Vec::new();
    for line in input.lines() {
        let id = match line.trim().parse::<u64>() {
            Ok(i) => i,
            Err(_) => continue,
        };
        ids.push(id)
    }
    ids
}

fn part1(input: &str) -> Part1 {
    let ids = parse_ids(input);
    let mut pairs = id_count_pairs(&ids);
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    let output = pairs[0].0 * pairs[1].0 * pairs[2].0;

    Part1 { output }
}

fn part2(input: &str) -> Part2 {
    let ids = parse_ids(input); // stage 1 [DONE]             // stage 2 [DONE]
    let mut pairs = id_count_pairs(&ids);
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    let output = pairs[0].0 * pairs[1].0 * pairs[2].0;

    Part2 { output }
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_1.txt")?;
    println!("{}", part1(&raw_input));
    println!("{}", part2(&raw_input));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "57\r\n\
                          57\r\n\
                          55\r\n\
                          57\r\n\
                          76\r\n\
                          78\r\n\
                          57\r\n\
                          45\r\n\
                          43\r\n\
                          78\r\n\
                          43\r\n\
                          76\r\n\
                          43\r\n\
                          78\r\n\
                          57\r\n\
                          45\r\n\
                          57\r\n\
                          76\r\n\
                          43\r\n\
                          43\r\n\
                          76";

    #[test]
    fn read_input_works() {
        let raw = get_raw_input("inputs/day_1.txt").unwrap();
        assert_eq!(raw.lines().count(), 2010, "real input has 2010 lines");
    }

    #[test]
    fn parse_ids_reads_simple_list() {
        assert_eq!(parse_ids("57\n55"), vec![57, 55]);
    }

    #[test]
    fn parse_ids_handles_trailing_newline() {
        assert_eq!(parse_ids("57\n55\n"), vec![57, 55]);
    }

    #[test]
    fn parse_ids_strips_carriage_returns() {
        assert_eq!(parse_ids("57\r\n55\r\n"), vec![57, 55]);
    }

    #[test]
    fn parse_ids_ignores_blank_lines() {
        assert_eq!(parse_ids("57\n\n55\n"), vec![57, 55]);
    }

    #[test]
    fn count_of_finds_repeats() {
        // Arranged directly as a Vec -- counting doesn't need parsing.
        let ids = vec![57, 55, 57, 57, 90];
        assert_eq!(count_of(&ids, 57), 3);
        assert_eq!(count_of(&ids, 55), 1);
        assert_eq!(count_of(&ids, 90), 1);
    }

    #[test]
    fn count_of_returns_zero_for_absent_id() {
        let ids = vec![57, 55];
        assert_eq!(count_of(&ids, 42), 0);
    }

    #[test]
    fn distinct_ids_keeps_first_appearance_order() {
        let ids = vec![57, 55, 57, 90, 55];
        assert_eq!(distinct_ids(&ids), vec![57, 55, 90]);
    }

    #[test]
    fn distinct_ids_of_empty_is_empty() {
        assert_eq!(distinct_ids(&[]).len(), 0);
    }

    #[test]
    fn id_count_pairs_matches_the_hand_trace() {
        let ids = vec![57, 55, 57, 57, 90];
        assert_eq!(id_count_pairs(&ids), vec![(57, 3), (55, 1), (90, 1)]);
    }

    #[test]
    fn id_count_pairs_of_single_id_counts_it() {
        assert_eq!(id_count_pairs(&[42]), vec![(42, 1)]);
    }

    #[test]
    fn id_count_pairs_of_empty_is_empty() {
        assert_eq!(id_count_pairs(&[]).len(), 0);
    }

    #[test]
    fn part1_solves_the_published_example() {
        assert_eq!(part1(SAMPLE).to_string(), "Three most common IDs: 186276");
    }

    #[test]
    fn part2_solves_the_published_example() {
        assert_eq!(
            part2(SAMPLE).to_string(),
            "Product of the three least common IDs: 193050"
        );
    }
}
