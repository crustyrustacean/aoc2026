//! Day 9 — Peaceful Parlor.
//!
//! A mainboard grid of tiles: '#' is an obstruction, '.' a damaged
//! trace of unknown shape, and '|-F7LJ' a known trace. Each trace
//! glyph connects two of its four neighbors.
//!
//! Part 1 — constraint propagation. Every damaged tile starts with all
//! six glyphs as candidates. A glyph is eliminated when it contradicts
//! a neighboring tile: it opens toward an edge or a '#', or it
//! disagrees with a known trace (one opens toward the other, the other
//! doesn't open back). Whenever a tile is left with a single candidate
//! it is fixed, which may eliminate candidates in its neighbors, so
//! the board is swept repeatedly until a full pass fixes nothing more.
//! The answer is the total print time of every known tile: base cost
//! times the position factor, 1 + rows above + 1000 * columns left.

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
        write!(
            f,
            "Partially repaired mainboard: {} microseconds",
            self.output
        )
    }
}

impl std::fmt::Display for Part2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Fully repaired mainboard: {} microseconds", self.output)
    }
}

/// The board, one char per tile.
#[derive(Debug)]
struct Problem {
    grid: Vec<Vec<char>>,
}

impl Problem {
    /// Fix every damaged tile whose candidates have narrowed to one,
    /// then sweep again: each fixed tile can eliminate candidates in
    /// its neighbors. Stops when a full pass fixes nothing.
    fn sweep(&mut self) {
        loop {
            let before = self.dots();
            for r in 0..self.grid.len() {
                for c in 0..self.grid[r].len() {
                    if self.grid[r][c] == '.' {
                        let candidates = compatible_dirs(&self.grid, r, c);
                        if candidates.len() == 1 {
                            self.grid[r][c] = candidates[0];
                        }
                    }
                }
            }
            if self.dots() == before {
                break;
            }
        }
    }

