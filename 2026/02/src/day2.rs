use crate::{get_input, passthrough as dbg, day1::*};

pub fn main() -> u64 {
	let mut input = dbg!(Waypoint::parse_vec(&get_input()));
	input.sort_by(|a, b| {
		((*a as u8 + 5) % 6).cmp(&((*b as u8 + 5) % 6))
	});
	input.reverse();
	dbg!(&input);
	get_travel_distance(input)
}
