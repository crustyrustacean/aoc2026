//! Day 7 — Lava Flows.
//!
//!   text ──parse_rules──▶ Rules ──resolve──▶ SHOVEL's coordinates
//!        ──▶ the pair, printed            ★ (11830, 11144), Dec 12.
//!   PART 2: rules ──equations──▶ RREF ──▶ X's coordinates
//!        ──▶ the pair, printed            ★ (12567, 15474), Dec 12.
//!
//!   Rules / Rule      [Jeff] ONE lookup table: name → the rule that
//!                            defines it. The enum arms ARE the grammar:
//!                            At / From / Between — Jeff's three rules
//!                            ("given / transform / midpoint"), read out
//!                            of the puzzle text before any code existed.
//!   parse_rules       [Jeff] universal cut (split_once(" is "), then
//!                            first-word) + router: match the word, one
//!                            arm per shape. Each arm cuts again and files.
//!   Rules::insert     [Jeff, solo] the write door (todo!() → green solo).
//!   Rules::rule_for   [Jeff, solo] the read door — the walk's workhorse.
//!   resolve           [Jeff + coach seam] WALK-FROM-SHOVEL (chosen for
//!                            "clear purpose"): worklist = questions owed,
//!                            known = answers pile. At fires immediately;
//!                            Between/From demand missing suppliers and
//!                            re-queue themselves (oldest-first queue).
//!                            The fire halves (midpoint/offset) completed
//!                            by coach at Jeff's valve ask; demand halves
//!                            and the queue conversion are Jeff's.
//!   part1             [Jeff] parse, target = "SHOVEL" (the question as
//!                            data), resolve, return the pair.
//!
//!   ── PART 2 ──────────────────────────────────────────────────────
//!   The part-2 reading (found ONLY after two hours of dead ends —
//!   strokes, crossings, anagram islands — and confirmed against a
//!   community solution, then re-derived soundly): every rule is a
//!   LINEAR EQUATION over all names simultaneously, not a substitution.
//!   The X hangs off a provably floating island (X = RHD = QS, but the
//!   chain dies at the undefined VSFC), yet the system's ENTANGLED
//!   equations pin it anyway — invisible to any walk, obvious to a
//!   simultaneous solve. Coach built this half at Jeff's explicit
//!   valve ("You do it, explain in detail").
//!   build_equations  [coach] one equation per rule line: At → v = c;
//!                            From → v − base = δ; Between → 2v − a − b = 0.
//!   rref_axis        [coach] exact Gauss–Jordan (Frac over i128 —
//!                            measured headroom 104 bits) per axis;
//!                            a variable is DETERMINED only when its
//!                            pivot row is a unit vector (clean).
//!   part2            [coach] X's coordinates from the solve.
//!
//! The trick the input hides: 182 names are defined CONTRADICTORILY,
//! but every contradiction lives OFF the SHOVEL demand chain (checked:
//! 150 names needed, zero ambiguous). Relevance is decided by name-
//! containment alone — the parser never needed the coordinates.

use common::read_input;
use std::collections::{BTreeMap, HashMap};

/// One instruction line, after the cut. The variant names are the
/// grammar words; Jeff's three rules map 1:1 onto them:
///   given outright        -> At
///   transform from one    -> From
///   midpoint of two       -> Between
/// (Same animal as Day 2's six-arm Direction enum: the arms ARE the
/// shapes the data comes in.)
#[derive(Debug, PartialEq)]
enum Rule {
    /// "X is at 123,456"
    At { x: i64, y: i64 },
    /// "Y is -2,+8 from X"
    From { dx: i64, dy: i64, base: String },
    /// "Z is between X and Y"
    Between { a: String, b: String },
}

/// The lookup table Jeff's eyes ran on during the example walkthrough:
/// name -> the one rule that defines it. (Day 6's Wires keyed by u64
/// because lights were NUMBERS; these keys are WORDS, so String.)
#[derive(Debug, Default)]
struct Rules {
    by_name: HashMap<String, Rule>,
}

