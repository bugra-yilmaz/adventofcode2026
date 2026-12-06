//! Shared code behind the `aoc-puzzle` and `aoc-answer` commands.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use ureq::Agent;

const BASE_URL: &str = "https://adventofcode.com/2026";
const USER_AGENT: &str = "bugra-yilmaz, hi Eric!";

/// When day 1 unlocks: 1 December 2026, 05:00 UTC, in Unix seconds.
const FIRST_UNLOCK: u64 = 1_796_101_200;
const SECONDS_PER_DAY: u64 = 24 * 60 * 60;
const LAST_DAY: u32 = 25;

/// Copied into the compiled program, so there are no files to find at run time.
const DAY_TEMPLATE: &str = include_str!("../template/day.toml");
const PART_TEMPLATE: &str = include_str!("../template/part.rs");

const RIGHT: &str = "That's the right answer!";
/// Where each kind of rejection starts and ends on the result page.
const REJECTIONS: [(&str, &str); 3] = [
    ("That's not the right answer", "."),
    ("You gave an answer too recently", "to wait."),
    ("You don't seem to be solving", "?"),
];

/// What the site said about a submitted answer.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Right,
    Rejected(String),
    Unknown(String),
}

impl Verdict {
    fn from_page(page: &str) -> Self {
        if page.contains(RIGHT) {
            return Self::Right;
        }
        for (start, end) in REJECTIONS {
            if let Some(message) = excerpt(page, start, end) {
                return Self::Rejected(message.to_string());
            }
        }
        Self::Unknown(page.to_string())
    }
}

/// A logged-in connection to the site.
pub struct Client {
    agent: Agent,
    cookie: String,
}

impl Client {
    /// Reads the session cookie from `support/.token`.
    pub fn from_token_file() -> Result<Self> {
        // Read at run time on purpose: include_str! would bake the secret into the binary.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".token");
        let token = fs::read_to_string(&path)
            .with_context(|| format!("could not read your session from {}", path.display()))?;

        let agent = Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_global(Some(Duration::from_secs(10)))
            .http_status_as_error(false)
            .build()
            .new_agent();
        Ok(Self {
            agent,
            cookie: cookie_from(&token)
                .with_context(|| format!("found no session cookie in {}", path.display()))?,
        })
    }

    /// Downloads a day's input. `None` means the day has not unlocked yet.
    pub fn input(&self, day: u32) -> Result<Option<String>> {
        let mut response = self
            .agent
            .get(format!("{BASE_URL}/day/{day}/input"))
            .header("Cookie", &self.cookie)
            .call()?;
        match response.status().as_u16() {
            200 => Ok(Some(response.body_mut().read_to_string()?)),
            404 => Ok(None),
            status => bail!(failure(status)),
        }
    }

    pub fn submit(&self, day: u32, part: u8, answer: &str) -> Result<Verdict> {
        let mut response = self
            .agent
            .post(format!("{BASE_URL}/day/{day}/answer"))
            .header("Cookie", &self.cookie)
            .send_form([("level", part.to_string().as_str()), ("answer", answer)])?;
        match response.status().as_u16() {
            200 => Ok(Verdict::from_page(&response.body_mut().read_to_string()?)),
            status => bail!(failure(status)),
        }
    }
}

/// The puzzle day that is open at `time`, or `None` outside the event.
pub fn day_at(time: SystemTime) -> Option<u32> {
    let now = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let since_first_unlock = now.checked_sub(FIRST_UNLOCK)?;
    let day = u32::try_from(since_first_unlock / SECONDS_PER_DAY).ok()? + 1;
    (day <= LAST_DAY).then_some(day)
}

pub fn input_path(day: u32) -> PathBuf {
    day_folder(day).join("input.txt")
}

/// Saves the input read-only, so it cannot be edited by accident.
pub fn save_input(day: u32, input: &str) -> Result<()> {
    let path = input_path(day);
    fs::write(&path, input).with_context(|| format!("could not write {}", path.display()))?;

    let mut permissions = fs::metadata(&path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions)?;
    Ok(())
}

/// Creates a day's package from the templates and returns the files that are new.
pub fn create_package(day: u32) -> Result<Vec<PathBuf>> {
    let folder = day_folder(day);
    fs::create_dir_all(&folder)?;

    let manifest = DAY_TEMPLATE.replace("__DAY__", &day_name(day));
    let files = [
        ("part1.rs", PART_TEMPLATE),
        ("part2.rs", PART_TEMPLATE),
        ("Cargo.toml", manifest.as_str()),
    ];
    let mut created = Vec::new();
    for (name, contents) in files {
        let path = folder.join(name);
        if write_new(&path, contents)? {
            created.push(path);
        }
    }
    Ok(created)
}

