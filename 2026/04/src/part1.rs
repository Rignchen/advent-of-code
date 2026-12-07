use std::collections::HashSet;
use crate::{get_input, passthrough as dbg};

#[derive(Debug, Clone)]
pub struct BarCode(Vec<Color>, Option<String>);
impl BarCode {
	pub fn parse(code: &str) -> Self {
		let split = code.split_once(' ').map_or((code, None),|(cd, cm)| (cd, Some(cm.to_string())));
		let puzzle = split.0.chars().map(Color::parse).collect();
		Self(puzzle, split.1)
	}
	fn parse_vec(text: &str) -> Vec<Self> {
		text.lines().map(Self::parse).collect()
	}
	pub fn pattern_period(&self) -> usize {
		/*
		 * We find the size of the period as the first one without conflict
		 * There is a conflict when the size of the period is a dividor of (index(a) - index(b)) and color(a) != color(b)
		 *
		 * We start by finding all the colors that aren't `Any` (with their index)
		 * if there is none then the period has a size of 1 (`Any`)
		 * then we get all the positions where the colors are not the same
		 * we then take the difference between them
		 * we get all the dividor of these numbers
		 * finally we take the first number that isn't one of these
		 */
		let all_defined = self.0.iter().enumerate().filter(|(a, c)| c.get_color() != None);
		if all_defined.clone().collect::<Vec<_>>().len() == 0 { return 1; }
		// get the index(a) - index(b) when color(a) != color(b)
		let conflicts = dbg!(all_defined.clone().flat_map(|(i1, c1)| all_defined.clone().filter(move |(_, c2)| c1 != *c2).map(move |(i2,_)| i1.abs_diff(i2))).collect::<HashSet<_>>());
		// list of conflicting numbers and their divisors
		let conflicts_divisor = dbg!(conflicts.iter().flat_map(|c| (1..=*c).filter(move |i| c % i == 0)).collect::<HashSet<_>>());
		(1_usize..).find(move |p| !conflicts_divisor.contains(p)).unwrap()
	}
	fn pattern(&self) -> Vec<Color> {
		let period = self.pattern_period();
		let mut pattern = vec![Color::Any].repeat(period);
		for (idx, color) in self.0.iter().enumerate() {
			if let Some(color) = color.get_color() {
				let slot = &mut pattern[idx % period];
				if color == *slot {}
				else if *slot == Color::Any {
					*slot = color;
				} else {
					unreachable!()
				}
			}
		}
		pattern
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
	Any,
}
impl Color {
	fn parse(c: char) -> Self {
		match c {
			'r' => Self::Red,
			'o' => Self::Orange,
			'y' => Self::Yellow,
			'g' => Self::Green,
			'b' => Self::Blue,
			'v' => Self::Violet,
			'?' => Self::Any,
			_ => unreachable!("Unknown waypoint {c:?}"),
		}
	}
	fn get_color(&self) -> Option<Self> {
		match self {
			Self::Any => None,
			c => Some(*c),
		}
	}
}

pub fn main() -> u64 {
	let input = dbg!(BarCode::parse_vec(&get_input()));
	input.iter().map(|code| code.pattern_period()).reduce(|a, b| a + b).unwrap() as u64
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
	use super::*;
	use super::Color::*;

	fn check(bar_code: &str, solution: Vec<Color>) {
		let code = BarCode::parse(bar_code);
		let pattern = code.pattern();
		assert_eq!(pattern, solution);
	}

	#[test]
	fn rgbrgbrgbr() {
		check("rgbrgbrgbr rgb", vec![Red, Green, Blue]);
	}

	#[test]
	fn _rv() {
		check("?rv vr", vec![Violet, Red]);
	}

	#[test]
	fn __bg_v__() {
		check("??bg?v?? ?vbg", vec![Any, Violet, Blue, Green]);
	}

	#[test]
	fn __b_____() {
		check("??b????? b", vec![Blue]);
	}

	#[test]
	fn ___() {
		check("??? ?", vec![Any]);
	}

	#[test]
	fn o__v___y() {
		check("o??v???y o?yv?", vec![Orange, Any, Yellow, Violet, Any]);
	}

	#[test]
	fn r_rbrgrb() {
		check("r?rbrgrb rgrb", vec![Red, Green, Red, Blue]);
	}
}

mod failed_attempts {
	use super::*;

	impl BarCode {
		fn _pattern(&self) -> Vec<Color> {
			let initial_pattern = self.pattern_with_optional_any();
			self.remove_optional_any(initial_pattern)
		}

		fn pattern_with_optional_any(&self) -> Vec<Color> {
			let start = self.0.iter().position(|x| x.get_color().is_some());
			if start == None {
				let out = vec![Color::Any];
				eprintln!("{:?} -> {:?}", self.0, out);
				return out;
			};
			let start = start.unwrap();
			let end = self.0.len() - self.0.iter().rev().position(|x| x.get_color().is_some()).unwrap();
			let pattern_max = &self.0[start..end];
			let mut out = vec![pattern_max[0]];
			let mut i = 0;
			while i < pattern_max.len() {
				//pause();
				let compare_with = pattern_max.iter().skip(i);
				let common = compare_with.clone().zip(out.clone());
				//println!("i: {i}, out: {out:?}, pattern_max: {pattern_max:?}, compare_with: {:?}, common: {:?}", compare_with.clone().collect::<Vec<_>>(), common.clone().collect::<Vec<_>>());
				let first_diff = common.clone().position(|(a,b)| *a != b && *a != Color::Any && b != Color::Any);
				if first_diff == None {
					//println!("TOTO");
					i += common.len();
					continue;
				};
				let to_add = /*first_diff.unwrap() + */ 1;
				out = pattern_max[0..(out.len()+1)].into();
				i = out.len();
				//i += to_add;
				//println!("TATA: first_diff: {}, i: {i}, out: {out:?}, again: {}", first_diff.unwrap(), i < pattern_max.len());
				//out = [out.repeat(j), compare_with.clone().take(to_add).map(|c| *c).collect::<Vec<_>>()].concat();
			}
			pivot(&mut out, start);
			eprintln!("{:?} -> {:?}, ({})", self.0, out, self.clone().1.unwrap_or_default());
			out
		}

		fn remove_optional_any(&self, initial_pattern: Vec<Color>) -> Vec<Color> {
			if (!initial_pattern.contains(&Color::Any)) {
				return initial_pattern;
			}
			let mut out = initial_pattern.clone();
			let mut i = 0;
			let mut j = 0;
			'main: while i < self.0.len() {
				let compare_with = self.0.iter().skip(i);
				let common = compare_with.clone().zip(out.clone());
				i += common.len();
				let mut k = 0;
				for (initial, pattern) in common {
					if *initial != pattern && *initial != Color::Any {
						if pattern == Color::Any {
							// change color in pattern
							out[k] = *initial;
							//println!("k:{k} out:{out:?}");
						} else {
							out = [initial_pattern.clone().repeat(j - 1), out].concat();
							//println!("j:{j} out:{out:?}");
							i = 0;
							j = 0;
							continue 'main;
						}
					}
					k += 1;
				}
				j += 1;
			}
			eprintln!("-> {out:?}");
			out
		}
	}

	fn pivot<T>(vec: &mut Vec<T>, amount: usize) {
		for _ in 0..amount {
			let last = vec.pop().unwrap();
			vec.insert(0, last);
		}
	}
}
