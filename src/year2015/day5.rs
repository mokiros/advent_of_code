use std::collections::HashMap;

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 0;
	let mut part2 = 0;

	let mut vowel_count = 0;
	let mut twice_in_a_row = false;
	let mut naughty_string = false;
	let mut last_letters = [0, 0];

	let mut part2_two_letters_set = HashMap::<[u8; 2], usize>::new();
	let mut part2_has_two_letters = false;
	let mut part2_has_repeating_letter = false;

	let mut i = 0;

	for byte in buffer {
		if !part2_has_repeating_letter && *byte == last_letters[1] {
			part2_has_repeating_letter = true;
		}

		let mut is_naughty = false;
		let last_letter = last_letters[0];
		match *byte {
			b'b' => is_naughty = last_letter == b'a',
			b'd' => is_naughty = last_letter == b'c',
			b'q' => is_naughty = last_letter == b'p',
			b'y' => is_naughty = last_letter == b'x',
			b'a' | b'e' | b'i' | b'o' | b'u' => {
				vowel_count += 1;
			}
			b'\n' => {
				if vowel_count >= 3 && twice_in_a_row && !naughty_string {
					part1 += 1;
				}
				if part2_has_two_letters && part2_has_repeating_letter {
					part2 += 1;
				}

				vowel_count = 0;
				twice_in_a_row = false;
				naughty_string = false;
				last_letters = [0, 0];

				part2_two_letters_set.clear();
				part2_has_two_letters = false;
				part2_has_repeating_letter = false;

				i = 0;
				continue;
			}
			_ => {}
		}
		if !naughty_string && is_naughty {
			naughty_string = true;
		}
		if !twice_in_a_row && *byte == last_letter {
			twice_in_a_row = true;
		}
		last_letters = [*byte, last_letter];
		if !part2_has_two_letters && last_letters[1] != 0 {
			if let Some(last_index) = part2_two_letters_set.get(&last_letters) {
				if i - last_index > 1 {
					part2_has_two_letters = true;
				}
			} else {
				part2_two_letters_set.insert(last_letters, i);
			}
		}
		i += 1;
	}

	(part1.to_string(), part2.to_string())
}
