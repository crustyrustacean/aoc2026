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
//!
//! Part 2 — the same propagation on edges. Each tile has four edges
//! (up/down/left/right), each decided as connected or not; every trace
//! glyph is exactly the pair of connected edges. Three rules decide
//! the rest: two edges connected forces the other two off; two edges
//! off forces the other two on; three decided forces the fourth.
//! Every decision is mirrored onto the neighbor's facing edge and
//! both tiles re-queued.
//!
//! One more rule uses the fact that the answer is a single loop: the
//! connected edges form paths, each with two loose ends (tiles with
//! one edge on). If a path's two ends are adjacent, joining them would
//! close that path into a loop of its own, so the edge between them
//! is forced off. Union-find over the tiles tracks path membership.
//!
//! Rounds of local rules alternate with the loop rule until neither
//! decides anything. Run from the parsed board this deduces more than
//! the glyph rules of part 1 and fills every tile.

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

    /// Decide every damaged tile by propagating edge constraints from
    /// the parsed board (this makes `sweep` unnecessary for part 2:
    /// the edge rules deduce strictly more than the glyph rules).
    /// Panics if the input cannot be completed this way.
    fn repair(&mut self) {
        let rows = self.grid.len();
        let cols = self.grid[0].len();
        let mut edges = Edges::from_board(&self.grid);
        let all: Vec<(usize, usize)> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .filter(|&(r, c)| self.grid[r][c] != '#')
            .collect();
        // Rounds: a decision re-queues the tile and its facing neighbor;
        // when the queue drains, re-prime with every tile in case a
        // neighbor's change made this tile decidable. Stop when a whole
        // round decides nothing.
        let mut todo = all.clone();
        loop {
            let mut decided = 0;
            while let Some((r, c)) = todo.pop() {
                for d in DIRS {
                    if let Some(on) = edges.forced(r, c, d) {
                        edges.set(&mut todo, r, c, d, on);
                        decided += 1;
                    }
                }
            }
            if decided == 0 && edges.forbid_early_loops(&mut todo) == 0 {
                break;
            }
            if todo.is_empty() {
                todo = all.clone();
            }
        }

        for r in 0..rows {
            for c in 0..cols {
                if self.grid[r][c] == '.' {
                    self.grid[r][c] = edges
                        .glyph(r, c)
                        .unwrap_or_else(|| panic!("tile ({r}, {c}) was never decided"));
                }
            }
        }
    }
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

