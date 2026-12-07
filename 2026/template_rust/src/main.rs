#[allow(unused)]
pub mod part1;
#[allow(unused)]
mod part2;

pub type AnyResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> AnyResult<()> {
	let first = std::env::args().skip(1).next().ok_or("You should provide the input file")?;
	let input = std::fs::read_to_string(first)?;
    dbg!(part1::main(&input));
    dbg!(part2::main(&input));
	Ok(())
}

#[macro_export]
macro_rules! passthrough { ($a:expr) => { $a } }

/// Wait for user input to continue code execution
pub fn pause() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
}
