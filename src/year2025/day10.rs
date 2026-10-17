const MAX_LIGHTS: u16 = 10;
const MAX_LIGHT_PATTERNS: u16 = 2_u16.pow(MAX_LIGHTS as u32);

fn solve_p1(target_pattern: u16, buttons: &[u16]) -> u64 {
	assert!(target_pattern < MAX_LIGHT_PATTERNS);

	let mut visited = [false; MAX_LIGHT_PATTERNS as usize];

	let mut queue: Vec<u16> = Vec::new();
	let mut new_queue: Vec<u16> = Vec::new();

	visited[0] = true;
	queue.push(0);

	let mut i = 0;
	loop {
		i += 1;
		assert!(!queue.is_empty(), "Queue is exhausted");
		for pattern in &queue {
			for button in buttons {
				let new_pattern = pattern ^ button;
				if new_pattern == target_pattern {
					return i;
				}
				if !visited[new_pattern as usize] {
					visited[new_pattern as usize] = true;
					new_queue.push(new_pattern);
				}
			}
		}

		std::mem::swap(&mut queue, &mut new_queue);
		new_queue.clear();
	}
}

const fn solve_p2(_buttons: &Vec<u16>, _joltage: &Vec<u16>) -> u64 {
	0
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1: u64 = 0;
	let mut part2: u64 = 0;

	let mut idx: usize = 0;

	let mut pattern: u16 = 0;
	let mut buttons: Vec<u16> = Vec::new();
	let mut joltage: Vec<u16> = Vec::new();

	let mut bytes = buffer.iter();
	while let Some(byte) = bytes.next() {
		match byte {
			b'[' => {
				assert!(idx == 0, "Encountered `[` later than expected");
				let mut len = 0;
				loop {
					let byte = bytes.next().expect("not end of buffer");
					match byte {
						b'.' => {}
						b'#' => {
							pattern |= 1 << len;
						}
						b']' => {
							break;
						}
						byte => {
							panic!("Invalid character: {}", *byte as char);
						}
					}
					len += 1;
				}
			}
			b'(' => {
				assert!(idx > 0, "Encountered `(` earlier than expected");
				let mut current_button: u16 = 0;
				loop {
					let byte = bytes.next().expect("not end of buffer");
					let digit = *byte - b'0';
					current_button |= 1 << digit;
					let byte = bytes.next().expect("not end of buffer");
					match byte {
						b',' => {}
						b')' => {
							break;
						}
						byte => {
							panic!("Invalid character: {}", *byte as char);
						}
					}
				}
				buttons.push(current_button);
			}
			b'{' => {
				assert!(idx > 1, "Encountered `{{` earlier than expected");
				let mut current_joltage = 0;
				loop {
					let byte = bytes.next().expect("not end of buffer");
					match byte {
						b'0'..=b'9' => {
							let digit = u16::from(*byte - b'0');
							current_joltage = current_joltage * 10 + digit;
						}
						b',' => {
							joltage.push(current_joltage);
							current_joltage = 0;
						}
						b'}' => {
							break;
						}
						byte => {
							panic!("Invalid character: {}", *byte as char);
						}
					}
				}
			}
			b' ' => {
				idx += 1;
			}
			b'\n' => {
				if idx != 0 {
					part1 += solve_p1(pattern, &buttons);
					part2 += solve_p2(&buttons, &joltage);
				}
				pattern = 0;
				buttons.clear();
				joltage.clear();
				idx = 0;
			}
			_ => panic!("Invalid format"),
		}
	}

	(part1.to_string(), part2.to_string())
}
