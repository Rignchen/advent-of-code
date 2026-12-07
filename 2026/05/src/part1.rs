use crate::{*, passthrough as dbg};
use std::collections::HashMap;
use regex::regex;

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
	fn parse_lines(text: &str) -> HashMap<String, Self> {
		text.lines().map(Self::parse).collect()
	}
	fn filter_usefull(map: &HashMap<String, Self>, searched: &str, found: &mut Vec<String>) -> HashMap<String, Self> {
		if found.contains(&searched.to_string()) {
			return HashMap::new();
		}
		let searched_coord = map[searched].clone();
		found.push(searched.to_string());
		let mut out = HashMap::from([(searched.to_string(), searched_coord.clone())]);
		match searched_coord {
			Self::Offsetted { from, .. } => {
				out.extend(Self::filter_usefull(map, &from, found));
			},
			Self::Between { first, second, .. } => {
				out.extend(Self::filter_usefull(map, &first, found));
				out.extend(Self::filter_usefull(map, &second, found));
			},
			_ => {}
		}
		out
	}
}

pub fn main(input: &str) -> u64 {
	let input = Coordinate::parse_lines(input);
	dbg!(input.len());
	let usefull = Coordinate::filter_usefull(&input, "SHOVEL", &mut vec![]);
	dbg!(usefull.len());
	0
}