impl Dir {
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    /// The tile `(r, c)` reaches through this edge, if it is on the board.
    fn step(self, r: usize, c: usize, rows: usize, cols: usize) -> Option<(usize, usize)> {
        match self {
            Dir::Up if r > 0 => Some((r - 1, c)),
            Dir::Down if r + 1 < rows => Some((r + 1, c)),
            Dir::Left if c > 0 => Some((r, c - 1)),
            Dir::Right if c + 1 < cols => Some((r, c + 1)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    Unknown,
    On,
    Off,
}

/// Flat index of edge `d` of tile `(r, c)` in an `Edges` with `cols` columns.
fn idx(cols: usize, r: usize, c: usize, d: Dir) -> usize {
    let di = match d {
        Dir::Up => 0,
        Dir::Down => 1,
        Dir::Left => 2,
        Dir::Right => 3,
    };
    (r * cols + c) * 4 + di
}

/// The four edges of every tile, with the invariant that an edge and
/// the neighbor's facing edge always agree.
struct Edges {
    rows: usize,
    cols: usize,
    e: Vec<Edge>,
    parent: Vec<usize>,
}

impl Edges {
    fn from_board(grid: &[Vec<char>]) -> Self {
        let rows = grid.len();
        let cols = grid[0].len();
        let mut edges = Edges {
            rows,
            cols,
            e: vec![Edge::Unknown; rows * cols * 4],
            parent: (0..rows * cols).collect(),
        };
        for r in 0..rows {
            for c in 0..cols {
                if let Some((_, dirs)) = SHAPES.iter().find(|(sh, _)| *sh == grid[r][c]) {
                    for d in DIRS {
                        edges.e[idx(edges.cols, r, c, d)] = if dirs.contains(&d) {
                            Edge::On
                        } else {
                            Edge::Off
                        };
                    }
                }
                for d in DIRS {
                    if d.step(r, c, rows, cols).is_none()
                        || d.step(r, c, rows, cols)
                            .map_or(false, |(nr, nc)| grid[nr][nc] == '#')
                    {
                        edges.e[idx(edges.cols, r, c, d)] = Edge::Off;
                    }
                }
            }
        }
        // mirror every decided edge onto its neighbor
        let copy = edges.e.clone();
        for r in 0..rows {
            for c in 0..cols {
                for d in DIRS {
                    let v = copy[idx(edges.cols, r, c, d)];
                    if v != Edge::Unknown {
                        if let Some((nr, nc)) = d.step(r, c, rows, cols) {
                            edges.e[idx(edges.cols, nr, nc, d.opposite())] = v;
                        }
                    }
                }
            }
        }
        // join tiles across every connected edge (each edge once)
        for r in 0..rows {
            for c in 0..cols {
                for d in [Dir::Down, Dir::Right] {
                    if edges.e[idx(cols, r, c, d)] == Edge::On {
                        if let Some((nr, nc)) = d.step(r, c, rows, cols) {
                            let a = edges.find(r * cols + c);
                            let b = edges.find(nr * cols + nc);
                            edges.parent[a] = b;
                        }
                    }
                }
            }
        }
        edges
    }

    fn find(&mut self, x: usize) -> usize {
        let mut x = x;
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn on_count(&self, r: usize, c: usize) -> usize {
        DIRS.iter()
            .filter(|&&d| self.e[idx(self.cols, r, c, d)] == Edge::On)
            .count()
    }

    /// The loop rule. A path with exactly two loose ends (tiles with
    /// one connected edge) must not close into a loop while tiles
    /// remain undecided, so if those two ends are adjacent the edge
    /// between them is forced off. Returns how many edges this decided.
    fn forbid_early_loops(&mut self, todo: &mut Vec<(usize, usize)>) -> usize {
        let (rows, cols) = (self.rows, self.cols);
        let mut ends: Vec<(usize, Vec<(usize, usize)>)> = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                if self.e[idx(cols, r, c, Dir::Up)] == Edge::Off
                    && self.e[idx(cols, r, c, Dir::Down)] == Edge::Off
                    && self.e[idx(cols, r, c, Dir::Left)] == Edge::Off
                    && self.e[idx(cols, r, c, Dir::Right)] == Edge::Off
                {
                    continue; // obstruction
                }
                if self.on_count(r, c) == 1 {
                    let root = self.find(r * cols + c);
                    match ends.iter_mut().find(|(r0, _)| *r0 == root) {
                        Some((_, v)) => v.push((r, c)),
                        None => ends.push((root, vec![(r, c)])),
                    }
                }
            }
        }
        let mut fired = 0;
        for (_, tiles) in &ends {
            if tiles.len() != 2 {
                continue;
            }
            let (a, b) = (tiles[0], tiles[1]);
            for d in DIRS {
                if d.step(a.0, a.1, rows, cols) == Some(b)
                    && self.e[idx(cols, a.0, a.1, d)] == Edge::Unknown
                {
                    self.set(todo, a.0, a.1, d, false);
                    fired += 1;
                    break;
                }
            }
        }
        fired
    }

    /// The state edge `d` of tile `(r, c)` must have, if the tile's other
    /// three edges force one. A tile is a trace: exactly two edges on.
    fn forced(&self, r: usize, c: usize, d: Dir) -> Option<bool> {
        if self.e[idx(self.cols, r, c, d)] != Edge::Unknown {
            return None;
        }
        let (mut on, mut off) = (0, 0);
        for o in DIRS {
            match self.e[idx(self.cols, r, c, o)] {
                Edge::On => on += 1,
                Edge::Off => off += 1,
                Edge::Unknown => {}
            }
        }
        match (on, off) {
            (2, _) => Some(false), // two on: the rest are off
            (_, 2) => Some(true),  // two off: the rest are on
            (0, 3) => Some(false), // three off and none on: impossible, but decide it
            _ => None,
        }
    }

    fn set(&mut self, todo: &mut Vec<(usize, usize)>, r: usize, c: usize, d: Dir, on: bool) {
        let v = if on { Edge::On } else { Edge::Off };
        self.e[idx(self.cols, r, c, d)] = v;
        todo.push((r, c)); // the tile's own counts just changed
        if let Some((nr, nc)) = d.step(r, c, self.rows, self.cols) {
            self.e[idx(self.cols, nr, nc, d.opposite())] = v;
            if on {
                let a = self.find(r * self.cols + c);
                let b = self.find(nr * self.cols + nc);
                self.parent[a] = b;
            }
            todo.push((nr, nc));
        }
    }

    /// The glyph for a tile with exactly two edges on.
    fn glyph(&self, r: usize, c: usize) -> Option<char> {
        let dirs: Vec<Dir> = DIRS
            .iter()
            .filter(|&&d| self.e[idx(self.cols, r, c, d)] == Edge::On)
            .copied()
            .collect();
        if dirs.len() != 2 {
            return None;
        }
        SHAPES
            .iter()
            .find(|(_, sd)| sd.contains(&dirs[0]) && sd.contains(&dirs[1]))
            .map(|(g, _)| *g)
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

fn part2(input: &str) -> Part2 {
    let mut problem = parse_problem(input);
    problem.repair();
    Part2 {
        output: problem.price(),
    }
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_9.txt")?;
    println!("{}", part1(&raw_input));
    println!("{}", part2(&raw_input));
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

    /// The puzzle's repaired board for the example: one closed loop
    /// through all 34 trace tiles.
    #[test]
    fn repair_reproduces_the_published_example_board() {
        let mut board = parse_problem(EXAMPLE);
        board.repair();
        let rows: Vec<String> = board
            .grid
            .into_iter()
            .map(|row| row.into_iter().collect())
            .collect();
        assert_eq!(
            rows,
            ["F-7#F7", "L7|FJ|", "FJLJFJ", "L7F7L7", "FJ|L7|", "L-J#LJ"]
        );
    }

    #[test]
    fn part2_solves_the_published_example() {
        assert_eq!(
            part2(EXAMPLE).to_string(),
            "Fully repaired mainboard: 662985 microseconds"
        );
    }
}
