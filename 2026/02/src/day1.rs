use std::ops::Sub;
use crate::get_input;

#[derive(Debug, Clone, Copy)]
enum Waypoint {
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
	fn parse_vec(text: &str) -> Vec<Self> {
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

pub fn main() -> u64 {
	let mut total = 0_u64;
	let input = dbg!(Waypoint::parse_vec(&get_input()));
	let mut input_iter = input.iter();
	let mut current = Waypoint::Red;
	while let Some(next) = input_iter.next() {
		total += (*next - current) as u64;
		current = *next;
	}
	total
}

