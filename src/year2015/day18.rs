use crate::util::{matrix::Matrix, position::Position};

fn set_corner_lights(map: &mut Matrix<bool>) {
	map.set(0, 0, true);
	map.set(map.width as isize - 1, 0, true);
	map.set(0, map.height as isize - 1, true);
	map.set(map.width as isize - 1, map.height as isize - 1, true);
}

fn game_of_life_tick(map: &Matrix<bool>) -> Matrix<bool> {
	let mut new_map = map.clone();

	for y in 0..map.height {
		for x in 0..map.width {
			let pos = Position::new(x as isize, y as isize);
			let count = map
				.get_neighbours(pos)
				.into_iter()
				.filter(|b| b.is_some_and(|b| b))
				.count();
			let light = new_map.get_mut(pos.x, pos.y).unwrap();
			*light = matches!((*light, count), (true, 2 | 3) | (false, 3));
		}
	}

	new_map
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut matrix = Matrix::read_map(buffer, |ch| ch == '#');
	let mut part2_matrix = matrix.clone();

	for _step in 0..100 {
		set_corner_lights(&mut part2_matrix);
		matrix = game_of_life_tick(&matrix);
		part2_matrix = game_of_life_tick(&part2_matrix);
	}
	set_corner_lights(&mut part2_matrix);

	let part1 = matrix.data.iter().filter(|b| **b).count();
	let part2 = part2_matrix.data.iter().filter(|b| **b).count();

	(part1.to_string(), part2.to_string())
}