impl Rules {
    /// File a name under its rule.
    fn insert(&mut self, name: &str, rule: Rule) {
        self.by_name.insert(name.to_string(), rule);
    }

    /// Look a name up. None when the table has never heard of it.
    fn rule_for(&self, name: &str) -> Option<&Rule> {
        self.by_name.get(name)
    }
}

/// text ──▶ (name, Rule) for EVERY line, in order. The shared cutter:
/// the map collector (part 1) keeps last-wins; the list collector
/// (part 2) keeps ALL lines, duplicates included — the simultaneous
/// system needs every equation to pin the X.
fn cut_line(line: &str) -> Option<(&str, Rule)> {
    let (name, rest) = line.split_once(" is ")?;

    let (word, tail) = rest.split_once(' ')?;

    match word {
        "at" => {
            let (a, b) = tail.split_once(',')?;
            Some((
                name,
                Rule::At {
                    x: a.parse::<i64>().unwrap(),
                    y: b.parse::<i64>().unwrap(),
                },
            ))
        }
        "between" => {
            let (a, b) = tail.split_once(" and ")?;
            Some((
                name,
                Rule::Between {
                    a: a.to_string(),
                    b: b.to_string(),
                },
            ))
        }
        _ => {
            // The from-shape: numbers first ("+17,-161 from A"), caught
            // by NOT being a keyword. Its fingerprint is absence.
            let (_kw, base) = tail.split_once(' ')?;
            let (x, y) = word.split_once(',')?;
            Some((
                name,
                Rule::From {
                    dx: x.parse::<i64>().unwrap(),
                    dy: y.parse::<i64>().unwrap(),
                    base: base.to_string(),
                },
            ))
        }
    }
}

/// The part-1 table: name -> the LAST rule that defines it (walk
/// semantics, verified by the star).
fn parse_rules(input: &str) -> Rules {
    let mut rules = Rules::default();
    for line in input.lines() {
        if let Some((name, rule)) = cut_line(line) {
            rules.insert(name, rule);
        }
    }
    rules
}

/// The part-2 list: every rule line, duplicates and contradictions
/// included. 807 lines = 807 equations.
fn parse_all_rules(input: &str) -> Vec<(String, Rule)> {
    input
        .lines()
        .filter_map(|line| cut_line(line).map(|(n, r)| (n.to_string(), r)))
        .collect()
}

fn resolve(rules: &Rules, target: &str) -> (i64, i64) {
    let mut known: HashMap<String, (i64, i64)> = HashMap::new();
    let mut worklist: Vec<&str> = vec![target];

    // Oldest-first (queue): serve demanded names BEFORE re-queued cards.
    // (pop() served newest-first, which re-asked SHOVEL forever.)
    while !worklist.is_empty() {
        let name = worklist.remove(0);
        if known.contains_key(name) {
            continue;
        }

        let Some(rule) = rules.rule_for(name) else {
            continue;
        };

        match rule {
            Rule::At { x, y } => {
                known.insert(name.to_string(), (*x, *y));
            }
            // FIRE-OR-DEMAND: a card either fires NOW (suppliers known)
            // or demands them + re-queues itself for another look.
            Rule::Between { a, b } => match (known.get(a), known.get(b)) {
                (Some(p), Some(q)) => {
                    known.insert(name.to_string(), ((p.0 + q.0) / 2, (p.1 + q.1) / 2));
                }
                _ => {
                    if !known.contains_key(a) {
                        worklist.push(a);
                    }
                    if !known.contains_key(b) {
                        worklist.push(b);
                    }
                    worklist.push(name);
                }
            },
            Rule::From { base, dx, dy } => match known.get(base) {
                Some(p) => {
                    known.insert(name.to_string(), (p.0 + dx, p.1 + dy));
                }
                _ => {
                    if !known.contains_key(base) {
                        worklist.push(base);
                    }
                    worklist.push(name);
                }
            },
        }
    }

    known
        .get(target)
        .copied()
        .expect("target was never resolved")
}

