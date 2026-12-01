# Advent of Code

This code repo is my solution to the Advent of Code challenges.

## Pre-requisite

The solution is done in [rust](https://rust-lang.org/).
You can install rust from [rustup](https://rustup.rs/)

## Usage

Run from inside the year's directory, so the relative `data` path resolves to
that year's input:

```bash
$ cd y2026
$ cargo run -- --help
Usage: y2026 [OPTIONS]

Options:
  -d, --day <DAY>        [default: 1]
  -p, --part <PART>      [default: 1]
  -s, --sample <SAMPLE>  [default: 0]
  -h, --help             Print help
  -V, --version          Print version

$ cargo run -- --day=1 --part=2 --sample=0
```

From the workspace root you can build or test everything at once with
`cargo build --workspace`, or a single year with `cargo build -p y2026`.

## Known Issues

- `data` folder is missing. This is to comply with the official Advent of Code
policy. Copying the input is not allowed. The program expects the input
in the form `y<year>/data/day{1-12}/sample{X}.txt`. `X` maps to the value
provided in `--sample` option while running the program.
