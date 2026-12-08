// src/main.rs

// ============================================================================
// DAY 5
//
//   raw text ──parse──▶ Vec<Button> ──crank──▶ reachable set ──▶ sum
//     (1)                (2)            (3)           (4)
//
//   stage 1  parse_buttons     [DONE] split_whitespace, peel brackets,
//                              sort each token into a Button
//   stage 2  FancyMicrowave    [DONE] Jeff's own design: display =
//                              starting state, controls = the menu
//   stage 3  reachable_values  [DONE, part 1] the crank: pile starts
//                              at the display; 3 rounds of "hold every
//                              value fixed, walk the menu, keep every
//                              landing"
//            every_value      [DONE, part 2] same crank, unbounded:
//                              rounds repeat until a full round adds
//                              nothing (stop = size of pile unchanged)
//   stage 4  part1 / part2     [DONE] machine → crank → sum
//             ──▶ ★ 18957 (Dec 7) · ★ 40767683 (Dec 9). Every line Jeff's.
//
// HOW TO READ A PUZZLE LIKE THIS (the day's hardest-won lesson):
//   The question sentence IS this program, read aloud:
//     "every number reachable"  →  a set of values           (the pile)
//     "at most three presses"   →  3 rounds of menu-walking  (the crank)
//     "distinct, count once"    →  a HashSet  (insert dedupes for free)
//     "the sum"                 →  .sum()
//   Strip the Elves, keep the quantifiers, and the code writes itself.
//   And count the enumeration FIRST: menu 9 × depth 3 means at most
//   9 + 81 + 729 = 819 sequences — a few thousand operations, so
//   "try everything" is legal and IS the solution. No cleverness
//   anywhere; the cleverness was checking the size before panicking.
//
// PART 2 — the quantifier that changed, and what it demanded:
//   "at most three presses" → "any number of presses".
//   The WALK is unbounded, but the POND is not: a 4-digit screen can
//   show only 10,000 values (0..=9999), and an only-growing pile drawn
//   from a finite pond must eventually stabilize. Termination is
//   DETECTED, not declared — there is no round count in the text:
//     stop when the size of the pile doesn't change across a full
//     round  (len before == len after; relative, not absolute —
//     `len > 9999` never fires, some fish are unreachable).
//   GUARD (his design pick: at the insert site): "if a button would
//   push the display past four digits, it does nothing" — so a press
//   landing > 9999 is vetoed, nothing inserted. The press_* functions
//   stay pure arithmetic (screen law lives in the screen-walker, not
//   in the buttons).
//   LOOP: loop+break, condition at the BOTTOM — a counted loop's header
//   can announce its contract because the count is known up front;
//   here the count is discovered BY running, so the check belongs
//   after a full round's work. (First attempt used `while` with the
//   test in the header — it checked "has it grown yet?" before any
//   round ran, and quit instantly.)
//   THE FOSSIL BUG, kept as a lesson: when the guarded insert went in,
//   an unguarded twin survived beside it — every oversized value stuck
//   anyway, the pond lost its bottom, and "stabilize" became "hang."
//   Diagnosed by asking WHY it hung (unbounded growth = guard not
//   binding), fixed by deleting one line. Tests can't catch a valid,
//   type-checking line; only the published numbers can.
// ============================================================================

use common::read_input;
use std::collections::HashSet;

/// A button is one of six KINDS, each carrying the data it needs to act:
/// the digit to append, the multiplier, from/to for digit replacement.
/// The enum is the vocabulary; the press_* functions are the grammar.
#[derive(Clone, Debug, PartialEq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Oct,
    Backspace,
}

/// The machine, Jeff's own design (before being shown one). Two design
/// rules earned today, worth more than the struct:
///   1. The machine is STATELESS per press: `press` takes a value and
///      RETURNS a value, touching no memory. `display` is only the
///      STARTING screen. That statelessness is what lets every path
///      to the same value collapse into one pile entry — the whole
///      reason the tree shrinks to a set. Never make press(&mut self).
///   2. The constructor OWNS its parts: `buttons: Vec<Button>` moved
///      in whole, no indexing, no clones. The first version cloned
///      exactly six slots and silently ate three buttons of the real
///      input — the day's one real bug. "Where do buttons go missing?"
///      was the question that caught it. Copy only when two owners
///      both genuinely need the data.
#[derive(Debug)]
struct FancyMicrowave {
    display: u64,
    controls: Vec<Button>,
}

