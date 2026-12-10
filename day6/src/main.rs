//! Day 6 — Obscured Airfield.
//!
//!   text ──parse_wires──▶ Wires ──farthest_ring──▶ a score per light
//!        ──smallest score──▶ the light in the middle
//!
//!   Wires            [Jeff] a lookup table: light → the lights wired to it.
//!                            connect() is UNDIRECTED by design — one wire,
//!                            two arrows, so the caller never thinks about it.
//!   parse_wires      [Jeff, solo] two cuts: split_once('-'), then split(',')
//!   farthest_ring    [Jeff] frontier BFS: rings from a start light until
//!                            they run out; the ring count IS the distance
//!                            to the farthest light.
//!   part1            [Jeff] score every light, keep the smallest.
//!             ──▶ ★ 1500, accepted Dec 9.
//!
//! PART 2 — Tetris: the grid has a shape but no position. Three pins
//! ("light 1 goes at 47,30 …") decide which way the shape gets turned.
//! Once it fits, every light is sitting on a coordinate — read 2026's.
//!
//!   Coord / Step / Orientation   [Jeff's types; transforms shown on request]
//!                        Coord = a position. Step = a one-wire jump.
//!                        Orientation = one way to turn the piece (8 total).
//!                        Under an orientation, the grid's two axes become
//!                        two unit steps, `a` and `b`, at right angles.
//!                        The piece is rigid: every wire turns together.

use common::read_input;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coord {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Step {
    dx: i64,
    dy: i64,
}

/// A way the shape can be turned: `flip` (mirror) and `turns` (quarter-
/// turns clockwise). 8 total — the Tetris orientations.
///
/// The grid has two axes (rows and columns). Under an orientation, each
/// axis becomes one unit step in coordinates — `a` for rows, `b` for
/// columns — and the two are always at right angles. Every wire in the
/// grid runs along one axis, so every wire becomes `a`, `-a`, `b` or `-b`.
/// That's what "the piece is rigid" means as a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Orientation {
    flip: bool,
    turns: u8, // 0..=3
}

impl Orientation {
    /// Every way to turn the piece, in a fixed order.
    fn all() -> [Orientation; 8] {
        let mut all = [Orientation {
            flip: false,
            turns: 0,
        }; 8];
        let mut i = 0;
        for flip in [false, true] {
            for turns in 0..4 {
                all[i] = Orientation { flip, turns };
                i += 1;
            }
        }
        all
    }

    /// The unit step along the grid's first axis (rows), as a jump in
    /// coordinates under this orientation.
    fn a(self) -> Step {
        // base: rows run "down" the page (y grows), columns run right.
        let mut s = Step { dx: 0, dy: 1 };
        if self.flip {
            s.dx = -s.dx;
        }
        for _ in 0..self.turns {
            s = Step {
                dx: -s.dy,
                dy: s.dx,
            };
        }
        s
    }

    /// The unit step along the grid's second axis (columns). Always at
    /// right angles to `a`.
    fn b(self) -> Step {
        let mut s = Step { dx: 1, dy: 0 };
        if self.flip {
            s.dx = -s.dx;
        }
        for _ in 0..self.turns {
            s = Step {
                dx: -s.dy,
                dy: s.dx,
            };
        }
        s
    }
}

impl Coord {
    /// Take one wire from this coordinate.
    fn plus(self, s: Step) -> Coord {
        Coord {
            x: self.x + s.dx,
            y: self.y + s.dy,
        }
    }
}

impl Step {
    fn negated(self) -> Step {
        Step {
            dx: -self.dx,
            dy: -self.dy,
        }
    }
}

#[derive(Debug, Default)]
struct Wires {
    connections: HashMap<u64, Vec<u64>>,
}

impl Wires {
    /// Record that 'a' and 'b' are wired together.
    /// Must be askable in either order afterwards.
    fn connect(&mut self, a: u64, b: u64) {
        self.connections.entry(a).or_default().push(b);
        self.connections.entry(b).or_default().push(a);
    }

    /// The lights one wire away from 'light'.
    fn neighbors(&self, light: u64) -> &[u64] {
        self.connections.get(&light).map_or(&[], |v| v)
    }
}

