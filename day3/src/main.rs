// src/main.rs

use common::read_input;

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn count_squares(grid: &[Vec<char>]) -> usize {
    let n_rows = grid.len();
    let n_cols = grid[0].len();
    let mut count = 0;
    for r in 0..n_rows {
        for c in 0..n_cols {
            for s in 1..n_rows.max(n_cols) {
                if r + s >= n_rows || c + s >= n_cols {
                    break;
                }
                if grid[r][c] == '#'
                    && grid[r][c + s] == '#'
                    && grid[r + s][c] == '#'
                    && grid[r + s][c + s] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part1(input: &str) -> u64 {
    let grid = parse_grid(input);
    count_squares(&grid) as u64
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_3.txt")?;
    println!("{}", part1(&raw_input));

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
}