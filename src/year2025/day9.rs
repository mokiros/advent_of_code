pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1: u64 = 0;
	let mut part2: u64 = 0;

	let mut points: Vec<(u64, u64)> = Vec::new();
	let mut prev_val = 0;
	let mut val = 0;

	for b in buffer {
		match b {
			b',' => {
				prev_val = val;
				val = 0;
			}
			b'\n' => {
				if prev_val != 0 {
					points.push((prev_val, val));
					prev_val = 0;
				}
				val = 0;
			}
			_ => {
				val = val * 10 + u64::from(b - b'0');
			}
		}
	}

	assert!(points.len() >= 2);

	let first_point = points[0];
	let second_point = points[1];

	assert!(first_point.0 == second_point.0 || first_point.1 == second_point.1);

	let n = points.len();

	for i in 0..n {
		for j in (i + 1)..n {
			let a = points[i];
			let b = points[j];
			let area = (a.0.abs_diff(b.0) + 1) * (a.1.abs_diff(b.1) + 1);

			if area > part1 {
				part1 = area;
			}

			let min = (a.0.min(b.0), a.1.min(b.1));
			let max = (a.0.max(b.0), a.1.max(b.1));

			let is_within_bounds = matches!(
				points.windows(2).find(|w| {
					let a = w[0];
					let b = w[1];

					if a.0 == b.0 {
						
					} else {

					}
				}),
				None
			);
		}
	}

	(part1.to_string(), part2.to_string())
}
