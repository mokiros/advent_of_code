use itertools::Itertools;

const FORBIDDEN_LETTERS: [u8; 3] = *b"ilo";
const FORBIDDEN_LETTER_INDEXES: [u8; 3] = {
	let mut indexes = [0, 0, 0];

	let mut i = 0;
	#[allow(clippy::cast_possible_truncation)]
	while i < FORBIDDEN_LETTERS.len() {
		indexes[i] = FORBIDDEN_LETTERS[i] - b'a' - (i as u8 + 1);
		i += 1;
	}

	indexes
};

#[allow(clippy::cast_possible_truncation)]
const BASE: u8 = b'z' - b'a' + 1 - FORBIDDEN_LETTERS.len() as u8;

fn check_password(password: &[u8]) -> bool {
	let straight = password.windows(3).any(|letters| {
		letters
			.windows(2)
			.all(|pair| pair[0] + 1 == pair[1] && !FORBIDDEN_LETTER_INDEXES.contains(&pair[0]))
	});

	let pairs = password
		.windows(2)
		.filter_map(|window| {
			if window[0] == window[1] {
				Some(window[0])
			} else {
				None
			}
		})
		.tuple_combinations()
		.any(|(a, b)| a != b);

	straight && pairs
}

fn increment(password: &mut [u8]) {
	for digit in password.iter_mut().rev() {
		*digit += 1;
		if *digit < BASE {
			return;
		}
		*digit = 0;
	}
}

fn next_valid(password: &mut [u8]) {
	loop {
		increment(password);
		if check_password(password) {
			return;
		}
	}
}

fn decode(password: &[u8]) -> String {
	password
		.iter()
		.map(|&compressed| {
			let mut byte = compressed;
			for index in FORBIDDEN_LETTER_INDEXES {
				if compressed > index {
					byte += 1;
				}
			}
			(byte + b'a') as char
		})
		.collect()
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut password: Vec<u8> = buffer
		.iter()
		.filter(|byte| byte.is_ascii_lowercase())
		.map(|byte| {
			let mut index = *byte - b'a';
			for letter in FORBIDDEN_LETTERS {
				if *byte >= letter {
					index -= 1;
				}
			}
			index
		})
		.collect();

	next_valid(&mut password);
	let part1 = decode(&password);

	next_valid(&mut password);
	let part2 = decode(&password);

	(part1, part2)
}
