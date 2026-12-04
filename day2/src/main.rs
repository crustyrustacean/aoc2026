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
//   [ ] real input      cargo run -p day2 -> submit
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
    input.trim().to_string()
}

fn part1(input: &str, robot: &mut Robot) -> u64 {
    let program = parse_program(input);
    for letter in program.chars() {
        robot.walk_one(letter);
    }

    robot.odometer

    
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_2.txt")?;
    let mut robot = Robot::new();
    println!("{}", part1(&raw_input, &mut robot));

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    const SAMPLE1: &str = include_str!("../../inputs/day_2_sample1.txt");
    const SAMPLE2: &str = include_str!("../../inputs/day_2_sample2.txt");
    const SAMPLE3: &str = include_str!("../../inputs/day_2_sample3.txt");
    const SAMPLE4: &str = include_str!("../../inputs/day_2_sample4.txt");

    #[test]
    fn read_input_works() {
        let raw = get_raw_input("inputs/day_2_sample1.txt").unwrap();
        assert_eq!(raw.chars().count(), 5, "sample is 5 characters long");
    }

    #[test]
    fn parse_program_strips_newlines() {
        assert_eq!(parse_program("rrrrrooooo\n"), "rrrrrooooo".to_string());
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
}
