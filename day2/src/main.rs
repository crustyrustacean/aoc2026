// src/main.rs

use common::read_input;

// ============================================================================
// DAY 2 — THE MAP
//
//   input is (probably) one line of letters: the robot's program.
//   waypoint strip: r o y g b v repeating forever. THE INFINITY IS FREE:
//   the track is just the const STRIP; strip-index i wraps via % 6.
//   question: total distance walked, following "go to next <color>" per letter.
//
//   stages (Jeff's model, Jeff's names):
//   [x] parse_program   input text -> clean program string          [DONE]
//   [x] model           Waypoint enum + Robot {position, odometer}  [DONE]
//   [x] STRIP           the track as a const — infinity for free    [DONE]
//   [x] walk_one        robot + instruction color -> steps taken
//                       (search door — Jeff's own loop; counter placed
//                        WITH the hop after a test caught the 0-hop bug)
//   [x] part1           walk every letter, sum via the odometer
//   [x] real input      3914 — ★ accepted Dec 4
//
//   PART 2 — GREEDY WALK (same robot, new picking rule)
//   the robot no longer follows the given order: each step it takes the
//   remaining letter that moves it FURTHEST. extra state = letters left.
//   [ ] counts         the letters remaining, by slot — counts[6]
//                        [DONE — Jeff, Dec 5 AM: array-of-6 + match
//                         letter→slot + unreachable wildcard. Parser
//                         hardened first: filter to roygbv at the root.]
//   [ ] distance preview  distance from current slot to a color WITHOUT
//                        moving: (target + 6 - current) % 6, 0 means 6
//                        (the clock formula, finally earning its keep)
//   [x] running max    accumulator #7: best distance + WHICH slot —
//                      distances from any slot are always {1,2,3,4,5,6},
//                      all distinct → NO ties, ever (scar discharged)
//   [x] part2          greedy walk assembled — E0308 cascade (usize vs
//                      u64) fixed with `as` at the family border; then
//                      ONE REAL BUG found by the tests: the 0→6 same-
//                      color correction was missing, so same-color slots
//                      read as distance 0 and greedy froze them out of
//                      the argmax. rybryb computed 24 (three wrong picks)
//                      instead of 32. Two lessons: (1) the correction is
//                      load-bearing twice — sum AND argmax; (2) plausible
//                      wrong numbers = missing branch, tests catch what
//                      eyes don't. 13/13 green. ★ 6451 — accepted.
//   [x] tests          Jeff's Generator-0: 32/33/55/103 — all four
//                      flipped green after the fix
//   [x] real input     cargo run -p day2 -> 6451, submitted
// ============================================================================

// the track, an endless strip of the same repeated colours
const STRIP: &'static str = "roygbv";

// the possible waypoints where the robot can be standing
#[derive(Clone)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

// the robot, has a position, which is a fixed waypoint colour
struct Robot {
    position: Waypoint,
    odometer: u64,
}

impl Robot {
    fn new() -> Self {
        Self {
            position: Waypoint::Red,
            odometer: 0,
        }
    }

    fn walk_one(&mut self, instruction: char) -> u64 {
        let mut steps = 0;
        let mut slot = self.position.clone() as usize;
        loop {
            slot = (slot + 1) % 6;
            steps += 1;
            let letter = STRIP.as_bytes()[slot] as char;
            if letter == instruction {
                break;
            }
        }

        self.position = match slot {
            0 => Waypoint::Red,
            1 => Waypoint::Orange,
            2 => Waypoint::Yellow,
            3 => Waypoint::Green,
            4 => Waypoint::Blue,
            _ => Waypoint::Violet,
        };

        self.odometer += steps;

        steps
    }
}

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

fn parse_program(input: &str) -> String {
    input.chars().filter(|c| STRIP.contains(*c)).collect()
}

fn part1(input: &str, robot: &mut Robot) -> u64 {
    let program = parse_program(input);
    for letter in program.chars() {
        robot.walk_one(letter);
    }

    robot.odometer
}