impl FancyMicrowave {
    fn new(starting_display: u64, buttons: Vec<Button>) -> Self {
        Self {
            display: starting_display,
            controls: buttons,
        }
    }

    fn press(&self, value: u64, button: &self::Button) -> u64 {
        match button {
            Button::Append(d) => press_append(value, *d),
            Button::Multiply(m) => press_multiply(value, *m),
            Button::Divide(d) => press_divide(value, *d),
            Button::Replace(a, b) => press_replace(value, *a, *b),
            Button::Oct => press_oct(value),
            Button::Backspace => press_backspace(value),
        }
    }
}

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

/// Text → Button, one token at a time. The checklist order MATTERS:
///   peel brackets first (every test below needs naked content) →
///   exact words ("oct", "bksp") before prefixes ('*', '/') →
///   the arrow ("->") → and the DEFAULT arm is Append, because once
///   everything else is ruled out, this grammar leaves only bare
///   digits. A parser is a decision order, not a pile of string tools.
///   Tools, told once: trim_*_matches shaves ends; strip_prefix asks
///   "starts with X? here's the rest" (Option = escape hatch, not
///   unwrap-or-die); split_once cuts at the first separator.
fn parse_button(token: &str) -> Button {
    let inner = token.trim_start_matches('[').trim_end_matches(']');

    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Backspace
    } else if let Some(rest) = inner.strip_prefix('*') {
        Button::Multiply(rest.parse::<u64>().expect("digits after *"))
    } else if let Some(rest) = inner.strip_prefix('/') {
        Button::Divide(rest.parse::<u64>().expect("digits after /"))
    } else if let Some((a, b)) = inner.split_once("->") {
        Button::Replace(
            a.chars().next().expect("digit before ->"),
            b.chars().next().expect("digit after ->"),
        )
    } else {
        Button::Append(inner.parse::<u64>().expect("bare digits"))
    }
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line.split_whitespace().map(parse_button).collect()
}

// ---------------------------------------------------------------------------
// The six buttons. Each is one operator, and each body is a hand trace
// from Dec 6 turned into code. The day's dictionaries, kept as comments:
//
//   DIGIT WORDS (rightmost digit / append a digit):
//     61 = 6×10 + 1  —  that IS the quotient and remainder of 61 ÷ 10.
//     Place value from school is division by the base:
//       rightmost digit  = n % 10      (bksp drops it: n / 10)
//       stick d on the right = slide, then drop: n * 10 + d
//     (oct is the SAME machine with 8 in the base's slot — 49 = 6×8 + 1,
//     which is why "six groups of eight, one left over" writes "61".)
//     Edge cases live in TESTS, not in the code: append's "0 is
//     replaced" and replace's "no match changes nothing" needed no `if`
//     — the formulas already did the right thing. The spec sentence is
//     the test, and the test is how you know. (Lesson of append: run
//     the formula BEFORE trusting anyone's "you'll need an if here".)
// ---------------------------------------------------------------------------

/// [*A]: plain arithmetic on whatever the screen currently shows.
/// (First trace of the project taught this: from 99, [*9] → 891,
/// because buttons act on the CURRENT screen, not an earlier one.)
fn press_multiply(value: u64, multiplier: u64) -> u64 {
    value * multiplier
}

/// [/A]: integer division already rounds down in Rust; 99/2 is 49,
/// no rounding call needed. The bullet's "twice gives 2" taught the
/// chain shape: the output of one press feeds the next (118 → 16 → 2) —
/// a preview of the crank below.
fn press_divide(value: u64, divisor: u64) -> u64 {
    value / divisor
}

/// [bksp]: "remove the rightmost digit" = the quotient of ÷10.
/// The one-digit rule needs no code: 9/10 and 0/10 both give 0,
/// exactly what the bullet's sentence promised.
fn press_backspace(value: u64) -> u64 {
    value / 10
}

/// [A]: slide every digit one place left (×10 opens an empty box),
/// then drop the new digit in. 9 → 90 → 93 for append 3 on 9.
/// Zero needs no `if`: 0*10 + 9 = 9, the bullet's replace-rule for free.
fn press_append(value: u64, digit: u64) -> u64 {
    value * 10 + digit
}

/// [oct]: rewrite the digits in base 8 — divide by 8, keep quotient
/// and remainder, stop at 0, read remainders backwards. Derived by
/// hand BEFORE the shortcut existed: 49 = 6×8 + 1 → "61".
/// format!("{:o}") is that loop in one call; parse turns the digit
/// string back into a number. format/parse always come in pairs.
fn press_oct(value: u64) -> u64 {
    format!("{:o}", value).parse::<u64>().unwrap()
}

