use std::cmp::Reverse;
use std::collections::HashMap;
use std::{env, fs, io};

const INPUT_TXT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
const N_MOST_COMMON: usize = 3;

fn compute(input: &str) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| Reverse(count));

    let top: Vec<i64> = pairs
        .iter()
        .take(N_MOST_COMMON)
        .map(|&(number, _)| number)
        .collect();

    top.iter().product()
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

    const INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    const EXPECTED: i64 = 186276;

    #[test]
    fn example1() {
        assert_eq!(compute(INPUT), EXPECTED);
    }
}
