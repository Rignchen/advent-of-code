use crate::{get_input, passthrough as dbg};

pub type Tree = (bool, usize, usize);
pub type Forest = Vec<Vec<Tree>>;

pub fn parse_forest(input: &str) -> Forest {
	input.lines().enumerate().map(|(l_i, l)| l.chars().enumerate().map(|(c_i, c)| (c == '#', l_i, c_i)).collect()).collect()
}

pub fn is_square(trees: [Option<&Tree>;4]) -> Option<bool> {
	let mut trees = trees.iter();
	if (trees.clone().any(|t| *t == None)) {
		None
	} else {
		Some(trees.all(|t| t.unwrap().0))
	}
}

fn get_squares<'a>(pos: &'a Tree, forest: &'a Forest, d: usize) -> Vec<[Option<&'a Tree>;4]> {
	vec![[
		Some(pos),
		forest.get(pos.1 + d).and_then(|l| l.get(pos.2)),
		forest.get(pos.1).and_then(|l| l.get(pos.2 + d)),
		forest.get(pos.1 + d).and_then(|l| l.get(pos.2 + d)),
	]]
}

fn count_squares<'a>(pos: &Tree, forest: &Forest) -> u64 {
	let mut d = 1;
	let mut found = 0;
	'forest: loop {
		let trees  = get_squares(pos, forest, d);
		for tree_groups in trees.iter() {
			match dbg!(is_square(*tree_groups)) {
				None => break 'forest,
				Some(true) => found += 1,
				Some(false) => {},
			}
		}
		d += 1;
	}
	found
}

fn get_all_squares(forest: &Forest) -> u64 {
	forest.iter()
		.map(|l| l.iter().map(|t| if t.0 {count_squares(t, forest)} else {0}).reduce(|a, b| a + b).unwrap())
		.reduce(|a, b| a + b).unwrap()
}

pub fn main() -> u64 {
	let input = dbg!(parse_forest(&get_input()));
	get_all_squares(&input)
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn _is_square() {
		assert_eq!(is_square([Some(&(true, 0, 0)), None, Some(&(true, 0, 0)), Some(&(true, 0, 0))]), None);
		assert_eq!(is_square([Some(&(true, 0, 0)), Some(&(true, 0, 0)), Some(&(true, 0, 0)), Some(&(true, 0, 0))]), Some(true));
		assert_eq!(is_square([Some(&(true, 0, 0)), Some(&(true, 0, 0)), Some(&(false, 0, 0)), Some(&(true, 0, 0))]), Some(false));
	}
}
