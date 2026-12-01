use crate::util::parsing::parse_digits;

const FIRST_LETTER: u8 = b'a' - 1;
const LAST_LETTER: u8 = b'z';

const LETTER_RANGE: usize = (LAST_LETTER - FIRST_LETTER + 1) as usize;

// subtracting 1 because we start at "a"
const MAX_RANGE: usize = LETTER_RANGE * LETTER_RANGE - 1;

type WireMap = [WireSource; MAX_RANGE];
type WireCache = [Option<u16>; MAX_RANGE];

struct Wire(u16);

impl Wire {
	const fn new(slice: &[u8]) -> Self {
		match slice.len() {
			1 => {
				assert!(slice[0] > FIRST_LETTER && slice[0] <= LAST_LETTER);
				Self((slice[0] - FIRST_LETTER - 1) as u16)
			}
			2 => {
				assert!(slice[0] > FIRST_LETTER && slice[0] <= LAST_LETTER);
				assert!(slice[1] > FIRST_LETTER && slice[1] <= LAST_LETTER);
				#[allow(clippy::cast_possible_truncation)]
				Self(
					(slice[0] - FIRST_LETTER) as u16 * LETTER_RANGE as u16
						+ (slice[1] - FIRST_LETTER) as u16
						- 1,
				)
			}
			_ => panic!("Invalid length"),
		}
	}

	fn get_value(&self, wire_map: &WireMap, cache: &mut WireCache) -> u16 {
		let index = self.0 as usize;

		if let Some(value) = cache[index] {
			return value;
		}

		let value = wire_map[index].get_value(wire_map, cache);
		cache[index] = Some(value);

		value
	}
}

enum InputOption {
	Wire(Wire),
	Value(u16),
}

impl InputOption {
	fn new(slice: &[u8]) -> Self {
		if slice[0].is_ascii_digit() {
			Self::Value(parse_u16(slice))
		} else {
			Self::Wire(Wire::new(slice))
		}
	}

	fn get_value(&self, wire_map: &WireMap, cache: &mut WireCache) -> u16 {
		match self {
			Self::Wire(wire) => wire.get_value(wire_map, cache),
			Self::Value(value) => *value,
		}
	}
}

enum Gate {
	And {
		left: InputOption,
		right: InputOption,
	},
	Or {
		left: InputOption,
		right: InputOption,
	},
	Lshift {
		left: InputOption,
		right: InputOption,
	},
	Rshift {
		left: InputOption,
		right: InputOption,
	},
	Not {
		input: InputOption,
	},
}

enum WireSource {
	None,
	Input(InputOption),
	Gate(Gate),
}

impl WireSource {
	fn get_value(&self, wire_map: &WireMap, cache: &mut WireCache) -> u16 {
		match self {
			Self::None => panic!("undefined source"),
			Self::Input(input_option) => input_option.get_value(wire_map, cache),
			Self::Gate(gate) => match gate {
				Gate::And { left, right } => {
					let left_value = left.get_value(wire_map, cache);
					let right_value = right.get_value(wire_map, cache);

					left_value & right_value
				}
				Gate::Or { left, right } => {
					let left_value = left.get_value(wire_map, cache);
					let right_value = right.get_value(wire_map, cache);

					left_value | right_value
				}
				Gate::Lshift { left, right } => {
					let left_value = left.get_value(wire_map, cache);
					let right_value = right.get_value(wire_map, cache);

					left_value << right_value
				}
				Gate::Rshift { left, right } => {
					let left_value = left.get_value(wire_map, cache);
					let right_value = right.get_value(wire_map, cache);

					left_value >> right_value
				}
				Gate::Not { input } => {
					let value = input.get_value(wire_map, cache);

					!value
				}
			},
		}
	}
}

fn parse_u16(slice: &[u8]) -> u16 {
	parse_digits(slice)
}

fn process_line(line: &[u8], spaces: &[usize; 4], space_count: usize) -> (WireSource, Wire) {
	let out_wire_slice = &line[spaces[space_count - 1] + 1..];
	let out_wire = Wire::new(out_wire_slice);
	match space_count {
		2 => (
			WireSource::Input(InputOption::new(&line[0..spaces[0]])),
			out_wire,
		),
		3 => {
			assert_eq!(spaces[0], "NOT".len());

			let gate = Gate::Not {
				input: InputOption::new(&line[spaces[0] + 1..spaces[1]]),
			};

			(WireSource::Gate(gate), out_wire)
		}
		4 => {
			let first_letter = &line[spaces[0] + 1];

			let left = InputOption::new(&line[0..spaces[0]]);
			let right = InputOption::new(&line[spaces[1] + 1..spaces[2]]);

			let gate = match *first_letter {
				b'A' => Gate::And { left, right },
				b'O' => Gate::Or { left, right },
				b'L' => Gate::Lshift { left, right },
				b'R' => Gate::Rshift { left, right },
				_ => unreachable!(),
			};

			(WireSource::Gate(gate), out_wire)
		}
		_ => unreachable!(),
	}
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut wire_map: WireMap = [const { WireSource::None }; MAX_RANGE];
	let mut wire_cache: WireCache = [const { None }; MAX_RANGE];

	let mut space_count: usize = 0;
	let mut spaces = [0usize; 4];

	let mut line_start = 0;
	for (i, byte) in buffer.iter().enumerate() {
		match *byte {
			b' ' => {
				assert!(space_count < 4, "too many spaces on one line");
				spaces[space_count] = i - line_start;
				space_count += 1;
			}
			b'\n' => {
				if space_count > 1 {
					let slice = &buffer[line_start..i];
					let (source, out) = process_line(slice, &spaces, space_count);
					wire_map[out.0 as usize] = source;
				}
				line_start = i + 1;
				space_count = 0;
				spaces = [0, 0, 0, 0];
			}
			_ => {}
		}
	}

	let wire_a = Wire::new(b"a");
	let wire_a_index = wire_a.0 as usize;
	let part1 = wire_map[wire_a_index].get_value(&wire_map, &mut wire_cache);

	let wire_b = Wire::new(b"b");
	wire_cache.fill(None);
	wire_cache[wire_b.0 as usize] = Some(part1);

	let part2 = wire_map[wire_a_index].get_value(&wire_map, &mut wire_cache);

	(part1.to_string(), part2.to_string())
}
