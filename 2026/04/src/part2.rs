use crate::{get_input, passthrough as dbg, part1::*};

fn parse_single_barcode(text: &str) -> BarCode {
	BarCode::parse(&text.replace('\n', ""))
}

pub fn main() -> u64 {
	let input = dbg!(parse_single_barcode(&get_input()));
	input.pattern_period() as u64
}
