//! Downloads a day's input and creates its solution files.

use std::time::{Duration, SystemTime};
use std::{fs, thread};

use anyhow::{Context, Result, bail};
use clap::Parser;
use support::{Client, add_to_workspace, create_package, day_at, input_path, save_input};

const ATTEMPTS: u32 = 5;
/// Started this close to the next unlock, the command goes for that day.
const HEAD_START: Duration = Duration::from_secs(10 * 60);

/// Download a day's input and create its solution files.
#[derive(Parser)]
struct Args {
    /// Puzzle day, today's by default
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=25))]
    day: Option<u32>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let day = args
        .day
        .or_else(|| day_at(SystemTime::now() + HEAD_START))
        .context("no puzzle is open today, pass --day")?;

    let path = input_path(day);
    let saved = path.exists();
    let input = if saved {
        println!("Day {day}: input already downloaded");
        fs::read_to_string(&path)?
    } else {
        download(day)?
    };

    for file in create_package(day)? {
        println!("Created {}", file.display());
    }
    if !saved {
        save_input(day, &input)?;
    }
    // Last, because Cargo refuses the whole workspace if a listed package is incomplete.
    add_to_workspace(day)?;
    print_preview(&input);
    Ok(())
}

fn download(day: u32) -> Result<String> {
    let client = Client::from_token_file()?;
    for _ in 0..ATTEMPTS {
        if let Some(input) = client.input(day)? {
            return Ok(input);
        }
        println!("zzz: day {day} is not ready yet");
        thread::sleep(Duration::from_secs(1));
    }
    bail!("timed out after {ATTEMPTS} attempts");
}

fn print_preview(input: &str) {
    println!();
    for line in input.lines().take(10) {
        println!("{}", line.chars().take(80).collect::<String>());
    }
    println!("...");
}
