// src/main.rs

use common::read_input;

// ============================================================================
// DAY 1 — THE MAP (the whole solution as one continuous line)
//
//   raw text ──stage 1──▶ ids ──stage 2──▶ candidates
//             ──stage 3──▶ (id, count) pairs
//             ──stage 4──▶ pairs, biggest count first
//             ──stage 5──▶ multiply the top three IDs ──▶ one number
//
//   stage 1  parse_ids        [DONE, tested] text -> Vec<u64>
//   stage 2  distinct_ids     [DONE, tested] each value once
//   helper   count_of         [DONE, tested] how many of X?
//   stage 3  id_count_pairs   [DONE, tested — Jeff]  glue id to its count
//   stage 4  sort in part1    [DONE — Jeff]  biggest count first
//   stage 5  multiply in p1   [DONE — Jeff]  the IDs, not the counts
//             ──▶ ★ 9912526, accepted Dec 3. Every line Jeff's.
// ============================================================================

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

// ---------------------------------------------------------------------------
// THE MAP, helper:  ids + "how many of X?" ──▶ a number
// "Walk the list; tally matches of the target."  (your design, day 1)
// ---------------------------------------------------------------------------
/// How many times does `target` appear in `ids`?
fn count_of(ids: &[u64], target: u64) -> usize {
    let mut count = 0;
    for id in ids.into_iter() {
        if *id == target {
            count += 1
        }
    }

    count
}

// ---------------------------------------------------------------------------
// THE MAP, stage 2:  ids ──▶ candidates
// "Deal the cards into a new pile; skip any already in the pile."
// The pile IS the memory -- no second "seen" list needed. (your design, day 1)
// ---------------------------------------------------------------------------
/// The distinct IDs in `ids`, in order of first appearance.
fn distinct_ids(ids: &[u64]) -> Vec<u64> {
    let mut distinct: Vec<u64> = Vec::new();
    for id in ids.into_iter() {
        if !distinct.contains(id) {
            distinct.push(*id)
        }
    }

    distinct
}

// ---------------------------------------------------------------------------
// THE MAP, stage 3:  ids ──▶ (id, count) pairs
// [JEFF — TODO] Accumulator #4, the machinery you've written three times:
//   empty Vec, mut, loop, push, survive to the end.
// New cargo only: each push glues TWO facts — (candidate, its count) —
// because stage 4 sorts by the counts, but stage 5 multiplies the IDs.
//
//   ids = [57, 55, 57, 57, 90]  ->  [(57, 3), (55, 1), (90, 1)]
//
// The test `id_count_pairs_matches_the_hand_trace` asserts exactly this trace.
// ---------------------------------------------------------------------------
/// Each distinct ID in `ids`, glued to how many times it appears.
/// Order follows first appearance: [57, 55, 57, 90] -> [(57,1), (55,1), (90,1)]
fn id_count_pairs(ids: &[u64]) -> Vec<(u64, usize)> {
    let mut pairs: Vec<(u64, usize)> = Vec::new();
    for id in distinct_ids(ids) {
        pairs.push((id, count_of(&ids, id)))
    }

    pairs
}

// ---------------------------------------------------------------------------
// THE MAP, stage 1:  raw text ──▶ ids
// "Walk the lines; keep the ones that parse."  (your design, day 1)
// ---------------------------------------------------------------------------
/// Turns raw puzzle input into one ID per element.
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

fn part1(input: &str) -> u64 {
    let ids = parse_ids(input);
    let mut pairs = id_count_pairs(&ids);
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs[0].0 * pairs[1].0 * pairs[2].0
}

// ============================================================================
// PART 2 MAP — same pipeline, the question inverts: three LEAST common
//
//   ids ──id_count_pairs──▶ pairs        (stage 3 REUSED, no changes)
//       ──sort by count ASCENDING──▶     (the sort card, flipped:
//                                         a.1.cmp(&b.1) — swap the operands)
//       ──multiply three IDs──▶          (.0 again — the bottom three now)
//
//   THE TRAP: ties at the bottom. Turned out empty — bottom tier was clean;
//   the real bug was a DOUBLE sort flip (params renamed AND body flipped =
//   net zero). Rule: invert exactly ONE thing. Caught by part2's test.
//   ──▶ ★ accepted Dec 3. part2 = part1's pipeline, inverted tail.
// ============================================================================

fn part2(input: &str) -> u64 {
    let ids = parse_ids(input); // stage 1 [DONE]             // stage 2 [DONE]
    let mut pairs = id_count_pairs(&ids);
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    pairs[0].0 * pairs[1].0 * pairs[2].0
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

    /// The published example from the puzzle text, hardcoded as a fixture
    /// (was `inputs/day_1_sample.txt`). Kept byte-faithful to that file:
    /// CRLF line endings, no trailing newline.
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
        assert_eq!(
            raw.lines().count(),
            2010,
            "real input has 2010 lines"
        );
    }

    #[test]
    fn part1_solves_the_published_example() {
        // Expected value straight from the puzzle text: 76 * 57 * 43.
        assert_eq!(part1(SAMPLE), 186_276);
    }

    #[test]
    fn part2_solves_the_published_example() {
        // From part 2's text: least common are 45, 78, 55; 45*78*55 = 193050.
        // If this fails with a tie trouble, print pairs and count the bottom tier.
        assert_eq!(part2(SAMPLE), 193_050);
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
        // Your real input file is CRLF; `lines()` already handles it,
        // this test pins that behavior so a refactor can't quietly drop it.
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
        // The exact trace from our conversation:
        // ids = [57, 55, 57, 57, 90]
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
}