/// Lists a day in the workspace's Cargo.toml, unless it is there already.
pub fn add_to_workspace(day: u32) -> Result<()> {
    let path = root().join("Cargo.toml");
    let manifest = fs::read_to_string(&path)?;
    let entry = format!("\"{}\"", day_name(day));
    if manifest.contains(&entry) {
        return Ok(());
    }
    let updated = manifest.replacen("\n]", &format!("\n    {entry},\n]"), 1);
    if updated == manifest {
        bail!("found no list of members in {}", path.display());
    }
    fs::write(&path, updated).with_context(|| format!("could not write {}", path.display()))
}

fn day_name(day: u32) -> String {
    format!("day{day:02}")
}

fn day_folder(day: u32) -> PathBuf {
    root().join(day_name(day))
}

/// The repository root, which is the parent of this package's folder.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("support is inside the repository")
}

/// Writes a file only if it does not exist yet. Returns whether it was written.
fn write_new(path: &Path, contents: &str) -> Result<bool> {
    match File::create_new(path) {
        Ok(mut file) => {
            file.write_all(contents.as_bytes())?;
            Ok(true)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error).with_context(|| format!("could not create {}", path.display())),
    }
}

/// What to tell the user about a failed request. A bad session gives 400 or 500.
fn failure(status: u16) -> String {
    match status {
        400 | 500 => {
            format!("the site rejected your session (status {status}), check support/.token")
        }
        _ => format!("the site answered with status {status}"),
    }
}

/// Finds the session in a bare value, in `session=value` or in a whole Cookie header.
fn cookie_from(token: &str) -> Option<String> {
    let token = token.trim();
    let value = if token.contains('=') {
        token
            .split(';')
            .find_map(|cookie| cookie.trim().strip_prefix("session="))?
    } else {
        token
    };
    (!value.is_empty()).then(|| format!("session={value}"))
}

/// The part of `text` from `start` up to and including the next `end`.
fn excerpt<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from_start = &text[text.find(start)?..];
    let length = from_start.find(end)? + end.len();
    Some(&from_start[..length])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unix(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn day_changes_at_the_unlock() {
        assert_eq!(day_at(unix(FIRST_UNLOCK - 1)), None);
        assert_eq!(day_at(unix(FIRST_UNLOCK)), Some(1));
        assert_eq!(day_at(unix(FIRST_UNLOCK + SECONDS_PER_DAY - 1)), Some(1));
        assert_eq!(day_at(unix(FIRST_UNLOCK + SECONDS_PER_DAY)), Some(2));
        assert_eq!(day_at(unix(FIRST_UNLOCK + 25 * SECONDS_PER_DAY)), None);
    }

    #[test]
    fn right_answer() {
        let page = "<p>That's the right answer! You are one gold star closer.</p>";
        assert_eq!(Verdict::from_page(page), Verdict::Right);
    }

    #[test]
    fn rejected_answers() {
        for (page, message) in [
            (
                "<p>That's not the right answer; your answer is too low. Please wait.</p>",
                "That's not the right answer; your answer is too low.",
            ),
            (
                "<p>You gave an answer too recently; you have to wait after submitting. You have 36s left to wait. Go</p>",
                "You gave an answer too recently; you have to wait after submitting. You have 36s left to wait.",
            ),
            (
                "<p>You don't seem to be solving the right level. Did you already complete it? Return</p>",
                "You don't seem to be solving the right level. Did you already complete it?",
            ),
        ] {
            let expected = Verdict::Rejected(message.to_string());
            assert_eq!(Verdict::from_page(page), expected);
        }
    }

    #[test]
    fn unexpected_page() {
        let expected = Verdict::Unknown("hello".to_string());
        assert_eq!(Verdict::from_page("hello"), expected);
    }

    #[test]
    fn session_is_found_in_every_token_format() {
        for token in ["abc\n", "session=abc\n", "_ga=GA1.2; session=abc; ru=def\n"] {
            assert_eq!(cookie_from(token), Some("session=abc".to_string()));
        }
    }

    #[test]
    fn token_without_a_session_is_refused() {
        for token in ["", "\n", "session=", "_ga=GA1.2; ru=def"] {
            assert_eq!(cookie_from(token), None);
        }
    }
}