/// The published answer is a coordinate pair ("10185,13797"), so part1
/// returns the pair, not one number.
fn part1(input: &str) -> (i64, i64) {
    let rules = parse_rules(input);
    let target = "SHOVEL";

    resolve(&rules, target)
}

/// ── PART 2 ─────────────────────────────────────────────────────────
/// Exact rational: n/d with d > 0, always gcd-reduced. i128 because
/// elimination was measured to grow entries to at most 23 bits on this
/// input (headroom 104).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    n: i128,
    d: i128,
}

impl Frac {
    const ZERO: Frac = Frac { n: 0, d: 1 };

    fn new(n: i128, d: i128) -> Self {
        let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
        let g = gcd(n.abs(), d.abs());
        if g == 0 {
            return Frac::ZERO;
        }
        Frac { n: n / g, d: d / g }
    }

    fn is_zero(self) -> bool {
        self.n == 0
    }
    #[allow(dead_code)] // API completeness: elimination only subtracts.
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.n * o.n, self.d * o.d)
    }
    fn div(self, o: Frac) -> Frac {
        debug_assert!(!o.is_zero(), "division by zero fraction");
        Frac::new(self.n * o.d, self.d * o.n)
    }
}

/// Euclid's gcd (i128::gcd is stable but a tiny helper is clearer here).
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// One rule as a linear equation: sum(coeff[v] * pos(v)) = konst.
/// The equation is IDENTICAL for both axes — only the constant differs —
/// so coefficients are shared and each axis carries its own constant.
struct Veq {
    coeffs: Vec<(usize, Frac)>, // variable index -> coefficient (sparse)
    kx: Frac,
    ky: Frac,
}

/// Rules ──▶ the linear system. Every rule LINE participates (including
/// contradictory duplicates and at-copies): the simultaneity is the
/// whole point. Names mentioned but never defined (X!, VSFC) become
/// unknowns like any other.
fn build_equations(all: &[(String, Rule)]) -> (Vec<&str>, Vec<Veq>) {
    // Every name that appears anywhere: defined names + referenced ones.
    let mut names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    for (_, rule) in all {
        match rule {
            Rule::At { .. } => {}
            Rule::From { base, .. } => names.push(base),
            Rule::Between { a, b } => {
                names.push(a);
                names.push(b);
            }
        }
    }
    names.sort_unstable();
    names.dedup();
    let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &s)| (s, i)).collect();

    let mut eqs = Vec::new();
    for (name, rule) in all {
        let mut coeffs = Vec::new();
        let (kx, ky);
        match rule {
            Rule::At { x, y } => {
                coeffs.push((idx[name.as_str()], Frac::new(1, 1)));
                (kx, ky) = (*x as i128, *y as i128);
            }
            Rule::From { dx, dy, base } => {
                coeffs.push((idx[name.as_str()], Frac::new(1, 1)));
                coeffs.push((idx[base.as_str()], Frac::new(-1, 1)));
                (kx, ky) = (*dx as i128, *dy as i128);
            }
            Rule::Between { a, b } => {
                // 2*name - a - b = 0  (avoids fractions in the equation)
                coeffs.push((idx[name.as_str()], Frac::new(2, 1)));
                coeffs.push((idx[a.as_str()], Frac::new(-1, 1)));
                coeffs.push((idx[b.as_str()], Frac::new(-1, 1)));
                (kx, ky) = (0 as i128, 0 as i128);
            }
        }
        eqs.push(Veq {
            coeffs,
            kx: Frac::new(kx, 1),
            ky: Frac::new(ky, 1),
        });
    }
    (names, eqs)
}

