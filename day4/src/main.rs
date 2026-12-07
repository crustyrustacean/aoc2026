// src/main.rs

use common::read_input;

fn get_raw_input(path: &str) -> std::io::Result<String> {
    read_input(path)
}

// ============================================================================
// THE PARSER — shared by both parts
//
//   text  ->  Vec<&str>   one barcode per line, kept as-is
//
// Nothing to split or pair up: every rule in this puzzle is about the
// letters of a single barcode, in order. A `&str` per line is enough, and
// borrowing beats copying — each one points into the input string.
// ============================================================================

// ============================================================================
// PART 1 — SHORTEST REPEATING INSTRUCTION
//
// THE SETUP: the printer takes a short WORD and repeats it forever, cutting
// the output off at the barcode's length. A word "works" for a barcode when
// every readable letter of the barcode matches what the printer produced.
// A `?` matches anything.
//
// THE ANSWER: the smallest word length p for which some word works. In
// string terms, p is called the SHORTEST PERIOD of the barcode.
//
// THE KEY IDEA — WHICH LETTERS MUST AGREE:
//   A word of length p has p "slots". Position i of the output is filled
//   from slot (i mod p) — count along the word and wrap around — so
//   positions p apart always get the SAME letter:
//
//     word:     a b c a b c a b        (word "abc", p = 3)
//     slot:     0 1 2 0 1 2 0 1
//     group 0:  a . . a . . a .        positions 0, 3, 6
//     group 1:  . b . . b . . b        positions 1, 4, 7
//     group 2:  . . c . . c . .        positions 2, 5
//
//   So "does some word of length p work?" becomes a question about the
//   barcode alone — no word ever has to be built:
//
//     p works  <=>  within each group, all READABLE letters agree
//
//   Why that is exact, both directions:
//     -> If every group agrees, build the word: slot r gets group r's
//        letter (any colour when the group is all `?`). The printer then
//        prints that letter at every position in the group, which is what
//        the barcode asked for, wherever it asked for anything.
//     <- If a word works, every readable letter in group r equals the
//        word's slot r, so the group agrees.
//
// THE TRAP — WHY CHECKING NEIGHBOURS IS NOT ENOUGH:
//   With no holes you could just compare each letter to the one p before
//   it: equal neighbours chain together. Holes BREAK the chain. Take `o?v`
//   with p = 1: `o` beside `?` is fine, `?` beside `v` is fine, and yet `o`
//   and `v` share a slot and disagree. A `?` must be SKIPPED, not treated
//   as "same as both sides". That is why each group remembers its first
//   readable letter and tests every later readable one against it.
//
// THE ALGORITHM (the "try in order, stop at the first hit" shape):
//   for p in 1..=n: if p works, the answer is p.
//
//   The loop always finds an answer: p = n puts every position in its own
//   group, and a one-letter group cannot disagree with itself.
//
// COST: per barcode, at most n candidate periods x n letters — under 64
//   checks for an 8-letter barcode. Instant.
// ============================================================================

/// Does SOME instruction word of length `p` reproduce this barcode?
///
/// No word is built here. This only inspects the barcode itself: within
/// each group of positions (those `p` apart), do all readable letters agree?
fn period_works(barcode: &str, p: usize) -> bool {
    // One pass per slot in the word. Group `slot` is the positions
    // slot, slot + p, slot + 2p, ... — every position whose letter the
    // printer would take from this slot.
    for slot in 0..p {
        // The first readable letter this group has shown us. `None` until
        // one turns up; a group of nothing but `?` never leaves it `None`.
        let mut known: Option<char> = None;

        // Walk the group: `skip(slot)` jumps to where the group starts,
        // and `step_by(p)` takes every p-th letter from there.
        for letter in barcode.chars().skip(slot).step_by(p) {
            // A hole constrains nothing — it will take whatever the slot
            // prints. Skip it entirely, and do NOT let it join two letters.
            if letter == '?' {
                continue;
            }

            match known {
                // First readable letter of the group: nothing to clash
                // with yet, so just remember it.
                None => known = Some(letter),

                // A later readable letter. Same as the first? Fine, that is
                // agreement (falls through to the arm below). Different?
                // The slot would have to print two letters at once — no
                // word of this length can work.
                Some(first) if first != letter => return false,
                Some(_) => {}
            }
        }
    }

    // Every group agreed (or was all holes): a word of length p exists.
    true
}

