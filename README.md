# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026) written in Rust.

## Structure

This repository is organized as a Cargo workspace, with each day's solution in its own crate:

- `day1/` - Day 1 solution
- `common/` - shared input helpers

## Running

To run a specific day's solution:

```bash
cargo run -p day1
```

To build all solutions:

```bash
cargo build
```

To run tests for all solutions:

```bash
cargo test
```

To lint all solutions:

```bash
cargo lint
```

## License

MIT License - see [LICENSE](LICENSE)