/// [A->B]: the screen as a STRING of digit characters, not a number —
/// arithmetic has no "find the 1". Three moves: to_string → replace
/// (every instance) → parse back. No-match is free: replace on 49 with
/// 1->9 changes nothing, the round trip is identity, no `if` needed.
fn press_replace(value: u64, from: char, to: char) -> u64 {
    let s = value.to_string();
    let replaced = s.replace(from, &to.to_string());
    replaced.parse::<u64>().unwrap()
}

/// The crank — the whole solution in four lines of idea:
///   choices are ENUMERATED, never decided (lock combination, not riddle):
///   the same menu, at every stop, re-listed depth times.
/// Hold every value fixed, walk the whole menu, keep every landing
/// spot; repeat until the press budget runs out. The picture on paper
/// (the "tree") is never built — the loops PRODUCE the same paths it
/// draws: one round = one level, `frontier` = the row being expanded.
/// `seen` is the pile that keeps each value once, so dedup — the
/// puzzle's "count each distinct number once" — is insert's day job.
/// Frontier must be a FROZEN snapshot (collect into a Vec) because
/// Rust rightly refuses to walk a set while adding to it.
/// Cost: ≤ 819 sequences × 9 presses — a few thousand operations, well
/// under a millisecond. The size check is what makes brute force legal.
fn reachable_values(microwave: &FancyMicrowave) -> HashSet<u64> {
    // The pile seeds from the machine's STARTING display — the screen's
    // state before anyone touches a button ("at most" includes zero
    // presses). Not hardcoded 0: a microwave already showing 42 must
    // grow from 42 with no logic change.
    let mut seen: HashSet<u64> = HashSet::from([microwave.display]);

    for _round in 0..3 {
        let frontier: Vec<u64> = seen.iter().copied().collect();

        for v in frontier {
            for b in &microwave.controls {
                seen.insert(microwave.press(v, &b));
            }
        }
    }

    seen
}

/// The crank, part 2: the same engine with the count DISCOVERED, not
/// declared. "Any number of presses" = repeat rounds until a full
/// round adds nothing (his sentence: "stop when the size of the pile
/// doesn't change"). The guard lives HERE, at the insert site — his
/// design pick: a press landing >9999 is vetoed ("does nothing" per
/// the spec), keeping the press_* functions pure arithmetic; the
/// screen's law belongs to the screen-walker. Termination is guaranteed
/// (only-growing pile, finite 10,000-value pond) and DETECTED by
/// comparing len before/after each round — relative, not absolute:
/// `len > 9999` would never fire, the pond has unreachable fish.
fn every_value(microwave: &FancyMicrowave) -> HashSet<u64> {
    let mut seen: HashSet<u64> = HashSet::from([microwave.display]);

    loop {
        let size_before = seen.len(); // capture ONCE per round, before its work
        let frontier: Vec<u64> = seen.iter().copied().collect();
        for v in frontier {
            for b in &microwave.controls {
                let result = microwave.press(v, &b);
                if result <= 9999 {
                    // the guard: check the LANDING, not the source —
                    // 6000 is allowed to exist and even to halve.
                    seen.insert(result);
                }
            }
        }

        if seen.len() == size_before {
            break; // a full round added nothing: the pile is final, forever
        }
    }

    seen
}