/// Exact Gauss–Jordan (full RREF) for ONE axis. Returns one entry per
/// variable: Some(value) when the variable's pivot row is a UNIT vector
/// (determined by the system alone), None when it is free (floats with
/// the system's degrees of freedom).
fn rref_axis(n: usize, eqs: &[Veq], x_axis: bool) -> Vec<Option<Frac>> {
    // Sparse rows: (var -> coeff), constant. Rows here have 2-5 entries,
    // so sparse beats dense by orders of magnitude.
    let mut rows: Vec<(BTreeMap<usize, Frac>, Frac)> = eqs
        .iter()
        .map(|e| {
            let map: BTreeMap<usize, Frac> = e.coeffs.iter().map(|&(v, c)| (v, c)).collect();
            let k = if x_axis { e.kx } else { e.ky };
            (map, k)
        })
        .collect();
    let m = rows.len();

    let mut pivot_row_of_col: HashMap<usize, usize> = HashMap::new();
    let mut rank = 0usize;

    for col in 0..n {
        if rank == m {
            break;
        }
        // Find a row (at or below `rank`) with a nonzero entry in `col`.
        let Some(sel) = (rank..m).find(|&r| rows[r].0.get(&col).map_or(false, |f| !f.is_zero()))
        else {
            continue;
        };
        rows.swap(rank, sel);

        // Normalize the pivot row so the pivot entry is exactly 1.
        let pv = *rows[rank].0.get(&col).unwrap();
        for f in rows[rank].0.values_mut() {
            *f = f.div(pv);
        }
        rows[rank].1 = rows[rank].1.div(pv);

        // Eliminate `col` from every OTHER row (full Jordan, so no
        // back-substitution pass is needed later).
        let prow = rows[rank].0.clone();
        let pk = rows[rank].1;
        for r in 0..m {
            if r == rank {
                continue;
            }
            let Some(f) = rows[r].0.get(&col).copied() else {
                continue;
            };
            if f.is_zero() {
                continue;
            }
            for (&c, &pval) in &prow {
                let e = rows[r].0.entry(c).or_insert(Frac::ZERO);
                *e = e.sub(f.mul(pval));
                if e.is_zero() {
                    rows[r].0.remove(&c);
                }
            }
            rows[r].1 = rows[r].1.sub(f.mul(pk));
        }

        pivot_row_of_col.insert(col, rank);
        rank += 1;
    }

    // Consistency: an all-zero row with a nonzero constant means the
    // rule lines contradict each other (verified not to happen here).
    for r in rank..m {
        if rows[r].0.is_empty() && !rows[r].1.is_zero() {
            panic!("rule system is contradictory");
        }
    }

    // Extract: determined ⟺ the pivot row holds ONLY its own variable.
    let mut out = vec![None; n];
    for (&col, &r) in &pivot_row_of_col {
        let (map, k) = &rows[r];
        if map.len() == 1 && map.contains_key(&col) {
            out[col] = Some(*k);
        }
    }
    out
}