/// The fewest instructions needed to reprint one barcode: the smallest `p`
/// for which a word of length `p` works. Aka the shortest period.
fn shortest_period(barcode: &str) -> usize {
    let n = barcode.chars().count();

    // An empty barcode needs no instructions. Guarded explicitly: the
    // range 1..=0 is empty, so `find` below would have nothing to find.
    if n == 0 {
        return 0;
    }

    // Candidates smallest first. `find` returns the first one that passes
    // and stops looking. The `&` in `&p` copies the usize out of the
    // iterator's item.
    //
    // `expect` can never fire from here on: p = n always works (see THE
    // ALGORITHM), so `find` always finds something.
    (1..=n)
        .find(|&p| period_works(barcode, p))
        .expect("a period equal to the barcode's length always works")
}

fn parse_barcodes(input: &str) -> Vec<&str> {
    // Blank lines, should there be any, are not barcodes.
    input.lines().filter(|line| !line.is_empty()).collect()
}

// PART 1 — pipeline: raw text -> barcodes -> one period each -> sum
fn part1(input: &str) -> u64 {
    parse_barcodes(input)
        .into_iter()
        .map(|barcode| shortest_period(barcode) as u64)
        .sum()
}

// ============================================================================
// PART 2 — ONE GIANT BARCODE
//
// WHAT CHANGES: the document was never a list of barcodes. It is ONE
// barcode with stray newlines scattered through it. Remove them (glue
// every line together, in order) and find the shortest instruction word
// for the result.
//
// WHAT STAYS: the rule. The printer still repeats a word and cuts it off
// at the barcode's length, a `?` still matches anything, and "does some
// word of length p work?" is still "do the readable letters agree within
// every group of positions p apart?". Part 1's `period_works` and
// `shortest_period` are reused WITHOUT ANY CHANGE.
//
// WHY NOT 20000 x 20000: `shortest_period` tries p = 1, 2, 3, ... and
// STOPS at the first that works. Each try costs one pass over the barcode.
// For this input the answer is four digits long, so that is about a
// thousand passes over 20,000 letters — a few tens of millions of letter
// comparisons, well under a tenth of a second. No new algorithm needed;
// if the answer were near 20000 it would be a different story, and then
// the tool would be "only try p values related by divisibility" (if p
// works, so do 2p, 3p, ...).
// ============================================================================

/// Glue every line together into one barcode: the same letters in the same
/// order, with the newlines removed.
fn join_barcodes(barcodes: &[&str]) -> String {
    // `concat` on a slice of `&str` pastes them end to end into a new
    // `String`. The pieces are borrowed from the input, so the result has
    // to be an owned String — it can't point at letters that were never
    // adjacent in the input.
    barcodes.concat()
}

// PART 2 — pipeline: raw text -> one giant barcode -> its shortest period
fn part2(input: &str) -> u64 {
    let giant = join_barcodes(&parse_barcodes(input));
    shortest_period(&giant) as u64
}

