//! Day 9 — Peaceful Parlor.
//!
//! Jeff wrote the solution: parse, geometry table + guards, printer,
//! dead_dirs (edges + walls), survivors, and the fixed-point sweep
//! are his, built test-by-test through the day-9 session. The valve
//! for the finish (demanded_dirs, its wiring into sweep, and the
//! cost sum in part1) was given explicitly, day-8-part-2 precedent.

use common::read_input;

/// The input contract: a rectangular grid of tiles, one char per
/// tile. '#' obstruction, '.' damaged, '|-F7LJ' already-known traces.
#[derive(Debug)]
struct Problem {
    grid: Vec<Vec<char>>,
}

/// The four ways a trace can reach out to a neighbor. (Ord is for
/// the sort+dedup dedupe idiom in the bijection test — keep it.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Ord, PartialOrd)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The puzzle's entire geometry, as published: each trace is a pair
/// of directions (the two neighbors it connects to).
const SHAPES: [(char, [Dir; 2]); 6] = [
    ('|', [Dir::Up, Dir::Down]),
    ('-', [Dir::Left, Dir::Right]),
    ('F', [Dir::Down, Dir::Right]),
    ('7', [Dir::Down, Dir::Left]),
    ('L', [Dir::Up, Dir::Right]),
    ('J', [Dir::Up, Dir::Left]),
];

