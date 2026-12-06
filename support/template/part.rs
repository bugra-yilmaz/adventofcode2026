use std::{env, fs, io};

const INPUT_TXT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn compute(_input: &str) -> i64 {
    todo!()
}

fn main() -> io::Result<()> {
    let path = env::args().nth(1).unwrap_or(INPUT_TXT.to_string());
    let input = fs::read_to_string(path)?;
    println!("{}", compute(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::compute;

    // The \ skips the line break and any spaces that start the next line.
    const INPUT: &str = "\
";
    const EXPECTED: i64 = 1;

    #[test]
    fn example() {
        assert_eq!(compute(INPUT), EXPECTED);
    }
}
