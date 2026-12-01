use crate::util::parsing::{parse_digits, SpacedLinesExt};

const fn get_ticker_value(value: &[u8]) -> i32 {
	match value {
		b"akitas" | b"vizslas" => 0,
		b"perfumes" => 1,
		b"samoyeds" | b"cars" => 2,
		b"children" | b"pomeranians" | b"trees" => 3,
		b"goldfish" => 5,
		b"cats" => 7,
		_ => -1,
	}
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = (0, 0);
	let mut part2 = (0, 0);

	buffer
		.spaced_lines::<7>()
		.enumerate()
		.for_each(|(i, line)| {
			let (match1, match2) = [2, 4, 6].into_iter().fold((0, 0), |(match1, match2), i| {
				let key = line.word(i).split_last().unwrap().1;
				let value = parse_digits(if i == 6 {
					line.word(i + 1)
				} else {
					line.word(i + 1).split_last().unwrap().1
				});
				let ticker_value = get_ticker_value(key);

				let match1 = match1 + i32::from(ticker_value == value);
				let match2 = match2
					+ i32::from(match key {
						b"cats" | b"trees" => value > ticker_value,
						b"pomeranians" | b"goldfish" => value < ticker_value,
						_ => value == ticker_value,
					});

				(match1, match2)
			});

			if match1 > part1.1 {
				part1 = (i + 1, match1);
			}
			if match2 > part2.1 {
				part2 = (i + 1, match2);
			}
		});

	(part1.0.to_string(), part2.0.to_string())
}
