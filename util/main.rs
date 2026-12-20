//! Talks to adventofcode.com, so the days don't have to.
//!
//! `cargo aoc update 2`     downloads calendar/02/challenge.md, and input.txt if it's missing
//! `cargo aoc submit 2 1`   runs day 2 part 1 and sends its answer
//! `cargo aoc submit 2`     same, for the first part you haven't solved yet
//!
//! Your session cookie goes in `.aoc-session` (see README).

mod markdown;

use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{self, Command, Stdio},
};

const YEAR: u16 = 2026;
const DAYS: u8 = 12;
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
// Advent of Code asks automated tools to identify themselves.
const USER_AGENT: &str = "aoc-2026 rust template (curl)";
const USAGE: &str = "Usage: cargo aoc update 2\n       cargo aoc submit 2 [1|2]";

fn main() {
    let args: Vec<String> = env::args().skip(1).filter(|arg| arg != "day").collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["update", day] => update(parse_day(day)),
        ["submit", day] => submit(parse_day(day), None),
        ["submit", day, "1"] => submit(parse_day(day), Some(1)),
        ["submit", day, "2"] => submit(parse_day(day), Some(2)),
        _ => fail(USAGE),
    }
}

fn update(day: u8) {
    let session = session();
    let page = download(&day_url(day), session.as_deref());
    let logged_in = is_logged_in(&page);

    let challenge = format!("calendar/{day:02}/challenge.md");
    let parts = between_all(&page, "<article class=\"day-desc\">", "</article>");
    if parts.is_empty() {
        fail("There's no puzzle on that page. Is it out yet?");
    }
    let text: String = parts.iter().map(|part| markdown::from_html(part)).collect();
    save(&challenge, &format!("{}\n\n{text}", day_url(day)));
    println!("Saved {challenge} ({} of 2 parts)", parts.len());

    let input = format!("calendar/{day:02}/input.txt");
    if Path::new(ROOT).join(&input).exists() {
        println!("Kept your {input}");
    } else if logged_in {
        let text = download(&format!("{}/input", day_url(day)), session.as_deref());
        save(&input, text.trim_end_matches('\n'));
        println!("Saved {input}");
    }
    if !logged_in {
        println!("Not logged in, so no input or part 2. {}", cookie_help());
    }
}

fn submit(day: u8, part: Option<usize>) {
    let session = session();
    let page = download(&day_url(day), session.as_deref());
    if !is_logged_in(&page) {
        fail(&format!("Not logged in. {}", cookie_help()));
    }

    // The page shows the answers you already got right
    let solved = between_all(&page, "Your puzzle answer was <code>", "</code>");
    let part = part.unwrap_or(solved.len() + 1);
    if part > 2 {
        fail("Both parts are solved. Add 1 or 2 to check your code against the right answer.");
    }
    if part > solved.len() + 1 {
        fail("Part 2 opens once part 1 is solved.");
    }

    let answer = run_day(day, part);
    if let Some(right) = solved.get(part - 1) {
        let right = markdown::unescape(right);
        if answer == right {
            println!("CORRECT, and already solved. Nothing sent.");
        } else {
            println!("WRONG: you already solved this part, and the answer was {right}");
        }
        return;
    }

    let form = [format!("level={part}"), format!("answer={answer}")];
    let (status, page) = curl(
        &format!("{}/answer", day_url(day)),
        session.as_deref(),
        &form,
    );
    if status != 200 {
        fail(&format!("Sending it failed (HTTP {status})"));
    }
    let message = between_all(&page, "<article>", "</article>")
        .first()
        .map_or(page.clone(), |text| markdown::from_html(text));
    println!("{}\n\n{}", verdict(&message), message.trim());
}

fn verdict(message: &str) -> &'static str {
    if message.contains("That's the right answer") {
        "CORRECT!"
    } else if message.contains("too high") {
        "WRONG: too high"
    } else if message.contains("too low") {
        "WRONG: too low"
    } else if message.contains("not the right answer") {
        "WRONG"
    } else if message.contains("too recently") {
        "NOT CHECKED: wait a bit before trying again"
    } else {
        "The site said:"
    }
}

/// Runs one part of a day and returns the answer it gave.
fn run_day(day: u8, part: usize) -> String {
    let saved = format!("{ROOT}/target/answers/{day:02}-{part}.txt");
    let _ = fs::remove_file(&saved); // so an old answer is never sent by mistake
    let status = Command::new("cargo")
        .args(["run", "--quiet", "--release", "--bin"])
        .args([format!("{day:02}"), "--".into(), part.to_string()])
        .current_dir(ROOT)
        .status()
        .unwrap_or_else(|err| fail(&format!("Can't run cargo: {err}")));
    if !status.success() {
        fail("Your code didn't finish, so nothing was sent.");
    }
    fs::read_to_string(&saved)
        .unwrap_or_else(|_| fail(&format!("Day {day:02} gave no answer for part {part}.")))
}

fn day_url(day: u8) -> String {
    format!("https://adventofcode.com/{YEAR}/day/{day}")
}

fn parse_day(text: &str) -> u8 {
    match text.parse() {
        Ok(day) if (1..=DAYS).contains(&day) => day,
        _ => fail(&format!("The day must be 1 to {DAYS}, not {text}\n{USAGE}")),
    }
}

fn session() -> Option<String> {
    let text = fs::read_to_string(format!("{ROOT}/.aoc-session")).ok()?;
    let text = text.trim().trim_start_matches("session=").to_string();
    (!text.is_empty()).then_some(text)
}

fn is_logged_in(page: &str) -> bool {
    page.contains("/auth/logout")
}

fn cookie_help() -> &'static str {
    "Put a fresh session cookie in .aoc-session (see README)."
}

fn save(path: &str, text: &str) {
    fs::write(Path::new(ROOT).join(path), text)
        .unwrap_or_else(|err| fail(&format!("Can't write {path}: {err}")));
}

fn download(url: &str, session: Option<&str>) -> String {
    match curl(url, session, &[]) {
        (200, body) => body,
        (status, _) => fail(&format!("Downloading {url} failed (HTTP {status})")),
    }
}

/// Returns (HTTP status, body). Sends a form if there are fields.
/// Uses the system's curl, so the project needs no extra crates.
fn curl(url: &str, session: Option<&str>, form: &[String]) -> (u16, String) {
    let mut command = Command::new("curl");
    command.args(["-sS", "-m", "30", "-A", USER_AGENT, "-w", "\n%{http_code}"]);
    for field in form {
        command.args(["--data-urlencode", field]);
    }
    // The cookie goes through stdin, so it never shows up in the process list
    let mut child = command
        .args(["-K", "-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|err| fail(&format!("Can't run curl: {err}")));
    let config = session.map_or(String::new(), |s| format!("cookie = \"session={s}\"\n"));
    let _ = child.stdin.take().unwrap().write_all(config.as_bytes());
    let output = child.wait_with_output().unwrap();

    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", &text));
    (status.trim().parse().unwrap_or(0), body.to_string())
}

/// Every piece of `text` that sits between `start` and `end`.
fn between_all<'a>(text: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    text.split(start)
        .skip(1)
        .filter_map(|rest| rest.split_once(end).map(|(inside, _)| inside))
        .collect()
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}
