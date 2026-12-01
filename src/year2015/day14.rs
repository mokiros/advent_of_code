use crate::util::parsing::{parse_digits, SpacedLinesExt};

const SECONDS: i32 = 2503;

struct Reindeer {
	speed: i32,
	fly_time: i32,
	rest_time: i32,
	cooldown: i32,
	points: i32,
	distance: i32,
}

impl Reindeer {
	const fn tick(&mut self) {
		self.cooldown -= 1;
		if self.cooldown < 0 {
			self.distance += self.speed;
			if self.cooldown <= -self.fly_time {
				self.cooldown = self.rest_time;
			}
		}
	}
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut part1 = 0;

	let mut reindeers: Vec<Reindeer> = vec![];

	for line in buffer.spaced_lines::<14>() {
		let speed = parse_digits(line.word(3));
		let fly_time = parse_digits(line.word(6));
		let rest_time = parse_digits(line.word(13));

		reindeers.push(Reindeer {
			speed,
			fly_time,
			rest_time,
			cooldown: 0,
			points: 0,
			distance: 0,
		});

		let cycle_time = fly_time + rest_time;
		let full_cycles = SECONDS / cycle_time;

		let last_cycle_time = SECONDS - full_cycles * cycle_time;

		let full_cycle_distance = full_cycles * fly_time * speed;
		let last_cycle_distance = fly_time.min(last_cycle_time) * speed;

		let total_distance = full_cycle_distance + last_cycle_distance;
		if total_distance > part1 {
			part1 = total_distance;
		}
	}

	for _second in 0..SECONDS {
		let mut first_place_distance = 0;

		for reindeer in &mut reindeers {
			reindeer.tick();
			if reindeer.distance > first_place_distance {
				first_place_distance = reindeer.distance;
			}
		}

		for reindeer in &mut reindeers {
			if reindeer.distance >= first_place_distance {
				reindeer.points += 1;
			}
		}
	}

	let part2 = reindeers
		.iter()
		.map(|reindeer| reindeer.points)
		.max()
		.unwrap();

	(part1.to_string(), part2.to_string())
}
