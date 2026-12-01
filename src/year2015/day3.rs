use std::collections::HashSet;

const fn apply_byte_to_pos(byte: u8, pos: &mut (i32, i32)) {
	match byte {
		b'>' => pos.0 += 1,
		b'<' => pos.0 -= 1,
		b'^' => pos.1 += 1,
		b'v' => pos.1 -= 1,
		_ => {}
	}
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 1;
	let mut part2 = 0;

	let mut santa_pos = (0, 0);

	let mut part2_santas = [(0, 0), (0, 0)];
	let mut is_robo_santa = false;

	let mut part1_coordinates = HashSet::<(i32, i32)>::new();
	let mut part2_coordinates = HashSet::<(i32, i32)>::new();

	for byte in buffer {
		{
			// part 1
			apply_byte_to_pos(*byte, &mut santa_pos);
			part1 += usize::from(part1_coordinates.insert(santa_pos));
		}
		{
			// part 2
			let pos: &mut (i32, i32) = &mut part2_santas[usize::from(is_robo_santa)];
			is_robo_santa = !is_robo_santa;

			apply_byte_to_pos(*byte, pos);
			part2 += usize::from(part2_coordinates.insert(*pos));
		}
	}

	(part1.to_string(), part2.to_string())
}
