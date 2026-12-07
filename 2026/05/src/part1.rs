use crate::{*, passthrough as dbg};
use std::collections::HashMap;
use regex::regex;

#[derive(Debug, Clone, PartialEq, Eq)]
struct CoordinateMap(HashMap<String, Coordinate>);
impl CoordinateMap {
	fn parse(text: &str) -> Self {
		Self(text.lines().map(Coordinate::parse).collect())
	}
	fn new() -> Self {
		Self(HashMap::new())
	}
	fn filter_usefull(&self, searched: &str, found: &mut Vec<String>) -> Self {
		if found.contains(&searched.to_string()) {
			return Self::new();
		}
		let map =  &self.0;
		let searched_coord = map[searched].clone();
		found.push(searched.to_string());
		let mut out = HashMap::from([(searched.to_string(), searched_coord.clone())]);
		match searched_coord {
			Coordinate::Offsetted { from, .. } => {
				out.extend(self.filter_usefull(&from, found).0);
			},
			Coordinate::Between { first, second, .. } => {
				out.extend(self.filter_usefull(&first, found).0);
				out.extend(self.filter_usefull(&second, found).0);
			},
			_ => {}
		}
		Self(out)
	}
	fn solve(self, searched: &str) -> Self {
		let coord = self.0[searched].clone();
		let mut copy = self.clone();
		match coord {
			Coordinate::Offsetted { x, y, from } => {
				copy = self.solve(&from);
				let from = copy.0[&from].xy().unwrap();
				let exact = Coordinate::Exact {
					x: from.0 + x,
					y: from.1 + y,
				};
				copy.0.insert(searched.to_string(), exact);
			},
			Coordinate::Between { first, second } => {
				copy = self.solve(&first).solve(&second);
				let first = &copy.0[&first].xy().unwrap();
				let second = &copy.0[&second].xy().unwrap();
				let middle = Coordinate::Exact {
					x: (first.0 + second.0)/2,
					y: (first.1 + second.1)/2,
				};
				copy.0.insert(searched.to_string(), middle);
			},
			Coordinate::Exact { x, y } => { }
		};
		copy
	}
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Coordinate {
	Exact {
		x: isize,
		y: isize,
	},
	Offsetted {
		x: isize,
		y: isize,
		from: String,
	},
	Between {
		first: String,
		second: String,
	}
}

impl Coordinate {
	fn parse(line: &str) -> (String, Self) {
		if let Some(data) = regex!(r"(?P<name>[A-Z]+) is at (?P<x>\d+),(?P<y>\d+)").captures(line) {
			(data["name"].to_string(), Self::Exact {
				x: data["x"].parse().unwrap(),
				y: data["y"].parse().unwrap(),
			})
		} else if let Some(data) = regex!(r"(?P<name>[A-Z]+) is (?P<x>[-+]\d+),(?P<y>[-+]\d+) from (?P<from>[A-Z]+)").captures(line) {
			(data["name"].to_string(), Self::Offsetted {
				x: data["x"].parse().unwrap(),
				y: data["y"].parse().unwrap(),
				from: data["from"].to_string(),
			})
		} else if let Some(data) = regex!(r"(?P<name>[A-Z]+) is between (?P<first>[A-Z]+) and (?P<second>[A-Z]+)").captures(line) {
			(data["name"].to_string(), Self::Between {
				first: data["first"].to_string(),
				second: data["second"].to_string(),
			})
		} else {
			unreachable!("data is dirty: {line}")
		}
	}
	fn xy(&self) -> Option<(&isize, &isize)> {
		match self {
			Self::Exact { x, y } => Some((x,y)),
			_ => None,
		}
	}
}

pub fn main(input: &str) -> (isize,isize) {
	let searched = "SHOVEL";
	let input = CoordinateMap::parse(input);
	dbg!(input.0.len());
	let usefull = input.filter_usefull(searched, &mut vec![]);
	dbg!(usefull.0.len());
	let solved = usefull.solve(searched);
	let solution = solved.0[searched].xy().unwrap();
	(*solution.0, *solution.1)
}