fn parse_wires(input: &str) -> Wires {
    let mut wires = Wires::default();
    for raw_wire in input.lines() {
        let Some((light, list)) = raw_wire.split_once('-') else {
            continue;
        };

        for id in list.split(',') {
            wires.connect(light.parse::<u64>().unwrap(), id.parse::<u64>().unwrap());
        }
    }

    wires
}

fn farthest_ring(wires: &Wires, start: u64) -> u64 {
    let mut pile = HashSet::from([start]);
    let mut frontier = HashSet::from([start]);
    let mut ring = 0;

    loop {
        let mut next: HashSet<u64> = HashSet::new();
        for light in &frontier {
            for n in wires.neighbors(*light) {
                if !pile.contains(n) {
                    next.insert(*n);
                }
            }
        }

        if next.is_empty() {
            return ring;
        }

        pile.extend(next.iter());
        frontier = next;
        ring += 1;
    }
}

fn part1(input: &str) -> u64 {
    let wires = parse_wires(input);
    let mut best_light = 0;
    let mut best_ring = u64::MAX;
    for light in wires.connections.keys() {
        let score = farthest_ring(&wires, *light);
        if score < best_ring {
            best_ring = score;
            best_light = *light;
        }
    }

    best_light
}

// ============================================================================
// PART 2 — TETRIS.  Written by coach at Jeff's request (Dec 10), documented
// to be READ. Jeff's frame: the grid is a shape with no position; three
// pins decide which way it's turned; once it fits, every light has a spot.
//
// THE PICTURE:
//   1. The grid is a SHAPE: wires, no position. (Wires, from part 1.)
//   2. Three PINS from the puzzle say where lights 1, 2, 3 must land.
//   3. An ORIENTATION is one way to turn the shape. 8 of them: flip or
//      not, × 0–3 quarter-turns. Under an orientation, the grid's two
//      axes become two unit STEPS, `a` and `b`, at right angles. Every
//      wire is one of a, -a, b, -b. (Rigid piece: all wires turn together.)
//   4. Try each orientation. Under it, SEED all three pins, then place
//      every other light at a spot one step from its placed neighbors.
//      The first orientation where every light has a consistent spot wins.
//
// TWO THINGS THIS IS NOT (both tried, both wrong):
//   ✗ A WALK (BFS from light 1, write down positions). Light 1 touches
//     4, 6, 3. 3 is pinned to its right, so 4 and 6 are left/below — but
//     WHICH is which can't be told until 6's other neighbors show up.
//     A greedy walk guesses and can't undo.        → backtracking, below.
//   ✗ PURE BACKTRACKING with light 1 as the only anchor. On 1,576 lights
//     it reaches ~305 lights, then thrashes: retries double at every
//     level (255k tries at light 305). Holes in the grid leave many
//     lights with several plausible spots; contradictions surface far
//     from the guess.                          → seed ALL pins first.
//   ✓ With all three pins down, nearly every light is forced by neighbors
//     from two directions. 5 min → 0.7 s.
//
// THE MAP, in one line: `pos` is a lookup table — light ID → coordinate.
//   pos.insert(light, coord)      put
//   pos.get(&light)               look up  (→ Some(&coord) or None)
//   pos.contains_key(&light)      is it in there?
//   pos.values()                  every coordinate, for the collision check
//
// The real grid has HOLES: 1,576 lights, not 40×40=1,600. So a light may
// sit beside an empty spot. `spot_works` therefore checks one direction
// only — every wire must be one step — never "every step must be a wire."
//
//             ──▶ ★ 27,44, accepted Dec 10.
// ============================================================================

/// A pin from the puzzle text: "light `light` goes at `at`."
#[derive(Debug, Clone, Copy)]
struct Pin {
    light: u64,
    at: Coord,
}

