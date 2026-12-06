// src/main.rs

use common::read_input;

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

// ============================================================================
// THE PARSER — shared by both parts
//
//   text  ->  Vec<Vec<char>>   a list of rows, each row a list of cells
//
// Read the chain inside-out:
//   input.lines()                  an iterator over the lines
//   .map(|line| line.chars()...)   turn each line into a Vec<char>
//   .collect()                     gather those rows into the outer Vec
//
// The return type drives all the inference: the outer collect builds
// Vec<Vec<char>> because the signature says so, which tells the inner
// collect to build Vec<char>. No type annotations needed.
// ============================================================================
fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

// ============================================================================
// PART 1 — GRID-ALIGNED SQUARES
//
// THE RULE: a square is counted when all four of its CORNER cells hold a
// tree ('#'). Nothing else matters: edges and interior may be trees, ground,
// or a mix. Corners only.
//
// HOW A SQUARE IS DESCRIBED (axis-aligned):
//   pick a TOP-LEFT corner (r, c) and a SIZE s — the distance, in cells,
//   between the corner rows and between the corner columns. Then:
//       top-left     = (r,     c    )
//       top-right    = (r,     c + s)
//       bottom-left  = (r + s, c    )
//       bottom-right = (r + s, c + s)
//   s = 1 is the smallest square: its corners are four touching cells.
//
// THE ALGORITHM (the "enumeration" shape — walk every candidate, test it,
// count the survivors):
//   for every top-left corner ... for every size that fits ... check 4 cells
//
// COST: about n*n corners x up to n sizes x 4 lookups — roughly 1.4 million
// lookups on a 141x141 grid. Instant.
// ============================================================================
fn count_squares(grid: &[Vec<char>]) -> usize {
    // The grid may be RECTANGULAR (the puzzle's own examples include a
    // 5-wide, 6-tall map), so each dimension gets its own bound.
    //   grid.len()     = number of rows (elements of the outer Vec)
    //   grid[0].len()  = cells in a row  = number of columns
    let n_rows = grid.len();
    let n_cols = grid[0].len();

    // Accumulator: the answer. Starts at zero, bumped once per square.
    let mut count = 0;

    // Loop 1 — every row a top-left corner could live in.
    for r in 0..n_rows {
        // Loop 2 — every column a top-left corner could live in.
        // Loops 1 + 2 together visit every cell (r, c) as a candidate
        // top-left corner, in reading order.
        for c in 0..n_cols {
            // Loop 3 — every size, smallest first. The upper bound is
            // generous (the larger dimension); the fit-check is what
            // actually stops it.
            for s in 1..n_rows.max(n_cols) {
                // FIT-CHECK: the square must stay inside the grid.
                //   r + s  is the row    of the bottom corners
                //   c + s  is the column of the right  corners
                // Both must be valid indices — strictly less than the bound.
                // Sizes only grow, so once one size hangs off the edge every
                // larger one will too: `break` abandons the rest of this
                // corner's sizes and moves to the next corner.
                if r + s >= n_rows || c + s >= n_cols {
                    break;
                }

                // THE TEST: are all four corners trees?
                // Each line is one cell lookup; `&&` means all four must
                // hold. Any ground corner fails the whole expression.
                if grid[r][c] == '#'             // top-left
                    && grid[r][c + s] == '#'     // top-right
                    && grid[r + s][c] == '#'     // bottom-left
                    && grid[r + s][c + s] == '#' // bottom-right
                {
                    count += 1;
                }
                // No `break` here on purpose: a corner that forms a square
                // at size s may ALSO form a larger one at size s + 1 (the
                // puzzle's 5-square example is exactly that: four small
                // squares plus one large one sharing corners). Keep going.
            }
        }
    }

    // Tail expression (no semicolon) = the function's return value.
    count
}

// ============================================================================
// PART 1 — pipeline: raw text -> grid -> count
// ============================================================================
fn part1(input: &str) -> u64 {
    let grid = parse_grid(input); // text -> rows of cells
    count_squares(&grid) as u64   // usize (a count/index type) -> u64
}

// ============================================================================
// PART 2 — SQUARES AT ANY ROTATION
//
// WHAT CHANGES: a tilted square's corners are no longer (r, c), (r, c+s)...,
// so "top-left corner + size" can no longer describe every candidate.
//
// THE KEY IDEA: a square (at any rotation) is completely determined by
// either of its DIAGONALS — a pair of OPPOSITE corners. Given two opposite
// corners A and C, exactly one square has them as a diagonal, and its other
// two corners B and D are fixed.
//
// FINDING B AND D WITHOUT FRACTIONS:
//   The centre M is the midpoint of A and C. B and D are M plus/minus the
//   half-diagonal rotated 90 degrees. A midpoint can land "between cells",
//   so everything is computed in DOUBLED coordinates (always whole numbers)
//   and halved at the end:
//
//     sum_r = A.row + C.row     = 2 * M.row
//     sum_c = A.col + C.col     = 2 * M.col
//     d_r   = C.row - A.row     the diagonal vector, row part
//     d_c   = C.col - A.col     the diagonal vector, col part
//
//   Rotating a vector (d_r, d_c) by 90 degrees gives (d_c, -d_r), so:
//     B (doubled) = (sum_r + d_c,  sum_c - d_r)
//     D (doubled) = (sum_r - d_c,  sum_c + d_r)
//
//   If any doubled coordinate is odd, that corner sits between two cells:
//   this diagonal does not belong to an integer-cornered square — skip it.
//
// THE ALGORITHM:
//   1. Collect the position of every tree — the only cells that can be
//      corners. This is the candidate pool.
//   2. For every PAIR of trees (A, C): treat them as a diagonal, derive
//      B and D, and check that B and D are in-grid trees.
//   3. Every square has TWO diagonals, so it is found twice — once from
//      (A, C) and once from (B, D). Halve the total.
//
// Verified against all 8 published examples: 1, 1, 1, 1, 6, 6, 5, 196.
// ============================================================================

