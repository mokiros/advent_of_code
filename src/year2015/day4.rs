use md5::compute;
use std::io::Write;

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut input = std::str::from_utf8(buffer)
		.unwrap()
		.trim()
		.to_string()
		.into_bytes();

	let prefix_len = input.len();

	let mut counter = 0u64;
	let mut part1 = 0u64;

	let part2 = loop {
		counter += 1;

		input.truncate(prefix_len);
		write!(&mut input, "{counter}").unwrap();

		let hash = compute(&input).0;

		if hash[0] != 0 || hash[1] != 0 {
			continue;
		}

		if part1 == 0 && hash[2] < 0x10 {
			part1 = counter;
		}

		if hash[2] == 0 {
			break counter;
		}
	};

	(part1.to_string(), part2.to_string())
}
