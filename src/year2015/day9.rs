use std::collections::HashMap;

use crate::util::parsing::parse_digits;

const INF: u32 = u32::MAX / 2;

fn build_matrix(n: usize, dist: &HashMap<(usize, usize), u32>) -> Vec<Vec<u32>> {
	let mut d = vec![vec![INF; n]; n];
	#[allow(clippy::needless_range_loop)]
	for i in 0..n {
		for j in 0..n {
			if i == j {
				d[i][j] = 0;
			} else if let Some(&w) = dist.get(&(i, j)).or_else(|| dist.get(&(j, i))) {
				d[i][j] = w;
			}
		}
	}
	d
}

fn dfs(
	d: &[Vec<u32>],
	path: &mut Vec<usize>,
	visited: &mut [bool],
	cost: u32,
	best: &mut u32,
	best_path: &mut Vec<usize>,
	longest: bool,
) {
	let n = d.len();
	let last = *path.last().unwrap();

	if path.len() == n {
		let better = best_path.is_empty() || if longest { cost > *best } else { cost < *best };
		if better {
			*best = cost;
			*best_path = path.clone();
		}
		return;
	}

	for next in 0..n {
		if visited[next] || d[last][next] >= INF {
			continue; // already visited, or edge doesn't exist
		}
		let new_cost = cost + d[last][next];
		if !longest && !best_path.is_empty() && new_cost >= *best {
			continue;
		}
		visited[next] = true;
		path.push(next);
		dfs(d, path, visited, new_cost, best, best_path, longest);
		path.pop();
		visited[next] = false;
	}
}

fn tsp(d: &[Vec<u32>], longest: bool) -> u32 {
	let n = d.len();
	assert_ne!(n, 0);
	let mut visited = vec![false; n];
	let mut best = 0;
	let mut best_path = Vec::new();

	for start in 0..n {
		visited[start] = true;
		let mut path = vec![start];
		dfs(
			d,
			&mut path,
			&mut visited,
			0,
			&mut best,
			&mut best_path,
			longest,
		);
		visited[start] = false;
	}

	assert!(!best_path.is_empty(), "no path visits every location");
	best
}

fn process_line<'a>(line: &'a [u8], spaces: &[usize; 4]) -> (&'a [u8], &'a [u8], u32) {
	let first_location_slice = &line[0..spaces[0]];
	let second_location_slice = &line[spaces[1] + 1..spaces[2]];
	let distance = parse_digits(&line[spaces[3] + 1..]);

	(first_location_slice, second_location_slice, distance)
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut spaces = [0, 0, 0, 0];
	let mut space_count = 0;

	let mut locations: HashMap<&[u8], usize> = HashMap::new();
	let mut location_count = 0;

	let mut map: HashMap<(usize, usize), u32> = HashMap::new();

	let mut line_start = 0;
	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			b' ' => {
				assert!(space_count < 4);
				spaces[space_count] = i - line_start;
				space_count += 1;
			}
			b'\n' => {
				if space_count > 0 {
					assert_eq!(space_count, 4);
					let (start, end, distance) = process_line(&buffer[line_start..i], &spaces);
					#[allow(clippy::option_if_let_else)]
					let start_index = if let Some(index) = locations.get(start) {
						*index
					} else {
						let current_location_count = location_count;
						locations.insert(start, current_location_count);
						location_count += 1;
						current_location_count
					};
					#[allow(clippy::option_if_let_else)]
					let end_index = if let Some(index) = locations.get(end) {
						*index
					} else {
						let current_location_count = location_count;
						locations.insert(end, current_location_count);
						location_count += 1;
						current_location_count
					};
					map.insert((start_index, end_index), distance);
				}
				spaces = [0, 0, 0, 0];
				space_count = 0;
				line_start = i + 1;
			}
			_ => {}
		}
	}

	let d = build_matrix(location_count, &map);
	let part1 = tsp(&d, false);
	let part2 = tsp(&d, true);

	(part1.to_string(), part2.to_string())
}
