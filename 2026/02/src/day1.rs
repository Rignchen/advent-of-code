use std::ops::Sub;
use crate::{get_input, passthrough as dbg};

#[derive(Debug, Clone, Copy)]
pub enum Waypoint {
	Red    = 0,
	Orange = 1,
	Yellow = 2,
	Green  = 3,
	Blue   = 4,
	Violet = 5,
}
impl Waypoint {
	fn parse(c: char) -> Self {
		match c {
			'r' => Self::Red,
			'o' => Self::Orange,
			'y' => Self::Yellow,
			'g' => Self::Green,
			'b' => Self::Blue,
			'v' => Self::Violet,
			_ => unreachable!("Unknown waypoint {c:?}"),
		}
	}
	pub fn parse_vec(text: &str) -> Vec<Self> {
		text.trim().chars().map(Self::parse).collect()
	}
}
impl Sub for Waypoint {
	type Output = u8;
	fn sub(self, rhs: Self) -> Self::Output {
		let s = self as u8;
		let r = rhs as u8;
		((s + 6) - r - 1) % 6 + 1
	}
}

pub fn get_travel_distance(wp: Vec<Waypoint>) -> u64 {
	let mut total = 0_u64;
	let mut iter = wp.iter();
	let mut current = Waypoint::Red;
	while let Some(next) = iter.next() {
		total += (*next - current) as u64;
		current = *next;
	}
	total
}

pub fn main() -> u64 {
	let input = dbg!(Waypoint::parse_vec(&get_input()));
	get_travel_distance(input)
}

