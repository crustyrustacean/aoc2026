//! Day 7 — Lava Flows.
//!
//!   text ──parse_rules──▶ Rules ──resolve──▶ SHOVEL's coordinates
//!        ──▶ the pair, printed            ★ (11830, 11144), Dec 12.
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
//! The trick the input hides: 182 names are defined CONTRADICTORILY,
//! but every contradiction lives OFF the SHOVEL demand chain (checked:
//! 150 names needed, zero ambiguous). Relevance is decided by name-
//! containment alone — the parser never needed the coordinates.

use common::read_input;
use std::collections::HashMap;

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

/// text ──▶ Rules. Cut every line on " is ", read the remainder's
/// shape (at / from / between), file it. ONE GAP: the body.
fn parse_rules(input: &str) -> Rules {
    let mut rules = Rules::default();
    let lines = input.lines().collect::<Vec<&str>>();
    for line in lines {
        let Some((name, rest)) = line.split_once(" is ") else {
            continue;
        };

        let Some((word, tail)) = rest.split_once(' ') else {
            continue;
        };

        match word {
            "at" => {
                let Some((a, b)) = tail.split_once(',') else {
                    continue;
                };
                rules.insert(
                    name,
                    Rule::At {
                        x: a.parse::<i64>().unwrap(),
                        y: b.parse::<i64>().unwrap(),
                    },
                );
            }
            "between" => {
                let Some((a, b)) = tail.split_once(" and ") else {
                    continue;
                };
                rules.insert(
                    name,
                    Rule::Between {
                        a: a.to_string(),
                        b: b.to_string(),
                    },
                );
            }
            _ => {
                let Some((_kw, base)) = tail.split_once(' ') else {
                    continue;
                };
                let Some((x, y)) = word.split_once(',') else {
                    continue;
                };
                rules.insert(
                    name,
                    Rule::From {
                        dx: x.parse::<i64>().unwrap(),
                        dy: y.parse::<i64>().unwrap(),
                        base: base.to_string(),
                    },
                );
            }
        }
    }
    rules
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

        let Some(rule) = rules.rule_for(name) else { continue; };

        match rule {
            Rule::At { x, y } => {
                known.insert(name.to_string(), (*x, *y));
            }
            // FIRE-OR-DEMAND (fire half completed by coach at Jeff's
            // valve order — the demand half is Jeff's, kept verbatim):
            // a card either fires NOW (suppliers known) or demands
            // them + re-queues itself for another look.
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

    known.get(target).copied().expect("target was never resolved")
}

/// The published answer is a coordinate pair ("10185,13797"), so part1
/// returns the pair, not one number.
fn part1(input: &str) -> (i64, i64) {
    let rules = parse_rules(input);
    let target = "SHOVEL";
    
    resolve(&rules, target)
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_7.txt")?;
    // {:?}: a tuple has Debug, not Display (same wall Day 6 hit).
    println!("{:?}", part1(&raw_input));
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
}

