const IGNORE_TARGET: &[u8] = b":\"red\"";

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 0;

	let mut reading_number = false;
	let mut current_number: i32 = 0;
	let mut is_negative = false;

	let mut brackets_numbers = vec![0i32];
	let mut brackets_stack = 0;
	let mut ignoring_numbers = false;
	let mut ignore_depth = 0;

	let mut current_bracket_sum = &mut brackets_numbers[0];

	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			b'-' => {
				reading_number = true;
				is_negative = true;
				current_number = 0;
			}
			b'0'..=b'9' => {
				reading_number = true;
				current_number = current_number * 10 + i32::from(*byte - b'0');
			}
			_ => {
				if reading_number {
					let number = if is_negative {
						-current_number
					} else {
						current_number
					};
					part1 += number;

					if !ignoring_numbers {
						*current_bracket_sum += number;
					}

					reading_number = false;
					current_number = 0;
					is_negative = false;
				}
			}
		}

		match *byte {
			b'{' => {
				brackets_stack += 1;
				if !ignoring_numbers {
					current_bracket_sum = brackets_numbers.push_mut(0);
				}
			}
			b'}' => {
				brackets_stack -= 1;
				if !ignoring_numbers {
					let bracket_sum = brackets_numbers.pop().unwrap();
					current_bracket_sum = &mut brackets_numbers[brackets_stack];
					*current_bracket_sum += bracket_sum;
				} else if brackets_stack < ignore_depth {
					ignoring_numbers = false;
				}
			}
			b'"' if !ignoring_numbers && i > IGNORE_TARGET.len() => {
				let possible_red_slice = &buffer[i - IGNORE_TARGET.len() + 1..=i];
				if matches!(possible_red_slice, IGNORE_TARGET) {
					ignoring_numbers = true;
					ignore_depth = brackets_stack;
					brackets_numbers.pop();
					current_bracket_sum = &mut brackets_numbers[brackets_stack - 1];
				}
			}
			_ => {}
		}
	}

	let part2 = brackets_numbers[0];

	(part1.to_string(), part2.to_string())
}