/// Lay the shape down under orientation `o`, with light `pins[0].light`
/// sitting on `pins[0].at`. Returns where every light landed — or `None`
/// if nothing works, meaning this orientation is wrong.
///
/// This is a BACKTRACKING SEARCH, not a walk. Here's why: light 1 touches
/// 4, 6 and 3. 3 is pinned to the right of 1, so 4 and 6 must be left and
/// below — but WHICH is which can't be told yet. Only later, when 6's
/// other neighbors (9, 8, 5) get placed, does it become clear. So: place
/// a light with a guess, keep going, and if a later light can't fit, UNDO
/// the guess and try the other one. "Try, undo, retry."
///
/// `pos` is the lookup table being built: light → where it landed.
fn place(wires: &Wires, pins: &[Pin], o: Orientation) -> Option<HashMap<u64, Coord>> {
    let (a, b) = (o.a(), o.b());
    // The four steps a wire can be, under this orientation.
    let steps = [a, a.negated(), b, b.negated()];

    // Seed every pin first. With all three anchors down, most lights can
    // be reached from two different directions — and a light whose two
    // paths disagree kills this orientation immediately, not 300 lights
    // later. That's what keeps the search from thrashing.
    let mut pos: HashMap<u64, Coord> = HashMap::new();
    for pin in pins {
        pos.insert(pin.light, pin.at);
    }

    // Order: BFS outward from all pins at once, so every light has at
    // least one placed neighbor by the time its turn comes.
    let mut lights: Vec<u64> = Vec::new();
    let mut seen: HashSet<u64> = pins.iter().map(|p| p.light).collect();
    let mut frontier: Vec<u64> = seen.iter().copied().collect();
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &from in &frontier {
            lights.push(from);
            for &to in wires.neighbors(from) {
                if seen.insert(to) {
                    next.push(to);
                }
            }
        }
        frontier = next;
    }

    search(wires, &steps, &lights, 0, &mut pos)
}

/// Does `spot` work for light `l`, given everything placed so far?
///
/// Only ONE direction is checked: every wire must be one step. The
/// reverse (every step must be a wire) is NOT required — the real grid
/// has holes (lights that were never installed), so a light can sit next
/// to an empty spot with no wire there.
fn spot_works(
    wires: &Wires,
    steps: &[Step; 4],
    pos: &HashMap<u64, Coord>,
    l: u64,
    spot: Coord,
) -> bool {
    if pos.values().any(|p| *p == spot) {
        return false; // occupied
    }
    wires
        .neighbors(l)
        .iter()
        .filter_map(|n| pos.get(n))
        .all(|np| steps.iter().any(|s| np.plus(*s) == spot))
}

/// The recursive heart. Try to place `lights[i]`; on success, recurse to
/// `i + 1`. If nothing downstream works, return false so the caller can
/// undo its guess and try another spot.
fn search(
    wires: &Wires,
    steps: &[Step; 4],
    lights: &[u64],
    i: usize,
    pos: &mut HashMap<u64, Coord>,
) -> Option<HashMap<u64, Coord>> {
    if i == lights.len() {
        return Some(pos.clone());
    }
    let l = lights[i];
    if pos.contains_key(&l) {
        return search(wires, steps, lights, i + 1, pos); // a pin — already down
    }

    // Candidate spots for `l`: every free spot adjacent to an
    // already-placed neighbor. The pins constrain the choice from afar.
    let candidates: Vec<Coord> = wires
        .neighbors(l)
        .iter()
        .filter_map(|n| pos.get(n).copied())
        .flat_map(|np| steps.iter().map(move |s| np.plus(*s)))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    for spot in candidates {
        if !spot_works(wires, steps, pos, l, spot) {
            continue;
        }
        pos.insert(l, spot);
        if let Some(done) = search(wires, steps, lights, i + 1, pos) {
            return Some(done);
        }
        pos.remove(&l); // undo the guess
    }
    None
}

/// Try all 8 orientations. Keep the one where every pin's light lands
/// exactly on its pin. Return where `want` landed.
fn oriented_position(input: &str, pins: &[Pin], want: u64) -> Coord {
    let wires = parse_wires(input);
    for o in Orientation::all() {
        let Some(pos) = place(&wires, pins, o) else {
            continue; // the shape can't lie this way — try the next turn
        };
        if pins.iter().all(|pin| pos[&pin.light] == pin.at) {
            return pos[&want];
        }
    }
    panic!("no orientation fits the pins");
}

/// The puzzle's three pins, verbatim from the part 2 text.
fn real_pins() -> Vec<Pin> {
    vec![
        Pin {
            light: 1,
            at: Coord { x: 47, y: 30 },
        },
        Pin {
            light: 2,
            at: Coord { x: 29, y: 59 },
        },
        Pin {
            light: 3,
            at: Coord { x: 56, y: 35 },
        },
    ]
}

