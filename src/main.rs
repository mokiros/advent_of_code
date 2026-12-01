use std::{fs, path::PathBuf, time::Instant};

use anyhow::{bail, Context, Result};
use clap::Parser;

mod util;

mod year2015;
mod year2024;
mod year2025;
mod year2026;

pub type Solver = fn(&[u8]) -> (String, String);

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
	#[arg(short, long)]
	year: Option<u16>,

	#[arg(short, long)]
	day: Option<u8>,

	#[arg(short, long)]
	cookies_path: Option<PathBuf>,

	#[arg(short, long)]
	example_only: bool,

	#[arg(short, long)]
	skip_example: bool,
}

// Each year owns its own solver registry.
const SOLVERS_BY_YEAR: &[(u16, &[(u8, Solver)])] = &[
	(2015, year2015::SOLVERS),
	(2024, year2024::SOLVERS),
	(2025, year2025::SOLVERS),
	(2026, year2026::SOLVERS),
];

fn check_example(year: u16, day: u8, solve: Solver) -> Result<()> {
	let input_path = PathBuf::from("input")
		.join("examples")
		.join(year.to_string())
		.join(format!("{day}.txt"));

	let answer_path = PathBuf::from("input")
		.join("examples")
		.join(year.to_string())
		.join(format!("{day}_answer.txt"));

	let input =
		fs::read(&input_path).with_context(|| format!("reading {}", input_path.display()))?;

	let answers = fs::read_to_string(&answer_path)
		.with_context(|| format!("reading {}", answer_path.display()))?;

	let (actual1, actual2) = solve(&input);

	let mut lines = answers.lines();
	let expected1 = lines.next().unwrap_or("").trim();
	let expected2 = lines.next().unwrap_or("").trim();

	check_answer(year, day, "part 1", expected1, &actual1)?;
	check_answer(year, day, "part 2", expected2, &actual2)?;

	println!("Example: passed");

	Ok(())
}

fn check_answer(year: u16, day: u8, part: &str, expected: &str, actual: &str) -> Result<()> {
	// An empty expected answer means that the part is not being checked.
	if !expected.is_empty() && expected != actual {
		bail!("Year {year}, day {day}: {part} mismatch (expected {expected}, got {actual})");
	}

	Ok(())
}

fn run(
	year: u16,
	day: u8,
	example_only: bool,
	skip_example: bool,
	http_cookies: Option<&String>,
	solve: Solver,
) -> Result<()> {
	println!("Year {year}, Day {day}");

	if !skip_example {
		check_example(year, day, solve)?;

		if example_only {
			return Ok(());
		}
	}

	let input_path = PathBuf::from("input")
		.join(year.to_string())
		.join(format!("{day}.txt"));

	let input_file_exists = input_path.exists();
	let input = if input_file_exists {
		fs::read(&input_path).with_context(|| format!("reading {}", input_path.display()))?
	} else {
		let Some(cookies) = http_cookies else {
			bail!(
				"No input file for Year {year} Day {day}; can't download - cookies not specified"
			);
		};
		let res = ureq::get(format!("https://adventofcode.com/{year}/day/{day}/input"))
			.header("Cookie", cookies)
			.call()?
			.body_mut()
			.read_to_vec()?;
		fs::write(input_path, &res)?;
		res
	};

	let start = Instant::now();
	let (part1, part2) = solve(&input);
	let elapsed = start.elapsed();

	println!("Part 1: {part1}");
	println!("Part 2: {part2}");
	println!("Runtime: {elapsed:.2?}");

	Ok(())
}

fn execute(args: &Args) -> Result<()> {
	let mut selected: Vec<(u16, u8, Solver)> = Vec::new();

	// Only iterate over days that actually have registered solutions.
	for &(year, solvers) in SOLVERS_BY_YEAR {
		if args.year.is_some_and(|wanted| wanted != year) {
			continue;
		}

		for &(day, solve) in solvers {
			if args.day.is_some_and(|wanted| wanted != day) {
				continue;
			}

			selected.push((year, day, solve));
		}
	}

	if selected.is_empty() {
		match (args.year, args.day) {
			(Some(year), Some(day)) => {
				bail!("No solution registered for year {year}, day {day}");
			}
			(Some(year), None) => {
				bail!("No solutions registered for year {year}");
			}
			(None, Some(day)) => {
				bail!("No solutions registered for day {day}");
			}
			(None, None) => {
				bail!("No solutions registered");
			}
		}
	}

	let cookies = if let Some(cookies_path) = &args.cookies_path {
		Some(
			String::from_utf8(
				fs::read(cookies_path)
					.with_context(|| format!("reading {}", cookies_path.display()))?,
			)?
			.trim()
			.to_string(),
		)
	} else {
		None
	};

	for (year, day, solve) in selected {
		run(
			year,
			day,
			args.example_only,
			args.skip_example,
			cookies.as_ref(),
			solve,
		)?;
	}

	Ok(())
}

fn main() -> Result<()> {
	execute(&Args::parse())
}
