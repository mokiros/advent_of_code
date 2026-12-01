use crate::util::parsing::parse_digits;

type BitGridInteger = u128;

const LIGHTS_WIDTH: usize = 1000;
const LIGHTS_HEIGHT: usize = 1000;
const NUM_BITS: usize = BitGridInteger::BITS as usize;

type BitGridArray = [[BitGridInteger; LIGHTS_WIDTH.div_ceil(NUM_BITS)]; LIGHTS_HEIGHT];
type GridArray = [[u8; LIGHTS_WIDTH]; LIGHTS_HEIGHT];

struct BitGrid(Box<BitGridArray>);
struct Grid(Box<GridArray>);

struct Position {
	x: usize,
	y: usize,
}

#[derive(Clone, Copy)]
enum LightAction {
	TurnOn,
	TurnOff,
	Toggle,
}

impl LightAction {
	const fn apply_mask(self, word: &mut BitGridInteger, mask: BitGridInteger) {
		match self {
			Self::TurnOn => *word |= mask,
			Self::TurnOff => *word &= !mask,
			Self::Toggle => *word ^= mask,
		}
	}

	const fn apply_to_brightness(self, brightness: &mut u8) {
		match self {
			Self::TurnOn => *brightness += 1,
			Self::TurnOff => *brightness = brightness.saturating_sub(1),
			Self::Toggle => *brightness += 2,
		}
	}
}

impl BitGrid {
	fn new() -> Self {
		let b = Box::<BitGridArray>::new_zeroed();
		Self(unsafe { b.assume_init() })
	}

	fn apply(&mut self, action: LightAction, from: &Position, to: &Position) {
		assert!(from.x <= to.x && to.x < LIGHTS_WIDTH);
		assert!(from.y <= to.y && to.y < LIGHTS_HEIGHT);

		let first = from.x / NUM_BITS;
		let last = to.x / NUM_BITS;

		let first_mask = BitGridInteger::MAX >> (from.x % NUM_BITS);
		let last_mask = BitGridInteger::MAX << ((NUM_BITS - 1) - to.x % NUM_BITS);

		for line in &mut self.0[from.y..=to.y] {
			if first == last {
				action.apply_mask(&mut line[first], first_mask & last_mask);
			} else {
				action.apply_mask(&mut line[first], first_mask);
				for word in &mut line[first + 1..last] {
					action.apply_mask(word, BitGridInteger::MAX);
				}
				action.apply_mask(&mut line[last], last_mask);
			}
		}
	}

	fn count_lit(&self) -> u32 {
		self.0.iter().flatten().map(|word| word.count_ones()).sum()
	}
}

impl Grid {
	fn new() -> Self {
		let b = Box::<GridArray>::new_zeroed();
		Self(unsafe { b.assume_init() })
	}

	fn apply(&mut self, action: LightAction, from: &Position, to: &Position) {
		assert!(from.x <= to.x && to.x < LIGHTS_WIDTH);
		assert!(from.y <= to.y && to.y < LIGHTS_HEIGHT);

		for line in &mut self.0[from.y..=to.y] {
			for brightness in &mut line[from.x..=to.x] {
				action.apply_to_brightness(brightness);
			}
		}
	}

	fn total_brightness(&self) -> u32 {
		self.0
			.iter()
			.flatten()
			.map(|brightness| u32::from(*brightness))
			.sum()
	}
}

fn process_line(
	line: &[u8],
	space_positions: &[usize; 2],
	comma_positions: &[usize; 2],
) -> (LightAction, Position, Position) {
	let check_char = line[6];
	let action = match check_char {
		b'n' => LightAction::TurnOn,
		b'f' => LightAction::TurnOff,
		b' ' => LightAction::Toggle,
		_ => panic!("invalid character: {}", check_char as char),
	};

	let first_space_position = match action {
		LightAction::TurnOn => 7,
		LightAction::TurnOff => 8,
		LightAction::Toggle => 6,
	};

	let x1 = parse_digits(&line[(first_space_position + 1)..comma_positions[0]]);
	let y1 = parse_digits(&line[(comma_positions[0] + 1)..space_positions[0]]);

	let x2 = parse_digits(&line[(space_positions[1] + 1)..comma_positions[1]]);
	let y2 = parse_digits(&line[(comma_positions[1] + 1)..]);

	(action, Position { x: x1, y: y1 }, Position { x: x2, y: y2 })
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut space_positions = [0, 0];
	let mut comma_positions = [0, 0];

	let mut bit_grid = BitGrid::new();
	let mut grid = Grid::new();

	let mut line_start = 0;
	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			b' ' => {
				space_positions = [space_positions[1], i - line_start];
			}
			b',' => {
				comma_positions = [comma_positions[1], i - line_start];
			}
			b'\n' => {
				if line_start == i {
					continue;
				}

				let line_slice = &buffer[line_start..i];
				let (action, from, to) =
					process_line(line_slice, &space_positions, &comma_positions);
				bit_grid.apply(action, &from, &to);
				grid.apply(action, &from, &to);

				line_start = i + 1;
				space_positions = [0, 0];
				comma_positions = [0, 0];
			}
			_ => {}
		}
	}

	let part1 = bit_grid.count_lit();
	let part2 = grid.total_brightness();

	(part1.to_string(), part2.to_string())
}
