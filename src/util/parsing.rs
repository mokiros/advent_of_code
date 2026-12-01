use std::ops::{Add, Mul, Neg};

pub fn parse_digits<T>(bytes: &[u8]) -> T
where
	T: From<u8> + Copy + Mul<Output = T> + Add<Output = T>,
{
	let ten = T::from(10);
	bytes
		.iter()
		.fold(T::from(0), |acc, &b| acc * ten + T::from(b - b'0'))
}

/// Like `parse_digits`, but accepts a leading '-' (signed types only).
pub fn parse_int<T>(bytes: &[u8]) -> T
where
	T: From<u8> + Copy + Mul<Output = T> + Add<Output = T> + Neg<Output = T>,
{
	match bytes {
		[b'-', rest @ ..] => -parse_digits::<T>(rest),
		_ => parse_digits(bytes),
	}
}

pub struct Line<'a, const N: usize> {
	pub text: &'a [u8],
	spaces: [usize; N],
	count: usize,
}

impl<'a, const N: usize> Line<'a, N> {
	/// i-th space-separated word, 0-based.
	pub fn word(&self, i: usize) -> &'a [u8] {
		assert!(i <= self.count, "line has fewer than {} words", i + 1);
		let start = if i == 0 { 0 } else { self.spaces[i - 1] + 1 };
		let end = if i < self.count {
			self.spaces[i]
		} else {
			self.text.len()
		};
		&self.text[start..end]
	}
}

pub struct SpacedLines<'a, const N: usize> {
	rest: &'a [u8],
}

impl<'a, const N: usize> Iterator for SpacedLines<'a, N> {
	type Item = Line<'a, N>;

	fn next(&mut self) -> Option<Self::Item> {
		loop {
			let rest = self.rest;
			if rest.is_empty() {
				return None;
			}
			let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
			let mut text = &rest[..end];
			self.rest = &rest[(end + 1).min(rest.len())..];

			if let [head @ .., b'\r'] = text {
				text = head;
			}
			if text.is_empty() {
				continue; // skip blank lines
			}

			let mut spaces = [0; N];
			let mut count = 0;
			for (i, &b) in text.iter().enumerate() {
				if b == b' ' && count < N {
					spaces[count] = i;
					count += 1;
				}
			}
			return Some(Line {
				text,
				spaces,
				count,
			});
		}
	}
}

pub trait SpacedLinesExt {
	fn spaced_lines<const N: usize>(&self) -> SpacedLines<'_, N>;
}

impl SpacedLinesExt for [u8] {
	fn spaced_lines<const N: usize>(&self) -> SpacedLines<'_, N> {
		SpacedLines { rest: self }
	}
}
