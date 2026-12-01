pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut escaped_count = 0;
	let mut extra_count = 0;

	let mut i = 0;
	while i < buffer.len() {
		match buffer[i] {
			b'\\' => {
				extra_count += 1;
				match buffer[i + 1] {
					b'\\' | b'"' => {
						escaped_count += 1;
						extra_count += 1;
						i += 1;
					}
					b'x' => {
						escaped_count += 3;
						i += 3;
					}
					_ => {}
				}
			}
			b'"' => {
				extra_count += 1;
			}
			b'\n' if buffer[i - 1] == b'"' => {
				escaped_count += 2;
				extra_count += 2;
			}
			_ => {}
		}
		i += 1;
	}

	let part1 = escaped_count;
	let part2 = extra_count;

	(part1.to_string(), part2.to_string())
}
