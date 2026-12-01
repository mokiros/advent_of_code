use std::collections::HashMap;

use itertools::Itertools;

use crate::util::parsing::parse_digits;

fn process_line<'a>(line: &'a [u8], spaces: &[usize]) -> (&'a [u8], &'a [u8], i32) {
	let left_side = &line[..spaces[0]];
	let mut happiness = parse_digits(&line[spaces[2] + 1..spaces[3]]);
	let right_side = &line[spaces[9] + 1..line.len() - 1];

	if line[spaces[1] + 1] == b'l' {
		happiness = -happiness;
	}

	(left_side, right_side, happiness)
}

fn count_happiness(total_guests: usize, happiness_map: &HashMap<(usize, usize), i32>) -> i32 {
	let last_index = total_guests - 1;
	(0..total_guests)
		.permutations(total_guests)
		.fold(i32::MIN, |max_happiness, list| {
			let mut total_happiness = 0;
			for (i, guest_index) in list.iter().enumerate() {
				let previous_guest: usize = if i == 0 {
					list[last_index]
				} else {
					list[i - 1]
				};
				let next_guest: usize = if i == last_index {
					list[0]
				} else {
					list[i + 1]
				};
				let previous_guest_happiness = *happiness_map
					.get(&(*guest_index, previous_guest))
					.unwrap_or(&0);
				let next_guest_happiness =
					*happiness_map.get(&(*guest_index, next_guest)).unwrap_or(&0);
				total_happiness += previous_guest_happiness + next_guest_happiness;
			}
			max_happiness.max(total_happiness)
		})
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut spaces = vec![];

	let mut index_map: HashMap<&[u8], usize> = HashMap::new();
	let mut happiness_map: HashMap<(usize, usize), i32> = HashMap::new();

	let mut line_start = 0;
	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			b' ' => {
				spaces.push(i - line_start);
			}
			b'\n' => {
				if !spaces.is_empty() {
					let line_slice = &buffer[line_start..i];
					let (p1, p2, n) = process_line(line_slice, spaces.as_slice());
					let len = index_map.len();
					let p1_idx = *index_map.entry(p1).or_insert(len);
					let len = index_map.len();
					let p2_idx = *index_map.entry(p2).or_insert(len);
					happiness_map.insert((p1_idx, p2_idx), n);
				}
				spaces.clear();
				line_start = i + 1;
			}
			_ => {}
		}
	}

	let part1 = count_happiness(index_map.len(), &happiness_map);
	let part2 = count_happiness(index_map.len() + 1, &happiness_map);

	(part1.to_string(), part2.to_string())
}