fn main() -> std::io::Result<()> {
    let raw_input = get_raw_input("inputs/day_4.txt")?;
    println!("{}", part1(&raw_input)); // 8073
    println!("{}", part2(&raw_input)); // 1861

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    // -- the gates ----------------------------------------------------------
    // The puzzle's example list, one barcode per line, and the answers the
    // puzzle text publishes for them:
    //
    //   rgbrgbrgbr   ->  3      (rgb)
    //   ?rv          ->  2      (vr)
    //   o??v???y     ->  5      (ovyvo)
    //   ??bg?v??     ->  4      (bvbg)
    //   ??b?????     ->  1      (b)
    //   ???          ->  1      (any letter)
    //   ------------------
    //   total        -> 16

    const SAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    #[test]
    fn parse_barcodes_keeps_one_line_each() {
        let barcodes = parse_barcodes(SAMPLE);
        assert_eq!(barcodes.len(), 6);
        assert_eq!(barcodes[0], "rgbrgbrgbr");
        assert_eq!(barcodes[5], "???");
    }

    #[test]
    fn parse_barcodes_skips_blank_lines() {
        assert_eq!(parse_barcodes("rgb\n\n?v\n"), vec!["rgb", "?v"]);
    }

    // -- period_works: the published barcodes, both the pass and the fail --

    #[test]
    fn period_works_rgb_repeats_every_three() {
        assert!(!period_works("rgbrgbrgbr", 1)); // r g b in one slot
        assert!(!period_works("rgbrgbrgbr", 2)); // slot 0 holds r, b, r...
        assert!(period_works("rgbrgbrgbr", 3));
    }

    #[test]
    fn period_works_a_hole_takes_any_letter() {
        // ?rv with p = 2: slot 0 holds positions 0 and 2 — `?` and `v`.
        // Only one readable letter, so nothing to clash with.
        assert!(!period_works("?rv", 1)); // r and v share the single slot
        assert!(period_works("?rv", 2));
    }

    #[test]
    fn period_works_o_v_y_need_five() {
        assert!(!period_works("o??v???y", 4)); // slot 3 holds v ... y
        assert!(period_works("o??v???y", 5)); // o, v, y each get a slot
    }

    #[test]
    fn period_works_b_g_alternate() {
        assert!(!period_works("??bg?v??", 3)); // slot 2 holds b ... v
        assert!(period_works("??bg?v??", 4));
    }

    #[test]
    fn period_works_all_holes_pass_at_every_length() {
        for p in 1..=3 {
            assert!(period_works("???", p));
        }
    }

    #[test]
    fn period_works_own_length_never_fails() {
        // every position is its own group, so nothing can disagree
        assert!(period_works("roygbv", 6));
        assert!(period_works("o??v???y", 8));
    }

    // -- THE TRAP: a hole must not act as "same as both sides" -------------

    #[test]
    fn a_hole_does_not_join_two_different_letters() {
        // o and v share the single slot (p = 1) and disagree. The `?`
        // between them changes nothing — comparing neighbours alone would
        // wrongly pass this one.
        assert!(!period_works("o?v", 1));
        // p = 2 fails too: o and v are STILL together (positions 0 and 2).
        assert!(!period_works("o?v", 2));
        assert!(period_works("o?v", 3)); // each letter in its own slot
    }

    // -- shortest_period: the published answers -----------------------------

    #[test]
    fn shortest_period_matches_every_published_answer() {
        assert_eq!(shortest_period("rgbrgbrgbr"), 3);
        assert_eq!(shortest_period("?rv"), 2);
        assert_eq!(shortest_period("o??v???y"), 5);
        assert_eq!(shortest_period("??bg?v??"), 4);
        assert_eq!(shortest_period("??b?????"), 1);
        assert_eq!(shortest_period("???"), 1);
    }

    #[test]
    fn shortest_period_a_chopped_repeat_still_counts() {
        // "rgb" repeated and cut off mid-chunk: period 3, not 7
        assert_eq!(shortest_period("rgbrgbr"), 3);
    }

    #[test]
    fn shortest_period_no_repeat_is_its_own_length() {
        assert_eq!(shortest_period("roygbv"), 6);
    }

    // -- the oracle ----------------------------------------------------------
    // A second, deliberately DUMB way to answer the same question, written
    // straight from the puzzle text: play the printer, and try every word
    // there is. Far too slow for real use — but it has no clever ideas to
    // get wrong, which makes it the perfect referee for the fast version.

    /// The printer itself: repeat `word` forever, cut the output at `len`.
    fn printer_output(word: &str, len: usize) -> String {
        word.chars().cycle().take(len).collect()
    }

    /// Does `word` reproduce `barcode`? Every readable letter must match;
    /// `?` matches anything.
    fn reproduces(word: &str, barcode: &str) -> bool {
        printer_output(word, barcode.chars().count())
            .chars()
            .zip(barcode.chars())
            .all(|(printed, wanted)| wanted == '?' || printed == wanted)
    }

    /// Every instruction word of exactly `len` letters.
    fn all_words(len: usize) -> Vec<String> {
        const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
        // Zero letters: exactly one word — the empty one.
        if len == 0 {
            return vec![String::new()];
        }
        // Every word one letter shorter, with each colour appended in turn.
        let mut words = Vec::new();
        for shorter in all_words(len - 1) {
            for color in COLORS {
                words.push(format!("{shorter}{color}"));
            }
        }
        words
    }

    /// Brute force: try every word of length 1, then 2, ... until one
    /// reproduces the barcode. Returns that length.
    fn shortest_period_by_brute_force(barcode: &str) -> usize {
        let n = barcode.chars().count();
        (1..=n)
            .find(|&p| {
                all_words(p)
                    .into_iter()
                    .any(|word| reproduces(&word, barcode))
            })
            .expect("the barcode itself, holes filled in, always works")
    }

    #[test]
    fn fast_version_agrees_with_brute_force_on_the_samples() {
        for barcode in parse_barcodes(SAMPLE) {
            assert_eq!(
                shortest_period(barcode),
                shortest_period_by_brute_force(barcode),
                "barcode {barcode}"
            );
        }
    }

    #[test]
    fn fast_version_agrees_with_brute_force_on_tricky_cases() {
        let cases = [
            "?", "r", "rr", "rb", "r?", "?r", "??", "o?v", "r?r", "r?b?r", "??r??r??", "r?y?b?v?",
            "roygbv", "rb?rb?", "???r???r",
        ];
        for barcode in cases {
            assert_eq!(
                shortest_period(barcode),
                shortest_period_by_brute_force(barcode),
                "barcode {barcode}"
            );
        }
    }

    // -- the pipeline --------------------------------------------------------

    #[test]
    fn sample_part1_costs_16() {
        assert_eq!(part1(SAMPLE), 16);
    }

    #[test]
    fn empty_input_costs_nothing() {
        assert_eq!(part1(""), 0);
    }

    // -- PART 2 gates ---------------------------------------------------------

    // The puzzle's part-2 example: a document that is really one barcode
    // with newlines in it. Published answer: 16 (e.g. rrovbrgogryybvro).
    const SAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn join_barcodes_removes_the_newlines() {
        let joined = join_barcodes(&parse_barcodes(SAMPLE2));
        assert_eq!(
            joined,
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
        );
        assert_eq!(joined.chars().count(), 70);
    }

    #[test]
    fn sample2_part2_costs_16() {
        assert_eq!(part2(SAMPLE2), 16);
    }

    #[test]
    fn the_published_part2_word_really_works() {
        // The puzzle offers rrovbrgogryybvro as one valid instruction
        // word. Check that claim directly instead of trusting it: the
        // printer plays that word, the output is chopped at 70, and every
        // readable letter of the joined barcode must match.
        let joined = join_barcodes(&parse_barcodes(SAMPLE2));
        assert!(reproduces("rrovbrgogryybvro", &joined));
        // And no shorter word can: lengths 1..=15 all fail.
        for p in 1..16 {
            assert!(!period_works(&joined, p), "p = {p} should not work");
        }
    }

    #[test]
    fn part2_reuses_part1_functions_on_the_giant_barcode() {
        // part2 must be nothing more than "join, then shortest_period".
        let joined = join_barcodes(&parse_barcodes(SAMPLE2));
        assert_eq!(part2(SAMPLE2), shortest_period(&joined) as u64);
    }

    #[test]
    fn empty_input_part2_is_zero() {
        // An empty barcode needs no instructions.
        assert_eq!(part2(""), 0);
    }
}
