pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 0;
	let mut part2 = 0;

	let mut dimensions = [0; 2];
	let mut is_width = false;

	let mut n = 0;

	for byte in buffer {
		match *byte {
			b'x' => {
				dimensions[usize::from(is_width)] = n;
				is_width = !is_width;
				n = 0;
			}
			b'\n' => {
				let length = dimensions[0];
				let width = dimensions[1];
				let height = n;

				let side1_surface = length * width;
				let side1_perimeter = (length + width) * 2;
				let side2_surface = width * height;
				let side2_perimeter = (width + height) * 2;
				let side3_surface = height * length;
				let side3_perimeter = (height + length) * 2;

				let surface_area = 2 * side1_surface + 2 * side2_surface + 2 * side3_surface;
				let smallest_side = side1_surface.min(side2_surface.min(side3_surface));
				let smallest_perimeter = side1_perimeter.min(side2_perimeter.min(side3_perimeter));

				let volume = length * width * height;

				part1 += surface_area + smallest_side;
				part2 += volume + smallest_perimeter;

				n = 0;
			}
			b'0'..=b'9' => {
				n = (n * 10) + (*byte as usize - b'0' as usize);
			}
			_ => {}
		}
	}

	(part1.to_string(), part2.to_string())
}
