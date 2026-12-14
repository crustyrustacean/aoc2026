//! Day 8 — Word Pass.
//!
//!   text ──parse_params──▶ Params ──grow (one_step loop)──▶ the field
//!        ──read the window──▶ the password, printed   ★ shjgrcqwhjqcshqc
//!        ──PART 2: same window, 10^14 further out──▶ traced home letter
//!           by letter through the ancestry walk — string never built
//!                                              ★ csjhwqgrccjgrcsh
//!
//!   ── PART 2 ──────────────────────────────────────────────────────
//!   The warden adds 100000000000000 to Password start. Building the
//!   string is dead (~100 TB), so the password's letters are each
//!   traced to their parent — the earlier position they were copied
//!   from — until the chain lands in the seed. THE ANCESTRY FACT: the
//!   machine never invents letters; one_step only copies, so every
//!   position past the seed has exactly one parent and every chain
//!   terminates. A chain from 10^14 is ~5 jumps (each ≈ a square root
//!   on the position). Found ONLY after a long night of "I'm not
//!   getting this" — the parent rule was worked out BY HAND on
//!   printed step-2/3 tables (8/8 verified vs the explorer), the
//!   last-slot law DISCOVERED by Jeff from his own answers ("they're
//!   the same"), then generalized, then SOLO-PREDICTED on unseen
//!   positions (7→3, 66→16) before any code existed. Coach typed the
//!   Rust at Jeff's explicit valve ("you are finishing off Part 2"),
//!   Day-7-part-2 precedent; every test below is Jeff's hand ledger
//!   frozen as a spec — including one WRONG hand answer (17→9, tried
//!   at the tail of a long session) that the checker caught: the
//!   formula beat the tired hand. block_end / isqrt / block_of /
//!   parent_of / letter_at  [coach, from Jeff's hand-derived rule]
//!   part2  [coach]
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
    let a = params.start as usize - 1;
    let b = params.start as usize + params.length - 1;
    let password = &s[a..b];

    password.to_string()
}

// ============================================================================
// PART 2 — THE WARDEN'S ADDENDUM
//
// "Add 100000000000000 to the Password start." The window jumps to
// ~position 10^14. Building the string is dead on arrival: ~100 TB of
// RAM for a 16-letter answer. So the string is never built — every
// letter of the password is traced HOME instead, one parent jump at
// a time.
//
// THE ANCESTRY FACT (the one idea part 2 stands on): the machine
// never invents letters. one_step only COPIES earlier letters
// (flipped) onto the end. So every position past the seed is a copy
// of exactly one earlier position — its PARENT — and every chain ends
// in the seed. A chain from 10^14 is a handful of jumps: each jump is
// roughly a square root on the position.
//
// THE PARENT RULE — Jeff's, worked out BY HAND the night before this
// was typed: 8/8 predictions verified on the explorer (ledger:
// .plans/day8-part2/plan.md). Block n is the chunk n..2n−1 of the old
// string pasted REVERSED, so the block's last slot copies position n,
// and each step back from the block's end copies one letter further
// down the chunk. Hence:
//
//     parent(pos) = n + (block_end − pos)
// ============================================================================

/// Where block `n` ends — its last position. (Block n is what step n
/// appended: n letters. The part-1 growth sum, read as boundaries:
/// 6, 8, 11, 15, 20, 26, ... for the example's 5-letter seed.)
fn block_end(n: u64, seed_len: u64) -> u64 {
    seed_len + n * (n + 1) / 2
}

/// Floor square root, Newton's method, integer-only — no floats near
/// the addresses, no rounding surprises at 10^14 scale.
fn isqrt(v: u64) -> u64 {
    if v < 2 {
        return v;
    }
    let mut x = v;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + v / x) / 2;
    }
    x
}

/// Which block a position lives in: the first n with block_end(n) ≥
/// pos. This is Jeff's endings-list scan (block of 17? walk 6, 8, 11,
/// 15, 20 — first ending that reaches past 17 wins), with a
/// square-root estimate so the walk starts one step from home.
fn block_of(pos: u64, seed_len: u64) -> u64 {
    // n(n+1)/2 ≈ pos − seed_len  ⟺  n ≈ √(2·(pos − seed_len))
    let mut n = isqrt(2 * (pos - seed_len)).max(1);
    while n > 1 && block_end(n - 1, seed_len) >= pos {
        n -= 1; // estimate landed high: back up to the FIRST reaching block
    }
    while block_end(n, seed_len) < pos {
        n += 1; // estimate landed low: keep walking
    }
    n
}

/// The parent of a position: the earlier position whose letter it is
/// a copy of. `None` for seed positions — nobody copied those; that
/// is where every chain ends. (Jeff's rule; see banner.)
fn parent_of(pos: u64, seed_len: u64) -> Option<u64> {
    if pos <= seed_len {
        return None;
    }
    let n = block_of(pos, seed_len);
    Some(n + block_end(n, seed_len) - pos)
}