    /// Print time of every known trace: base cost times the position
    /// factor, 1 + rows above + 1000 * columns left.
    fn price(&self) -> u64 {
        let mut total = 0u64;
        for r in 0..self.grid.len() {
            for c in 0..self.grid[r].len() {
                let tile = self.grid[r][c];
                if tile == '.' || tile == '#' {
                    continue;
                }
                let base = COSTS
                    .iter()
                    .find(|(ch, _)| *ch == tile)
                    .map(|(_, cost)| *cost)
                    .expect("every trace glyph has a cost");
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
        total
    }

    fn dots(&self) -> usize {
        self.grid.iter().flatten().filter(|&&t| t == '.').count()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Ord, PartialOrd)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Each trace glyph and the two directions it connects.
const SHAPES: [(char, [Dir; 2]); 6] = [
    ('|', [Dir::Up, Dir::Down]),
    ('-', [Dir::Left, Dir::Right]),
    ('F', [Dir::Down, Dir::Right]),
    ('7', [Dir::Down, Dir::Left]),
    ('L', [Dir::Up, Dir::Right]),
    ('J', [Dir::Up, Dir::Left]),
];

/// Base print time of each glyph, in microseconds.
const COSTS: [(char, u64); 6] = [('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)];

/// Every line of the input is one row of the board.
fn parse_problem(input: &str) -> Problem {
    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();
    Problem { grid }
}

/// The glyphs that can sit at (r, c) without contradicting any
/// neighbor. A candidate survives only if, in all four directions,
/// it agrees with the tile it faces:
///
/// * edge of the board or '#': the candidate must not open that way
/// * '.': no constraint
/// * a known trace: the two must either open toward each other or
///   both be closed (a stroke that is not met, or a demand that is
///   not answered, is a contradiction)
fn compatible_dirs(board: &[Vec<char>], r: usize, c: usize) -> Vec<char> {
    let mut alive: Vec<char> = SHAPES.iter().map(|(ch, _)| *ch).collect();

    for (ch, dirs) in SHAPES {
        let mut ok = true;
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (nr, nc) = match d {
                Dir::Up if r > 0 => (r - 1, c),
                Dir::Down if r + 1 < board.len() => (r + 1, c),
                Dir::Left if c > 0 => (r, c - 1),
                Dir::Right if c + 1 < board[r].len() => (r, c + 1),
                _ => {
                    if dirs.contains(&d) {
                        ok = false;
                    }
                    continue;
                }
            };
            let i_open = dirs.contains(&d);
            match board[nr][nc] {
                '.' => {}
                '#' => {
                    if i_open {
                        ok = false;
                    }
                }
                t => {
                    let facing = match d {
                        Dir::Up => Dir::Down,
                        Dir::Down => Dir::Up,
                        Dir::Left => Dir::Right,
                        Dir::Right => Dir::Left,
                    };
                    let t_opens = SHAPES
                        .iter()
                        .find(|(g, _)| *g == t)
                        .map(|(_, ndirs)| ndirs.contains(&facing))
                        .unwrap_or(false);
                    if t_opens != i_open {
                        ok = false;
                    }
                }
            }
        }
        if !ok {
            alive.retain(|&a| a != ch);
        }
    }
    alive
}

fn part1(input: &str) -> Part1 {
    let mut problem = parse_problem(input);
    problem.sweep();
    Part1 {
        output: problem.price(),
    }
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_9.txt")?;
    println!("{}", part1(&raw_input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's first example: a 6x6 board.
    const EXAMPLE: &str = "...#..\n\
                           ......\n\
                           F...F.\n\
                           L..7..\n\
                           ......\n\
                           ...#..";

    #[test]
    fn example_parses_to_6_by_6() {
        let board = parse_problem(EXAMPLE).grid;
        assert_eq!(board.len(), 6);
        assert!(board.iter().all(|row| row.len() == 6));
    }

    #[test]
    fn example_rows_parse_intact() {
        let rows: Vec<String> = parse_problem(EXAMPLE)
            .grid
            .into_iter()
            .map(|row| row.into_iter().collect())
            .collect();
        assert_eq!(rows, EXAMPLE.lines().collect::<Vec<_>>());
    }

    #[test]
    fn no_two_shapes_claim_the_same_pair() {
        let mut pairs: Vec<[Dir; 2]> = SHAPES.iter().map(|(_, d)| *d).collect();
        pairs.sort();
        pairs.dedup();
        assert_eq!(pairs.len(), 6);
    }

    #[test]
    fn every_shape_is_two_distinct_directions() {
        for (ch, dirs) in SHAPES {
            assert_ne!(dirs[0], dirs[1], "shape {ch} repeats a direction");
        }
    }

    /// Each entry of SHAPES, checked against the puzzle's tile list.
    #[test]
    fn every_shape_matches_the_published_pair() {
        assert_eq!(SHAPES[0], ('|', [Dir::Up, Dir::Down]));
        assert_eq!(SHAPES[1], ('-', [Dir::Left, Dir::Right]));
        assert_eq!(SHAPES[2], ('F', [Dir::Down, Dir::Right]));
        assert_eq!(SHAPES[3], ('7', [Dir::Down, Dir::Left]));
        assert_eq!(SHAPES[4], ('L', [Dir::Up, Dir::Right]));
        assert_eq!(SHAPES[5], ('J', [Dir::Up, Dir::Left]));
    }

    /// The top-left corner has no tile above or left of it, so only
    /// F (down and right) fits.
    #[test]
    fn top_left_corner_survivor_is_f() {
        let board = parse_problem(EXAMPLE).grid;
        assert_eq!(compatible_dirs(&board, 0, 0), vec!['F']);
    }

    /// Board edge above, '#' to the right: only 7 (down and left) fits.
    #[test]
    fn tile_left_of_wall_survivor_is_7() {
        let board = parse_problem(EXAMPLE).grid;
        assert_eq!(compatible_dirs(&board, 0, 2), vec!['7']);
    }

    /// The puzzle's deduced board for the example, verbatim. Dots
    /// remain where the neighbors alone cannot decide the shape.
    #[test]
    fn sweep_reproduces_the_published_answer_board() {
        let mut board = parse_problem(EXAMPLE);
        board.sweep();
        let rows: Vec<String> = board
            .grid
            .into_iter()
            .map(|row| row.into_iter().collect())
            .collect();
        assert_eq!(
            rows,
            ["F-7#F7", "L.....", "F..JF.", "L..7..", "F.....", "L-J#LJ"]
        );
    }

    #[test]
    fn part1_solves_the_published_example() {
        assert_eq!(
            part1(EXAMPLE).to_string(),
            "Partially repaired mainboard: 290521 microseconds"
        );
    }
}