// PART 2 — pipeline: same parser, rotation-aware counter
fn part2(input: &str) -> u64 {
    let grid = parse_grid(input); // reused unchanged
    count_rotated_squares(&grid) as u64
}

fn count_rotated_squares(grid: &[Vec<char>]) -> usize {
    let n_rows = grid.len();
    let n_cols = grid[0].len();

    // Step 1 — the candidate pool: every tree position as a (row, col)
    // tuple. Same nested walk as part 1, but keeping the hits instead of
    // testing neighbours. With t trees the pair loop below costs about
    // t*t/2 iterations, so a sparse grid is cheap.
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for r in 0..n_rows {
        for c in 0..n_cols {
            if grid[r][c] == '#' {
                trees.push((r, c));
            }
        }
    }

    // Step 2 — every pair of trees as a candidate diagonal.
    // `i < j` visits each unordered pair exactly once.
    let mut count = 0;
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (ar, ac) = trees[i]; // corner A (row, col)
            let (cr, cc) = trees[j]; // corner C, opposite A

            // Doubled centre and the diagonal vector. i64 so subtraction
            // can go negative without wrapping around.
            let sum_r = ar + cr;
            let sum_c = ac + cc;
            let d_r = cr as i64 - ar as i64;
            let d_c = cc as i64 - ac as i64;

            // Two different trees always differ in row or column, so this
            // never fires in practice — it guards against a zero-length
            // "diagonal", which is not a square.
            if d_r == 0 && d_c == 0 {
                continue;
            }

            // The other two corners, still in doubled coordinates.
            let b2r = sum_r as i64 + d_c;
            let b2c = sum_c as i64 - d_r;
            let d2r = sum_r as i64 - d_c;
            let d2c = sum_c as i64 + d_r;

            // Odd doubled coordinate => the corner sits between two cells.
            // Such a diagonal cannot belong to a grid-cornered square.
            if b2r % 2 != 0 || b2c % 2 != 0 || d2r % 2 != 0 || d2c % 2 != 0 {
                continue;
            }

            // Back to normal coordinates — still i64, so a negative value
            // (a corner off the top or left edge) stays negative here.
            let br = b2r / 2;
            let bc = b2c / 2;
            let dr = d2r / 2;
            let dc = d2c / 2;

            // FIT-CHECK, part one: reject off-grid corners BEFORE casting to
            // usize. Casting a negative i64 to usize wraps to a huge number
            // rather than failing, so the sign must be tested explicitly.
            if br < 0 || bc < 0 || dr < 0 || dc < 0 {
                continue;
            }
            // FIT-CHECK, part two: now that the values are non-negative,
            // cast and test the upper edges.
            let (br, bc) = (br as usize, bc as usize);
            let (dr, dc) = (dr as usize, dc as usize);
            if br >= n_rows || bc >= n_cols || dr >= n_rows || dc >= n_cols {
                continue;
            }

            // THE TEST: A and C are trees by construction (they came from
            // the pool), so only the derived corners need checking.
            if grid[br][bc] == '#' && grid[dr][dc] == '#' {
                count += 1;
            }
        }
    }

    // Step 3 — every square was found once per diagonal, i.e. exactly twice.
    count / 2
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_3.txt")?;
    println!("{}", part1(&raw_input)); // 320
    println!("{}", part2(&raw_input)); // 1263

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    fn sample1() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ]
    }

    fn sample2() -> Vec<Vec<char>> {
        vec![
            vec!['.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
        ]
    }

    fn sample3() -> Vec<Vec<char>> {
        vec![
            vec!['.', '#', '#', '.', '.'],
            vec!['.', '#', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
        ]
    }

    fn sample4() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '#', '.', '#'],
        ]
    }

    fn sample5() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '#', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '#', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '#', '.', '#'],
        ]
    }

    fn sample6() -> Vec<Vec<char>> {
        vec![
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
        ]
    }

    // -- the gates ----------------------------------------------------------

    #[test]
    fn parse_grid_turns_text_into_rows() {
        let text = "#...#\n.....\n.....\n.....\n#...#\n";
        let grid = parse_grid(text);

        assert_eq!(grid.len(), 5);              // rows
        assert_eq!(grid[0].len(), 5);           // columns
        assert_eq!(grid[0][0], '#');
        assert_eq!(grid[4][4], '#');
        assert_eq!(grid[2][2], '.');
    }

    #[test]
    fn parse_grid_sample2() {
        let grid = parse_grid(".#..#\n.....\n.....\n.#..#\n");
        assert_eq!(grid.len(), 4);
        assert_eq!(grid[0][1], '#');
        assert_eq!(grid[3][1], '#');
        assert_eq!(grid[3][4], '#');
    }

    #[test]
    fn parse_grid_sample3() {
        let grid = parse_grid("..#..\n..#..\n.....\n.....\n.....\n");
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[0][2], '#');
        assert_eq!(grid[1][2], '#');
        assert_eq!(grid[4][4], '.');
    }

    #[test]
    fn parse_grid_sample4() {
        let grid = parse_grid("#.###\n.##.#\n#.###\n.#.#.\n.##.#\n");
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[0][2], '#');
        assert_eq!(grid[3][1], '#');
        assert_eq!(grid[4][3], '.');
    }

    #[test]
    fn parse_grid_sample5() {
        let grid = parse_grid("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n");
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[0][0], '#');
        assert_eq!(grid[2][2], '#');
        assert_eq!(grid[4][4], '#');
        assert_eq!(grid[1][1], '.');
    }

    #[test]
    fn parse_grid_sample6() {
        let grid = parse_grid("#####\n#####\n#####\n#####\n#####\n");
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[0][0], '#');
        assert_eq!(grid[4][4], '#');
        assert_eq!(grid[2][3], '#');
    }

    // -- the counting gates -------------------------------------------------
    // expected counts straight from the puzzle text's examples

    #[test]
    fn sample1_contains_one_square() {
        assert_eq!(count_squares(&sample1()), 1);
    }

    #[test]
    fn sample2_contains_one_square() {
        assert_eq!(count_squares(&sample2()), 1);
    }

    #[test]
    fn sample3_contains_one_square() {
        assert_eq!(count_squares(&sample3()), 1);
    }

    #[test]
    fn sample4_contains_two_squares() {
        assert_eq!(count_squares(&sample4()), 2);
    }

    #[test]
    fn sample5_contains_five_squares() {
        // four small + one large — the proof that MULTIPLE sizes count
        assert_eq!(count_squares(&sample5()), 5);
    }

    #[test]
    fn sample6_contains_thirty_squares() {
        // all-tree 5x5: every size 1..=4 at every position = 30
        // (catches any algorithm that only counts size-1 squares)
        assert_eq!(count_squares(&sample6()), 30);
    }

    // -- PART 2 gates: rotated squares --------------------------------------
    // fixtures transcribed from the puzzle text's part-2 examples

    fn r_sample1() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ]
    }

    fn r_sample2() -> Vec<Vec<char>> {
        vec![
            vec!['.', '#', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '#', '.'],
        ]
    }

    fn r_sample3() -> Vec<Vec<char>> {
        vec![
            vec!['.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.'],
        ]
    }

    fn r_sample4() -> Vec<Vec<char>> {
        vec![
            vec!['.', '.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.', '.', '.'],
        ]
    }

    fn r_sample5() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#'],
        ]
    }

    fn r_sample6() -> Vec<Vec<char>> {
        vec![
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.'],
            vec!['.', '#', '.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '#', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.', '#', '.'],
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.'],
        ]
    }

    fn r_sample7() -> Vec<Vec<char>> {
        vec![
            vec!['#', '.', '#', '#', '#'],
            vec!['.', '#', '#', '.', '#'],
            vec!['#', '#', '.', '#', '#'],
            vec!['.', '#', '.', '#', '.'],
            vec!['.', '#', '#', '.', '#'],
        ]
    }

    fn r_sample8() -> Vec<Vec<char>> {
        vec![
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
        ]
    }

    #[test]
    fn r_sample1_one_square() {
        // axis-aligned only — part-1's map, still 1 under part-2 rules
        assert_eq!(count_rotated_squares(&r_sample1()), 1);
    }

    #[test]
    fn r_sample2_one_rotated_square() {
        assert_eq!(count_rotated_squares(&r_sample2()), 1);
    }

    #[test]
    fn r_sample3_one_rotated_square() {
        assert_eq!(count_rotated_squares(&r_sample3()), 1);
    }

    #[test]
    fn r_sample4_one_rotated_square() {
        assert_eq!(count_rotated_squares(&r_sample4()), 1);
    }

    #[test]
    fn r_sample5_six_squares() {
        // four small axis-aligned + one large axis-aligned + one rotated
        assert_eq!(count_rotated_squares(&r_sample5()), 6);
    }

    #[test]
    fn r_sample6_six_squares() {
        assert_eq!(count_rotated_squares(&r_sample6()), 6);
    }

    #[test]
    fn r_sample7_five_squares() {
        // this is part 1's "two squares" map re-examined: +3 rotated found
        assert_eq!(count_rotated_squares(&r_sample7()), 5);
    }

    #[test]
    fn r_sample8_196_squares() {
        // all-tree 7x7: axis + rotated at every angle/size combination
        assert_eq!(count_rotated_squares(&r_sample8()), 196);
    }
}