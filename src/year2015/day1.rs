const UP_FLOOR: u8 = b'(';
const DOWN_FLOOR: u8 = b')';

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 0;
	let mut part2 = 0;

	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			UP_FLOOR => part1 += 1,
			DOWN_FLOOR => part1 -= 1,
			_ => {}
		}
		if part1 == -1 && part2 == 0 {
			part2 = i + 1;
		}
	}

	(part1.to_string(), part2.to_string())
}