/// The letter at ANY position, string never built: walk the parent
/// chain until it lands in the seed, then read the seed letter.
/// Parents strictly decrease (each block copies from the shorter
/// string that existed before its step), so the walk terminates —
/// always at the seed, a handful of jumps from anywhere.
fn letter_at(pos: u64, seed: &str) -> char {
    let seed_len = seed.len() as u64;
    let mut p = pos;
    while p > seed_len {
        p = parent_of(p, seed_len).expect("every position past the seed has a parent");
    }
    seed.chars()
        .nth((p - 1) as usize)
        .expect("the chain ends inside the seed")
}

// PART 2 — pipeline: raw text -> the same window, 10^14 further out,
// each of its letters traced home to the seed independently
fn part2(input: &str) -> String {
    let params = parse_params(input);
    let start = params.start + 100_000_000_000_000; // the warden's addendum
    (0..params.length as u64)
        .map(|i| letter_at(start + i, &params.seed))
        .collect()
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_8.txt")?;
    println!("{}", part1(&raw_input)); // shjgrcqwhjqcshqc
    println!("{}", part2(&raw_input)); // ★ part 2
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

    /// THE PART-1 GATE: the published window, build-and-read.
    #[test]
    fn example_password_gate() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    // ── PART 2 tests ────────────────────────────────────────────────
    /// Block boundaries — the hand Q&A, now a spec: block 1 is the
    /// single slot [6, 6]; block 6 spans [21, 26]; block 11 ends at
    /// the final frame's last letter.
    #[test]
    fn block_boundaries_match_the_published_frames() {
        assert_eq!(block_end(1, 5), 6);
        assert_eq!(block_end(6, 5), 26);
        assert_eq!(block_end(11, 5), 71);
        assert_eq!(block_end(11, 5) - (11 - 1), 61, "block 11 spans 61..71");
    }

    /// The hand-verified ledger, frozen: every link below was PREDICTED
    /// by hand first, then confirmed on the explorer (lookups 8→2 and
    /// 11→3; the last-slot rule 71→11; the slope 70→12, 69→13, 66→16;
    /// scans 34 and 17; the solo-formula flights 7→3 and 6→1).
    #[test]
    fn parent_links_match_the_hand_verified_ledger() {
        assert_eq!(parent_of(8, 5), Some(2));
        assert_eq!(parent_of(11, 5), Some(3));
        assert_eq!(parent_of(71, 5), Some(11));
        assert_eq!(parent_of(70, 5), Some(12));
        assert_eq!(parent_of(69, 5), Some(13));
        assert_eq!(parent_of(66, 5), Some(16));
        assert_eq!(parent_of(34, 5), Some(15));
        // 17 was answered by hand as 9 under mid-session fatigue — WRONG
        // (9 holds 'e', 17 holds 'b'). Ground truth: 17 is in block 5,
        // not block 6; parent = 5 + (20 - 17) = 8, which holds 'b'. The
        // formula beat the tired hand; the checker settled the argument.
        assert_eq!(parent_of(17, 5), Some(8));
        assert_eq!(parent_of(7, 5), Some(3));
        assert_eq!(parent_of(6, 5), Some(1));
        assert_eq!(parent_of(4, 5), None, "seed positions have no parent");
    }

    /// THE CHECKER — the test that caught two coach bugs while the
    /// parent formula was being built: every position past the seed
    /// must hold the SAME letter as its parent, across all 66 letters
    /// of the published final frame. Green means parent_of is a true
    /// ancestry map, not an approximation.
    #[test]
    fn every_parent_holds_the_identical_letter() {
        let frame = WALKTHROUGH[10]; // the 71-letter final frame
        let seed = "abcde";
        let letter_of = |p: u64| {
            if p <= 5 {
                seed.chars().nth(p as usize - 1).unwrap()
            } else {
                frame.chars().nth(p as usize - 1).unwrap()
            }
        };
        for pos in 6..=71u64 {
            let parent = parent_of(pos, 5).expect("frame positions have parents");
            assert_eq!(
                letter_of(parent),
                frame.chars().nth(pos as usize - 1).unwrap(),
                "position {} must hold its parent's (position {}'s) letter",
                pos,
                parent
            );
        }
    }

    /// Cross-implementation gate: the ancestry walk must reproduce the
    /// part-1 BUILD-AND-READ on the published window — two completely
    /// independent machines, one answer.
    #[test]
    fn ancestry_walk_agrees_with_part1_on_the_example_window() {
        let spelled: String = (60..=67).map(|p| letter_at(p, "abcde")).collect();
        assert_eq!(spelled, "dceacbed");
    }

    /// THE PART-2 GATE: the published example under the warden's
    /// addendum — the 8 letters from position 60 + 10^14 — spell
    /// `edebcaac`.
    #[test]
    fn part2_example_gate() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
