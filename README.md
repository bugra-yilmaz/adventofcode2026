# adventofcode2026

https://adventofcode.com/2026


## Setup
Install Rust from https://rustup.rs, then:

```bash
pre-commit install
```

Log in to https://adventofcode.com, copy the value of the `session` cookie and save it in `support/.token`.


## Start solving puzzles

Run the following to programmatically get today's puzzle:

```bash
cargo aoc-puzzle
```

Then you can already start working on the template Rust files in the new day folder to solve first and second part of the puzzle!

Test a part against its example, run it on your input and submit the answer

```bash
cargo test --bin day01-part1
cargo run --release --bin day01-part1
cargo run --release --bin day01-part1 | cargo aoc-answer --part 1
```

Special thanks to [Eric Wastl](https://was.tl/) for spending his valuable time every year to provide us this much fun!
