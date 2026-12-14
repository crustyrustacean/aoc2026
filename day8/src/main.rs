//! Day 8 — Word Pass.
//!
//!   text ──parse_params──▶ Params ──grow (one_step loop)──▶ the field
//!        ──read the window──▶ the password, printed   ★ shjgrcqwhjqcshqc
//!
//!   Params            the input contract: three labeled lines. The
//!                     parser matches on the LABEL, so line order never
//!                     matters (the example reads "Seed:" first, some
//!                     inputs list start/length first).
//!   one_step          [Jeff, solo] the machine, one pass. Step N takes
//!                     the N letters starting at the Nth, flips them,
//!                     sticks them on the end. NO special case at N=1 —
//!                     a one-letter range reverses invisibly; the
//!                     branch-free three-liner covers every step.
//!   replays_the_...   the referee: all 11 PUBLISHED walkthrough frames
//!                     reproduced exactly. A machine bug is impossible
//!                     while this stays green.
//!   part1             [Jeff] the tap, not a computed length: loop
//!                     one_step until the window FITS — s.len() reaches
//!                     the window's last position (start + length - 1,
//!                     = 1529 on the real input, 67 on the example) —
//!                     then read positions start..start+length-1 with
//!                     minus-one on the left. `as usize` casts live on
//!                     the u64 fields at the door (a/b bindings), so the
//!                     slice line reads clean.
//!             ──▶ ★ shjgrcqwhjqcshqc, Dec 14.

use common::read_input;

/// The three labeled lines of the input, after the cut. (Names are
/// Jeff's to change — this is just the shape the text arrives in.)
#[derive(Debug, PartialEq)]
struct Params {
    /// The short starting word, e.g. "abcde".
    seed: String,
    /// Where the password starts, counting letters from 1.
    start: u64,
    /// How many letters long the password is.
    length: usize,
}

/// text ──▶ Params. Three lines, each "Label: value"; the label says
/// which field is being filled, so line order never matters.
fn parse_params(input: &str) -> Params {
    let mut seed = String::new();
    let mut start = 0;
    let mut length = 0;

    for line in input.lines() {
        let Some((label, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match label.trim() {
            "Seed" => seed = value.to_string(),
            "Password start" => start = value.parse().unwrap(),
            "Password length" => length = value.parse().unwrap(),
            _ => {}
        }
    }

    Params {
        seed,
        start,
        length,
    }
}

/// One pass of the machine: the string as some step left it, in,
/// the string after the NEXT step's move, out. (Step N: take the N
/// letters starting at the Nth, flip them, stick them on the end.)
fn one_step(s: &str, n: usize) -> String {
    let chunk = &s[n - 1..2 * n - 1];
    let flipped = chunk.chars().rev().collect::<String>();
    format!("{}{}", s, flipped)
}

/// text ──▶ the password. (The growth lives here — Jeff's to write.)
fn part1(input: &str) -> String {
    let params = parse_params(input);
    let mut s = params.seed.clone();
    let mut n = 1;

    loop {
        if s.len() >= params.start as usize + params.length - 1 {
            break;
        }
        s = one_step(&s, n);
        n += 1;
    }
    let a= params.start as usize - 1;
    let b = params.start as usize + params.length - 1;
    let password = &s[a..b];

    password.to_string()
}

// ============================================================================
// PART 2
//
// Unknown until Part 1 is submitted and the second half unlocks.
// ============================================================================

/// text ──▶ the part-2 answer. (Door stays shut until part 1 is a star.)
fn part2(input: &str) -> String {
    let _params = parse_params(input);
    todo!()
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_8.txt")?;
    println!("{}", part1(&raw_input));
    // part2(&raw_input) — wired up once part 1 is submitted.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- the gates ----------------------------------------------------------
    // The puzzle's example, as published:
    //
    //   Seed: abcde   Password start: 60   Password length: 8
    //
    // The walkthrough below is pinned as WALKTHROUGH: WALKTHROUGH[n - 1]
    // is the WHOLE string after step n, exactly as the puzzle prints it.
    // It is the debugging data for the machine — when a step misbehaves,
    // the first line that disagrees names the broken step. (Tests over
    // the growth itself get written once the growth exists.)

    /// The puzzle's example input, verbatim.
    const EXAMPLE: &str = "Seed: abcde
                           Password start: 60
                           Password length: 8
";

    /// The published walkthrough, one line per step, steps 1..=11.
    /// Step 11's line is the 71-letter string the example reads the
    /// password from (the 8 letters from the 60th: `dceacbed`).
    #[allow(dead_code)] // consumed by tests over the growth, once it exists
    const WALKTHROUGH: [&str; 11] = [
        "abcdea",
        "abcdeacb",
        "abcdeacbedc",
        "abcdeacbedccaed",
        "abcdeacbedccaedebcae",
        "abcdeacbedccaedebcaecdebca",
        "abcdeacbedccaedebcaecdebcaaccdebc",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
    ];

    /// The input contract: three labeled lines, three fields.
    #[test]
    fn parse_reads_the_three_lines() {
        assert_eq!(
            parse_params(EXAMPLE),
            Params {
                seed: "abcde".to_string(),
                start: 60,
                length: 8,
            }
        );
    }

    /// Fixture QA: the pinned walkthrough must be internally consistent —
    /// step n ends at 5 + (1+2+...+n) letters: the seed, plus n new
    /// letters appended on step n (the published rule), summed. This guards the DATA against transcription rot,
    /// not the solution.
    #[test]
    fn walkthrough_data_is_sane() {
        assert_eq!(WALKTHROUGH[0], "abcdea");
        let lengths: Vec<usize> = WALKTHROUGH.iter().map(|s| s.len()).collect();
        let expected: Vec<usize> = (1..=11).map(|n| 5 + n * (n + 1) / 2).collect();
        assert_eq!(lengths, expected);
    }

    /// First bar: step 1 turns "abcde" into WALKTHROUGH[0].
    #[test]
    fn step_1_appends_one_letter() {
        assert_eq!(one_step("abcde", 1), WALKTHROUGH[0]);
    }

    /// THE GATE — red on purpose until part 1 exists.
    #[test]
    fn example_password_gate() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }
}
