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
}

pub fn main(input: &str) -> u64 {
	let input = CoordinateMap::parse(input);
	dbg!(input.0.len());
	let usefull = input.filter_usefull("SHOVEL", &mut vec![]);
	dbg!(usefull.0.len());
	0
}
