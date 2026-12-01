const PART1_STEPS: usize = 40;
const PART2_STEPS: usize = 50;

fn look_and_say(input: &[u8], output: &mut Vec<u8>) {
	let mut current_byte = input[0];
	let mut count = 1;
	for byte in input.iter().skip(1) {
		if *byte == current_byte {
			count += 1;
		} else {
			output.push(count);
			output.push(current_byte);
			current_byte = *byte;
			count = 1;
		}
	}
	output.push(count);
	output.push(current_byte);
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut digits: Vec<u8> = buffer
		.iter()
		.filter_map(|b| {
			if b.is_ascii_digit() {
				Some(b - b'0')
			} else {
				None
			}
		})
		.collect();
	let mut digits2: Vec<u8> = Vec::with_capacity(digits.len() * 2);

	for _step in 0..PART1_STEPS {
		look_and_say(&digits, &mut digits2);
		std::mem::swap(&mut digits, &mut digits2);
		digits2.clear();
	}
	let part1 = digits.len();

	for _step in PART1_STEPS..PART2_STEPS {
		look_and_say(&digits, &mut digits2);
		std::mem::swap(&mut digits, &mut digits2);
		digits2.clear();
	}
	let part2 = digits.len();

	(part1.to_string(), part2.to_string())
}