/// Problem ──▶ text: the board as it was read. For eyeballs and
/// round-trip tests — every intermediate board state gets printed
/// and stared at, per the day-8 paper-table method.
fn print_grid(problem: &Problem) -> String {
    problem
        .grid
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// text ──▶ Problem. One big block: every line is a row of the board.
fn parse_problem(input: &str) -> Problem {
    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();
    Problem { grid }
}

/// THE ONE RULE, uniform over a candidate shape's two strokes: each
/// stroke must AGREE with the tile it faces.
///   * faces the edge or a '#': the stroke must NOT exist.
///   * faces a '.': undecided — no constraint either way.
///   * faces a trace: stroke must exist AND the trace must open
///     toward us (mutual openings; a stroke that is not met, or a
///     demand that is not answered, kills the shape).
/// (Jeff's edge/wall kills are the first bullet; the mutual-openings
/// audit found the third, which subsumes walkthrough deductions 2, 3
/// and the row-1/row-5 placements pure elimination couldn't reach.)
fn compatible_dirs(board: &[Vec<char>], r: usize, c: usize) -> Vec<char> {
    let mut alive: Vec<char> = SHAPES.iter().map(|(ch, _)| *ch).collect();

    for (ch, dirs) in SHAPES {
        let mut ok = true;
        // ALL FOUR directions, not just this shape's strokes: a neighbor
        // opening toward us must be answered by our own stroke, and a
        // stroke of ours must be met by the neighbor. Closed meets closed.
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (nr, nc) = match d {
                Dir::Up if r > 0 => (r - 1, c),
                Dir::Down if r + 1 < board.len() => (r + 1, c),
                Dir::Left if c > 0 => (r, c - 1),
                Dir::Right if c + 1 < board[r].len() => (r, c + 1),
                _ => {
                    if dirs.contains(&d) {
                        ok = false; // our stroke points off the board
                    }
                    continue; // closed stroke at the edge: fine
                }
            };
            let i_open = dirs.contains(&d);
            match board[nr][nc] {
                '.' => {} // undecided: no constraint either way
                '#' => {
                    if i_open {
                        ok = false; // stroke into a wall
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
                        ok = false; // open must meet open, closed meet closed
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

fn survivors(dead: &[Dir]) -> Vec<char> {
    SHAPES
        .iter()
        .filter(|(_, dirs)| !dirs.iter().any(|d| dead.contains(d)))
        .map(|(ch, _)| *ch)
        .collect()
}

fn sweep(board: &mut Vec<Vec<char>>) {
    loop {
        let size_before = board.iter().flatten().filter(|&&t| t == '.').count();
        for r in 0..board.len() {
            for c in 0..board[r].len() {
                if board[r][c] == '.' {
                    let candidates = compatible_dirs(board, r, c);
                    if candidates.len() == 1 {
                        board[r][c] = candidates[0];
                    }
                }
            }
        }
        if board.iter().flatten().filter(|&&t| t == '.').count() == size_before {
            break;
        }
    }
}

/// text ──▶ the Part 1 answer. (The deduction loop lives here —
/// Jeff's to write.)
/// Base print times, as published.
const COSTS: [(char, u64); 6] = [('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)];

/// text ──▶ the Part 1 answer: sum (base cost x position factor) over
/// every tile whose shape is known (placed or deduced). Factor =
/// 1 + rows above + 1000 x columns left. Obstructions and undecided
/// dots contribute nothing.
fn part1(input: &str) -> u64 {
    let mut problem = parse_problem(input);
    sweep(&mut problem.grid); // deduce before pricing: the gate sums ALL known traces
    let board = &problem.grid;

    let mut total = 0u64;
    for r in 0..board.len() {
        for c in 0..board[r].len() {
            let tile = board[r][c];
            if tile == '.' || tile == '#' {
                continue;
            }
            let base = COSTS
                .iter()
                .find(|(ch, _)| *ch == tile)
                .map(|(_, cost)| *cost)
                .expect("every trace glyph has a published cost");
            let factor = 1 + r as u64 + 1000 * c as u64;
            total += base * factor;
        }
    }
    total
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_9.txt")?;
    println!("{}", part1(&raw_input)); // ★ part 1
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's first example, verbatim: 6 rows of 6. The `\n\`
    /// continuations keep the source pretty while the string stays
    /// exactly the 36 tiles of the published board.
    const EXAMPLE: &str = "...#..\n\
                           ......\n\
                           F...F.\n\
                           L..7..\n\
                           ......\n\
                           ...#..";

    /// THE PART-1 GATE: the published example answer, 290521.
    /// Red until parse + deduction + cost all work.
    #[test]
    fn example_gate() {
        assert_eq!(part1(EXAMPLE), 290521);
    }

    /// text ──▶ 6 rows of 6: the grid actually lands inside Problem.
    #[test]
    fn example_parses_to_6_by_6() {
        let board = parse_problem(EXAMPLE).grid;
        assert_eq!(board.len(), 6);
        assert!(board.iter().all(|row| row.len() == 6));
    }

    /// ROUND TRIP: parse then print must hand back exactly the text
    /// that went in — both directions faithful, one assertion.
    #[test]
    fn print_round_trips_the_example() {
        let board = parse_problem(EXAMPLE);
        assert_eq!(print_grid(&board), EXAMPLE);
    }

    /// The bijection: no two shapes claim the same direction-pair.
    /// There are exactly C(4,2)=6 pairs and 6 shapes, so "distinct"
    /// means every pair is claimed exactly once — which is why every
    /// corner elimination resolves to a unique survivor.
    #[test]
    fn no_two_shapes_claim_the_same_pair() {
        let mut pairs: Vec<[Dir; 2]> = SHAPES.iter().map(|(_, d)| *d).collect();
        pairs.sort();
        pairs.dedup();
        assert_eq!(pairs.len(), 6);
    }

    /// Every shape is two DISTINCT directions — no shape connects
    /// twice to the same side. Catches transcription typos in SHAPES.
    #[test]
    fn every_shape_is_two_distinct_directions() {
        for (ch, dirs) in SHAPES {
            assert_ne!(dirs[0], dirs[1], "shape {ch} repeats a direction");
        }
    }

    /// Every shape's pair, pinned against the puzzle's bullet list.
    /// A swapped direction in ANY row fails here, loudly, naming the
    /// glyph. (Pairs guard collisions; pins guard values.)
    #[test]
    fn every_shape_matches_the_published_pair() {
        assert_eq!(SHAPES[0], ('|', [Dir::Up, Dir::Down])); // "above and below it"
        assert_eq!(SHAPES[1], ('-', [Dir::Left, Dir::Right])); // "its left and right"
        assert_eq!(SHAPES[2], ('F', [Dir::Down, Dir::Right])); // "below it and to the right"
        assert_eq!(SHAPES[3], ('7', [Dir::Down, Dir::Left])); // "below it and to the left"
        assert_eq!(SHAPES[4], ('L', [Dir::Up, Dir::Right])); // "above it and to the right"
        assert_eq!(SHAPES[5], ('J', [Dir::Up, Dir::Left])); // "above it and to the left"
    }

    #[test]
    fn top_left_corner_survivor_is_f() {
        let board = parse_problem(EXAMPLE).grid;
        // walkthrough deduction 1: no trace above or left -> only F fits
        assert_eq!(compatible_dirs(&board, 0, 0), vec!['F']);
    }

    #[test]
    fn tile_left_of_wall_survivor_is_7() {
        let board = parse_problem(EXAMPLE).grid;
        // walkthrough deduction 2: edge above, # to the right -> only 7
        assert_eq!(compatible_dirs(&board, 0, 2), vec!['7']);
    }

    #[test]
    fn bottom_left_corner_survivor_is_l() {
        assert_eq!(survivors(&[Dir::Down, Dir::Left]), vec!['L']);
    }

    #[test]
    fn top_right_area_survivor_is_7() {
        assert_eq!(survivors(&[Dir::Up, Dir::Right]), vec!['7']);
    }

    /// THE SWEEP GATE: the finished board as published, verbatim.
    /// (Dots may remain where elimination alone can't decide — the
    /// puzzle's own answer keeps them.)
    #[test]
    fn sweep_reproduces_the_published_answer_board() {
        let mut board = parse_problem(EXAMPLE);
        sweep(&mut board.grid);
        assert_eq!(
            print_grid(&board),
            "F-7#F7\n\
                           L.....\n\
                           F..JF.\n\
                           L..7..\n\
                           F.....\n\
                           L-J#LJ"
        );
    }
}