fn part2(input: &str) -> u64 {
    let program = parse_program(input);
    let mut counts = [0usize; 6];
    for letter in program.chars() {
        let slot: usize = match letter {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("letter outside roygbv got past parse_program: {letter}"),
        };
        counts[slot] += 1;
    }

    let mut total = 0u64;
    let mut current = 0usize;
    for _ in 0..program.len() {
        let mut best_distance = 0;
        let mut best_slot = 0;
        for target in 0..6 {
            if counts[target] == 0 {
                continue;
            }
            let mut distance = (target + 6 - current) % 6;
            if distance == 0 {
                distance = 6;
            }
            if distance > best_distance {
                best_distance = distance;
                best_slot = target;
            }
        }
        total += best_distance as u64;
        current = best_slot;
        counts[best_slot] -= 1;
    }

    total
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_2.txt")?;
    let mut robot = Robot::new();
    println!("{}", part1(&raw_input, &mut robot));
    println!("{}", part2(&raw_input));
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    /// The puzzle's published examples, hardcoded as fixtures (were
    /// `inputs/day_2_sampleN.txt`). Single lines, no trailing newline.
    const SAMPLE1: &str = "obbvb";
    const SAMPLE2: &str = "roygbv";
    const SAMPLE3: &str = "vbgyor";
    const SAMPLE4: &str = "vvvvvv";

    #[test]
    fn read_input_works() {
        let raw = get_raw_input("inputs/day_2.txt").unwrap();
        assert_eq!(
            raw.trim().chars().count(),
            1076,
            "real input is 1076 letters on one line"
        );
    }

    #[test]
    fn parse_program_strips_newlines() {
        assert_eq!(parse_program("rrrrrooooo\n"), "rrrrrooooo".to_string());
    }

    #[test]
    fn parse_program_filters_illegal_letters() {
        // the parser is the single gate: only roygbv letters survive
        assert_eq!(parse_program("rxqo\n"), "ro".to_string());
    }

    #[test]
    fn part1_solves_example1() {
        let mut test_robot = Robot::new();
        assert_eq!(part1(SAMPLE1, &mut test_robot), 16);
    }

    #[test]
    fn part1_solves_example2() {
        let mut test_robot = Robot::new();
        assert_eq!(part1(SAMPLE2, &mut test_robot), 11);
    }

    #[test]
    fn part1_solves_example3() {
        let mut test_robot = Robot::new();
        assert_eq!(part1(SAMPLE3, &mut test_robot), 30);
    }

    #[test]
    fn part1_solves_example4() {
        let mut test_robot = Robot::new();
        assert_eq!(part1(SAMPLE4, &mut test_robot), 35);
    }

    // -- walk_one, tested against the puzzle's own walkthrough table ----------
    #[test]
    fn walk_one_steps_to_adjacent_color() {
        // 'o' from Red: distance 1 (puzzle text, first trace row)
        let mut robot = Robot::new(); // Red, slot 0
        let steps = robot.walk_one('o');
        assert_eq!(steps, 1);
        assert_eq!(robot.odometer, 1);
        assert_eq!(robot.position as usize, 1); // standing on Orange now
    }

    #[test]
    fn walk_one_same_color_means_full_lap() {
        // 'b' from Blue: "the very NEXT b" = a full lap of 6 (trace row 3)
        let mut robot = Robot {
            position: Waypoint::Blue,
            odometer: 0,
        };
        let steps = robot.walk_one('b');
        assert_eq!(steps, 6);
        assert_eq!(robot.odometer, 6);
        assert_eq!(robot.position as usize, 4);
    }

    #[test]
    fn part2_solves_example1() {
        assert_eq!(part2("rybryb"), 32);
    }

    #[test]
    fn part2_solves_example2() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn part2_solves_example3() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn part2_solves_example4() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