fn part2(input: &str) -> (i64, i64) {
    let all = parse_all_rules(input);
    let (names, eqs) = build_equations(&all);
    let n = names.len();
    let xs = rref_axis(n, &eqs, true);
    let ys = rref_axis(n, &eqs, false);

    let xi = names
        .iter()
        .position(|&v| v == "X")
        .expect("X is referenced by the rules");
    let fx = xs[xi].expect("X is determined by the system");
    let fy = ys[xi].expect("X is determined by the system");
    debug_assert_eq!(fx.d, 1, "X.x should be an integer");
    debug_assert_eq!(fy.d, 1, "X.y should be an integer");
    (fx.n as i64, fy.n as i64)
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_7.txt")?;
    // {:?}: a tuple has Debug, not Display (same wall Day 6 hit).
    println!("{:?}", part1(&raw_input));
    println!("{:?}", part2(&raw_input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Generator 0 — the puzzle's own example, verbatim (8 lines).
    /// Raw string: nothing is escaped, so this is a byte-for-byte
    /// paste from the puzzle text. (Test Articulation Card, Dec 3.)
    const EXAMPLE: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn probe_example_terminates() {
        let rules = parse_rules(EXAMPLE);
        let answer = resolve(&rules, "SHOVEL");
        println!("EXAMPLE resolved: {answer:?}");
    }

    #[test]
    fn example_gate() {
        assert_eq!(
            part1(EXAMPLE),
            (10_185, 13_797),
            "the puzzle's published example answer"
        );
    }

    // Generator 1, MISSING question ("the thing sought isn't there"):
    // an unknown name comes back as None. First green of the day.
    #[test]
    fn files_and_finds_a_rule() {
        let mut rules = Rules::default();
        rules.insert("A", Rule::At { x: 10606, y: 13707 });
        assert_eq!(rules.rule_for("A"), Some(&Rule::At { x: 10606, y: 13707 }));
        assert_eq!(rules.rule_for("ZZZ"), None);
    }

    // The map generates the tests: every arrow in
    // "text ──▶ Rules" is an assert. One per shape:
    #[test]
    fn parse_files_the_three_shapes() {
        let rules = parse_rules(EXAMPLE);
        assert_eq!(rules.rule_for("A"), Some(&Rule::At { x: 10606, y: 13707 }));
        assert_eq!(
            rules.rule_for("B"),
            Some(&Rule::From {
                dx: 17,
                dy: -161,
                base: "A".to_string()
            })
        );
        assert_eq!(
            rules.rule_for("SHOVEL"),
            Some(&Rule::Between {
                a: "F".to_string(),
                b: "C".to_string()
            })
        );
    }

    // ── PART 2 tests ────────────────────────────────────────────────

    /// Part 2's Generator 0: on the published EXAMPLE, the simultaneous
    /// solve must reproduce SHOVEL = (10185, 13797) via a CLEAN pivot
    /// row — and X must come back FREE (the example never pins it,
    /// exactly as the hand analysis found). This is the semantics gate
    /// the reference solution's own solver FAILED (its forward-only
    /// elimination gives (-45.5, 30) on this input).
    #[test]
    fn system_semantics_on_example() {
        let all = parse_all_rules(EXAMPLE);
        let (names, eqs) = build_equations(&all);
        let n = names.len();
        let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &s)| (s, i)).collect();

        let xs = rref_axis(n, &eqs, true);
        let ys = rref_axis(n, &eqs, false);

        assert_eq!(xs[idx["SHOVEL"]], Some(Frac::new(10_185, 1)));
        assert_eq!(ys[idx["SHOVEL"]], Some(Frac::new(13_797, 1)));
        assert!(!names.contains(&"X"), "the example never references X");
        assert_eq!(ys[idx["H"]], None, "H floats in the example");
    }

    /// Part 2's gate: on the real input the system uniquely determines
    /// X — and, as a built-in sanity check, the same solve reproduces
    /// SHOVEL = (11830, 11144), the VERIFIED part-1 star. Cross-checked
    /// two ways: exact RREF here, and RHD = QS = X confirming the
    /// island identity proved symbolically during the hunt.
    #[test]
    fn part2_real_gate() {
        let raw = common::read_input("inputs/day_7.txt").unwrap();
        let all = parse_all_rules(&raw);
        let (names, eqs) = build_equations(&all);
        let n = names.len();
        let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &s)| (s, i)).collect();

        let xs = rref_axis(n, &eqs, true);
        let ys = rref_axis(n, &eqs, false);

        assert_eq!(
            (xs[idx["SHOVEL"]], ys[idx["SHOVEL"]]),
            (Some(Frac::new(11_830, 1)), Some(Frac::new(11_144, 1))),
            "the system must agree with the verified part-1 star"
        );
        let xcol = idx
            .get("X")
            .copied()
            .expect("the real input references X in WGD's rule");
        assert_eq!(
            (xs[xcol], ys[xcol]),
            (Some(Frac::new(12_567, 1)), Some(Frac::new(15_474, 1))),
            "the system determines X"
        );
        assert_eq!(part2(&raw), (12_567, 15_474));
    }
}
