use crate::{get_input, passthrough as dbg, part1::*};

fn get_squares<'a>(pos: &'a Tree, forest: &'a Forest, d: usize) -> Vec<[Option<&'a Tree>;4]> {
	(0..d).map(|r|
		[
			forest.get(pos.1).and_then(|l| l.get(pos.2 + r)),
			forest.get(pos.1 + r).and_then(|l| l.get(pos.2 + d)),
			forest.get(pos.1 + d).and_then(|l| l.get(pos.2 + d - r)),
			forest.get(pos.1 + d - r).and_then(|l| l.get(pos.2)),
		]
	).collect()
}

fn count_squares<'a>(pos: &Tree, forest: &Forest) -> u64 {
	let mut d = 1;
	let mut found = 0;
	'forest: loop {
		let trees  = dbg!(get_squares(pos, forest, d));
		for tree_groups in trees.iter() {
			match is_square(*tree_groups) {
				None => break 'forest,
				Some(true) => found += 1,
				Some(false) => {},
			}
		}
		d += 1;
	}
	found
}

pub fn get_all_squares(forest: &Forest) -> u64 {
	forest.iter()
		.map(|l| l.iter().map(|t| count_squares(t, forest)).reduce(|a, b| a + b).unwrap())
		.reduce(|a, b| a + b).unwrap()
}

pub fn main() -> u64 {
	let input = parse_forest(&get_input());
	get_all_squares(&input)
}
