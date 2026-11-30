use std::env;
use std::fs;
use std::time::Instant;

mod days;

fn main() {
    let mut args = env::args().skip(1);
    let mut day: Option<u32> = None;
    let mut is_demo = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--day" | "-d" => {
                day = args.next().map(|d| d.parse().expect("day must be a number"));
            }
            "--demo" => is_demo = true,
            other => day = Some(other.parse().expect("usage: [--day] N [--demo]")),
        }
    }

    let day = day.unwrap_or_else(latest_day);
    let input = load_input(day, is_demo);

    println!("=== Day {day}{} ===", if is_demo { " (demo)" } else { "" });
    let Some((part1, part2)) = days::get(day) else {
        eprintln!("Day {day} not implemented yet!");
        std::process::exit(1);
    };

    for (name, part) in [("Part 1", part1), ("Part 2", part2)] {
        let start = Instant::now();
        let answer = part(&input);
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

/// Highest day that has an input file, so `cargo run` alone runs today's puzzle.
fn latest_day() -> u32 {
    (1..=25)
        .rev()
        .find(|d| fs::metadata(input_path(*d, false)).is_ok())
        .unwrap_or(1)
}

fn input_path(day: u32, is_demo: bool) -> String {
    let suffix = if is_demo { "-demo" } else { "" };
    format!("inputs/day{day:02}{suffix}.txt")
}

fn load_input(day: u32, is_demo: bool) -> String {
    let path = input_path(day, is_demo);
    fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("Could not read {path} (try: scripts/fetch.sh {day})")
    })
}
