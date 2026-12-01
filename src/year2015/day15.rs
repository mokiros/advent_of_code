use crate::util::parsing::SpacedLinesExt;

type Props = [i32; 5]; // capacity, durability, flavor, texture, calories

fn parse_num(word: &[u8]) -> i32 {
	let word = word.strip_suffix(b",").unwrap_or(word);
	std::str::from_utf8(word).unwrap().parse().unwrap()
}

fn score(totals: Props, calories: Option<i32>) -> i32 {
	if calories.is_some_and(|c| totals[4] != c) {
		return 0;
	}
	totals[..4].iter().map(|&t| t.max(0)).product()
}

fn add(totals: Props, ingredient: &Props, amount: i32) -> Props {
	std::array::from_fn(|i| totals[i] + ingredient[i] * amount)
}

fn best_score(ingredients: &[Props], remaining: i32, totals: Props, calories: Option<i32>) -> i32 {
	let Some((first, rest)) = ingredients.split_first() else {
		return 0;
	};
	if rest.is_empty() {
		// Last ingredient gets whatever is left, so the total is always 100.
		return score(add(totals, first, remaining), calories);
	}
	(0..=remaining)
		.map(|amount| {
			best_score(
				rest,
				remaining - amount,
				add(totals, first, amount),
				calories,
			)
		})
		.max()
		.unwrap()
}

pub fn solve(buffer: &[u8]) -> (String, String) {
	// "Sugar: capacity 3, durability 0, flavor 0, texture -3, calories 2"
	let ingredients: Vec<Props> = buffer
		.spaced_lines::<10>()
		.map(|line| [2, 4, 6, 8, 10].map(|i| parse_num(line.word(i))))
		.collect();

	let part1 = best_score(&ingredients, 100, [0; 5], None);
	let part2 = best_score(&ingredients, 100, [0; 5], Some(500));

	(part1.to_string(), part2.to_string())
}
