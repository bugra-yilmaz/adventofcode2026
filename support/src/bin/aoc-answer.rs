//! Submits an answer read from standard input.

use std::io;
use std::process::ExitCode;
use std::time::SystemTime;

use anyhow::{Context, Result, bail};
use clap::Parser;
use support::{Client, Verdict, day_at};

/// Submit the answer piped into this command.
#[derive(Parser)]
struct Args {
    /// Puzzle day, today's by default
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=25))]
    day: Option<u32>,

    /// Puzzle part
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=2))]
    part: u8,
}

fn main() -> Result<ExitCode> {
    let args = Args::parse();
    let day = args
        .day
        .or_else(|| day_at(SystemTime::now()))
        .context("no puzzle is open today, pass --day")?;

    let input = io::read_to_string(io::stdin())?;
    let answer = input.trim();
    if answer.is_empty() || answer.lines().count() > 1 {
        bail!("expected the answer as one line, nothing was submitted");
    }
    println!("Answer: {answer}");

    let code = match Client::from_token_file()?.submit(day, args.part, answer)? {
        Verdict::Right => {
            println!("\x1b[42mThat's the right answer!\x1b[m");
            ExitCode::SUCCESS
        }
        Verdict::Rejected(message) => {
            println!("\x1b[41m{message}\x1b[m");
            ExitCode::FAILURE
        }
        Verdict::Unknown(page) => {
            println!("{page}");
            ExitCode::FAILURE
        }
    };
    Ok(code)
}
