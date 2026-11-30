# Advent of Code 2026 (Rust)

```
src/days/dayNN.rs     # part1/part2 + example tests, one file per day
inputs/dayNN.txt      # your puzzle input (gitignored)
inputs/dayNN-demo.txt # optional example input (gitignored)
```

## Usage

```sh
scripts/fetch.sh 3             # download day 3 input (needs AOC_SESSION in env or .env)
cargo run -- 3                 # run day 3 (also: --day 3)
cargo run -- 3 --demo          # run against inputs/day03-demo.txt
cargo run                      # run the latest day with an input file
cargo run --release -- 3       # optimized build for slow days
cargo test day03               # run that day's example tests
```

Days 1–12 are stubbed. To add day 13+, copy a day file and add it to `src/days/mod.rs`.
