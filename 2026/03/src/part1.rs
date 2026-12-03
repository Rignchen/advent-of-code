use crate::{get_input, passthrough as dbg};

type Tree = (bool, usize, usize);
type Forest = Vec<Vec<Tree>>;

fn parse_forest(input: &str) -> Forest {
	input.lines().enumerate().map(|(l_i, l)| l.chars().enumerate().map(|(c_i, c)| (c == '#', l_i, c_i)).collect()).collect()
}

fn is_square(trees: [Option<&Tree>;4]) -> Option<bool> {
	let mut trees = trees.iter();
	if (trees.clone().any(|t| *t == None)) {
		None
	} else {
		Some(trees.all(|t| t.unwrap().0))
	}
}

fn get_squares(pos: &Tree, forest: &Forest) -> u64 {
	let mut d = 1;
	let mut found = 0;
	loop {
		let trees: [Option<&Tree>;4] = dbg!([
			Some(pos),
			forest.get(pos.1 + d).and_then(|l| l.get(pos.2)),
			forest.get(pos.1).and_then(|l| l.get(pos.2 + d)),
			forest.get(pos.1 + d).and_then(|l| l.get(pos.2 + d)),
		]);
		match dbg!(is_square(trees)) {
			None => break,
			Some(true) => found += 1,
			Some(false) => {},
		}
		d += 1;
	}
	found
}

fn get_all_squares(forest: &Forest) -> u64 {
	forest.iter()
		.map(|l| l.iter().map(|t| if t.0 {get_squares(t, forest)} else {0}).reduce(|a, b| a + b).unwrap())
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
