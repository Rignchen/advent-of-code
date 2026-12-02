pub mod day1;
mod day2;

fn main() {
    dbg!(day1::main());
    dbg!(day2::main());
}

#[macro_export]
macro_rules! passthrough { ($a:expr) => { $a } }

/// Get the input from the requested file
pub fn get_input() -> String {
	let first = std::env::args().skip(1).next().expect("You should provide the input file");
	std::fs::read_to_string(first).unwrap()
}