/// Part 2: where does light 2026 land, on the real pins?
fn part2(input: &str) -> Coord {
    oriented_position(input, &real_pins(), 2026)
}

fn main() -> std::io::Result<()> {
    let raw_input = read_input("inputs/day_6.txt")?;
    println!("{}", part1(&raw_input));
    let where_2026 = part2(&raw_input);
    println!("{},{}", where_2026.x, where_2026.y);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's own example. The published answer is 6.
    const EXAMPLE: &str = "7-8\n\
                           6-9,8\n\
                           1-4,6\n\
                           5-7,6,2\n\
                           9-2,4\n\
                           3-1\n\
                           8-3";

    #[test]
    fn example_middle_light_is_6() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn parse_wires_records_each_line() {
        let wires = parse_wires(EXAMPLE);
        assert!(wires.neighbors(5).contains(&7));
    }

    #[test]
    fn connect_is_askable_in_either_direction() {
        let mut wires = Wires::default();
        wires.connect(8, 3);
        assert!(wires.neighbors(8).contains(&3));
        assert!(wires.neighbors(3).contains(&8));
    }

    #[test]
    fn farthest_ring_from_6_is_2() {
        let wires = parse_wires(EXAMPLE);
        assert_eq!(farthest_ring(&wires, 6), 2);
    }

    // -- part 2: the Tetris transform ---------------------------------------
    // The sample's pins (puzzle text). One orientation fits all three.

    fn c(x: i64, y: i64) -> Coord {
        Coord { x, y }
    }

    #[test]
    fn there_are_eight_distinct_orientations() {
        let all = Orientation::all();
        let steps: HashSet<(Step, Step)> = all.iter().map(|o| (o.a(), o.b())).collect();
        assert_eq!(all.len(), 8);
        assert_eq!(
            steps.len(),
            8,
            "each orientation must give a distinct (a, b) pair"
        );
    }

    #[test]
    fn axes_are_unit_steps_at_right_angles() {
        for o in Orientation::all() {
            let (a, b) = (o.a(), o.b());
            assert_eq!(a.dx.abs() + a.dy.abs(), 1, "a is a unit step: {:?}", a);
            assert_eq!(b.dx.abs() + b.dy.abs(), 1, "b is a unit step: {:?}", b);
            assert_eq!(a.dx * b.dx + a.dy * b.dy, 0, "a ⊥ b under {:?}", o);
        }
    }

    #[test]
    fn quarter_turns_rotate_both_axes_together() {
        let o0 = Orientation {
            flip: false,
            turns: 0,
        };
        let o1 = Orientation {
            flip: false,
            turns: 1,
        };
        // a quarter-turn clockwise sends (0,1) -> (-1,0) and (1,0) -> (0,1)
        assert_eq!(o0.a(), Step { dx: 0, dy: 1 });
        assert_eq!(o0.b(), Step { dx: 1, dy: 0 });
        assert_eq!(o1.a(), Step { dx: -1, dy: 0 });
        assert_eq!(o1.b(), Step { dx: 0, dy: 1 });
    }

    #[test]
    fn plus_and_negated_are_inverses() {
        let p = c(11, 20);
        for o in Orientation::all() {
            for s in [o.a(), o.b()] {
                assert_eq!(p.plus(s).plus(s.negated()), p);
            }
        }
    }

    // -- part 2 gate ---------------------------------------------------------
    // The sample's pins, verbatim from the part 2 text. Published answer:
    // light 7 ends up at 12,22.

    fn sample_pins() -> Vec<Pin> {
        vec![
            Pin {
                light: 1,
                at: Coord { x: 11, y: 20 },
            },
            Pin {
                light: 2,
                at: Coord { x: 10, y: 22 },
            },
            Pin {
                light: 3,
                at: Coord { x: 12, y: 20 },
            },
        ]
    }

    #[test]
    fn part2_sample_light_7_is_at_12_22() {
        let at = oriented_position(EXAMPLE, &sample_pins(), 7);
        assert_eq!((at.x, at.y), (12, 22));
    }
}
