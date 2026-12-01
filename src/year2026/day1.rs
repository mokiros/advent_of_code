use std::cmp::Ordering;

use crate::util::parsing::{parse_digits, SpacedLinesExt};

fn extreme_n_indices<T, const N: usize, const HIGHEST: bool>(
	items: impl IntoIterator<Item = (usize, T)>,
) -> [usize; N]
where
	T: Copy + Ord,
{
	let cmp_dir = |a: T, b: T| if HIGHEST { a.cmp(&b) } else { b.cmp(&a) };
	let mut top = [(None::<T>, 0usize); N];

	for (i, n) in items {
		let pos = top.partition_point(|&(v, _)| v.is_some_and(|v| cmp_dir(v, n) != Ordering::Less));

		if pos < N {
			top[pos..].rotate_right(1);
			top[pos] = (Some(n), i);
		}
	}

	top.map(|(_, i)| i)
}

pub fn top_n_indices<T, const N: usize>(items: impl IntoIterator<Item = (usize, T)>) -> [usize; N]
where
	T: Copy + Ord,
{
	extreme_n_indices::<T, N, true>(items)
}

pub fn bottom_n_indices<T, const N: usize>(
	items: impl IntoIterator<Item = (usize, T)>,
) -> [usize; N]
where
	T: Copy + Ord,
{
	extreme_n_indices::<T, N, false>(items)
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	let mut frequencies = [0u16; 1000];

	for line in buffer.spaced_lines::<0>() {
		let id: usize = parse_digits(line.text);
		frequencies[id] += 1;
	}

	let filtered = frequencies.into_iter().enumerate().filter(|&(_, n)| n > 0);
	let part1: usize = top_n_indices::<u16, 3>(filtered.clone())
		.into_iter()
		.product();
	let part2: usize = bottom_n_indices::<u16, 3>(filtered).into_iter().product();

	(part1.to_string(), part2.to_string())
}