/// The pipeline: input → buttons → machine → pile → one number.
/// part1's contract: take the puzzle's OWN input, return the answer.
/// (The one time it ignored `_input` and hand-built buttons, it
/// couldn't be wrong about the real machine — because it never met it.)
fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let fancy_microwave = FancyMicrowave::new(0, buttons);
    reachable_values(&fancy_microwave).iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let fancy_microwave = FancyMicrowave::new(0, buttons);
    every_value(&fancy_microwave).iter().sum()
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_5.txt")?;
    println!("{}", part1(&raw_input)); // 18957 — accepted Dec 7
    println!("{}", part2(&raw_input)); // 40767683 — accepted Dec 9
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- the gates ----------------------------------------------------------
    // Two kinds of test, both rules worth keeping:
    //   SPEC TESTS: every tricky sentence in the puzzle text becomes one
    //     assert. Edge cases are captured in tests, never reasoned into
    //     existence; if the obvious code passes, the case never belonged
    //     to this button.
    //   GATE TESTS: the example machine must reproduce the puzzle's
    //     published numbers (4268, and the count). A gate that disagrees
    //     with the puzzle text is information: the 21 vs 22 audit found
    //     the published list quietly omits the no-press value 0 — our
    //     program out-audited the spec, and the gate was corrected to
    //     22, with the reasoning written down where the number lives.

    #[test]
    fn multiply_99_by_9_gives_891() {
        assert_eq!(press_multiply(99, 9), 891);
    }

    #[test]
    fn multiply_leaves_zero_alone() {
        assert_eq!(press_multiply(0, 9), 0);
    }

    #[test]
    fn divide_118_by_7_gives_16() {
        assert_eq!(press_divide(118, 7), 16)
    }

    #[test]
    fn divide_118_by_7_twice_gives_2() {
        let after_first = press_divide(118, 7);
        assert_eq!(after_first, 16);
        assert_eq!(press_divide(after_first, 7), 2);
    }

    #[test]
    fn backspace_removes_the_rightmost_digit() {
        assert_eq!(press_backspace(61), 6);
    }

    #[test]
    fn backspace_returns_zero_with_single_digit() {
        assert_eq!(press_backspace(9), 0)
    }

    #[test]
    fn backspace_leaves_zero_alone() {
        assert_eq!(press_backspace(0), 0);
    }

    #[test]
    fn append_the_number() {
        assert_eq!(press_append(9, 9), 99);
        assert_eq!(press_append(99, 9), 999);
        assert_eq!(press_append(33, 3), 333);
    }

    #[test]
    fn append_onto_zero_follows_the_spec_sentence() {
        assert_eq!(press_append(0, 9), 9);
        assert_eq!(press_append(0, 3), 3);
    }

    #[test]
    fn oct_rewrites_49_as_61() {
        assert_eq!(press_oct(49), 61);
    }

    #[test]
    fn oct_twice_on_123_matches_the_spec() {
        assert_eq!(press_oct(123), 173);
        assert_eq!(press_oct(173), 255);
    }

    #[test]
    fn oct_on_zero_is_zero() {
        assert_eq!(press_oct(0), 0);
    }

    #[test]
    fn replace_1_to_9_turns_81_into_89() {
        assert_eq!(press_replace(81, '1', '9'), 89);
    }

    #[test]
    fn replace_with_no_matches_does_nothing() {
        assert_eq!(press_replace(49, '1', '9'), 49);
    }

    #[test]
    fn replace_hits_every_instance() {
        assert_eq!(press_replace(101, '1', '8'), 808);
    }

    #[test]
    fn replace_on_zero_follows_the_bullet() {
        assert_eq!(press_replace(0, '0', '8'), 8);
    }

    #[test]
    fn parse_button_sorts_every_shape() {
        assert_eq!(parse_button("[oct]"), Button::Oct);
        assert_eq!(parse_button("[bksp]"), Button::Backspace);
        assert_eq!(parse_button("[*8]"), Button::Multiply(8));
        assert_eq!(parse_button("[/7]"), Button::Divide(7));
        assert_eq!(parse_button("[1->9]"), Button::Replace('1', '9'));
        assert_eq!(parse_button("[3]"), Button::Append(3)); // the default arm
    }

    #[test]
    fn parse_buttons_reads_a_whole_line() {
        let buttons = parse_buttons("[*8] [oct] [0->9] [*7] [/2] [1->9] [bksp] [3] [2]");
        assert_eq!(buttons.len(), 9);
    }

    #[test]
    fn part1_reaches_4268() {
        let raw_buttons = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse_buttons(raw_buttons);
        let fancy_test_microwave = FancyMicrowave::new(0, buttons);
        let values = reachable_values(&fancy_test_microwave);
        assert_eq!(values.iter().sum::<u64>(), 4268); // the puzzle's published total
        assert_eq!(values.len(), 22); // 21 published + 0 itself (the "no presses" value; adds nothing to the sum)
    }

    #[test]
    fn part2_reaches_35332647() {
        let raw_buttons = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse_buttons(raw_buttons);
        let fancy_test_microwave = FancyMicrowave::new(0, buttons);
        let values = every_value(&fancy_test_microwave);
        assert_eq!(values.iter().sum::<u64>(), 35332647); // the puzzle's published total
        assert!(values.len() < 10000); // the pond has unreachable fish — exact count is not published
    }
}
