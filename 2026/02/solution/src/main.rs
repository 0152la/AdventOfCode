use std::env;
use std::fs;
use std::process;

use intmap;

#[derive(PartialEq, Eq, PartialOrd, Ord, Copy, Clone, Debug)]
enum Colour {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Colour {
    pub fn prev_col(self) -> Colour {
        match self {
            Colour::R => Colour::V,
            Colour::O => Colour::Y,
            Colour::Y => Colour::O,
            Colour::G => Colour::Y,
            Colour::B => Colour::G,
            Colour::V => Colour::B,
        }
    }
}

impl intmap::IntKey for Colour {
    type Int = u32;
    const PRIME: Self::Int = u32::PRIME;

    fn into_int(self) -> Self::Int {
        self as u32
    }
}

fn get_col_count() -> u32 {
    (Colour::V as u32) + 1
}

fn next_step(curr: Colour, next: Colour) -> u32 {
    let res = (((next as u32) + get_col_count()) - (curr as u32)) % get_col_count();
    res
}

fn next_longest(data: &intmap::IntMap<Colour, u32>, curr: Colour) -> Colour {
    let mut next_check = curr.prev_col();
    while !data.contains_key(next_check) {
        next_check = next_check.prev_col();
        if next_check == curr {
            panic!("Woah");
        }
    }
    next_check
}

fn convert(in_char: char) -> Colour {
    match in_char {
        'r' => Colour::R,
        'o' => Colour::O,
        'y' => Colour::Y,
        'g' => Colour::G,
        'b' => Colour::B,
        'v' => Colour::V,
        _ => panic!("Tried to parse {in_char} colour!"),
    }
}

// Part 1
fn count_steps(pattern: String) -> u32 {
    let mut curr_col = Colour::R;
    let mut steps = 0;
    for c in pattern.chars() {
        let c_col = convert(c);
        if c_col == curr_col {
            steps += get_col_count();
        } else {
            steps += next_step(curr_col, c_col);
            curr_col = c_col;
        }
    }
    steps
}

// Part 2
fn rearrange_program(pattern: String) -> u32 {
    let mut counter: intmap::IntMap<Colour, u32> = intmap::IntMap::new();
    let mut steps = 0;
    let mut curr_col = Colour::R;

    for c in pattern.chars() {
        let e = counter.entry(convert(c)).or_insert(0);
        *e += 1;
    }

    while !counter.is_empty() {
        if counter.contains_key(curr_col) {
            steps += get_col_count()
                * counter
                    .get(curr_col)
                    .expect("Didn't find count for {curr_col}!");
        }
        counter.remove(curr_col);
        if counter.is_empty() {
            break;
        }
        let next_col = next_longest(&counter, curr_col);
        steps += next_step(curr_col, next_col);
        curr_col = next_col;
        *(counter.get_mut(curr_col).expect("Never here")) -= 1;
    }
    steps
}

fn parse_input(file_name: String) -> String {
    fs::read_to_string(&file_name)
        .unwrap_or_else(|err| {
            eprintln!("Error parsing file {file_name} : {err}");
            process::exit(1);
        })
        .trim_end()
        .to_string()
}

fn main() {
    let input_file = match env::args().nth(1) {
        Some(s) => s,
        _ => "./inputs/input".to_string(),
    };
    let data = parse_input(input_file);
    let res = count_steps(data.clone());
    println!("PART 1 {res}");

    let res2 = rearrange_program(data);
    println!("PART 2 {res2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        assert_eq!(count_steps("obbvb".to_string()), 16);
        assert_eq!(count_steps("roygbv".to_string()), 11);
        assert_eq!(count_steps("vbgyor".to_string()), 30);
        assert_eq!(count_steps("vvvvvv".to_string()), 35);
    }

    #[test]
    fn test_p2() {
        assert_eq!(rearrange_program("rybryb".to_string()), 32);
        assert_eq!(rearrange_program("vrvbvg".to_string()), 33);
        assert_eq!(rearrange_program("groovyyoyo".to_string()), 55);
        assert_eq!(rearrange_program("roygbvroygbvroygbv".to_string()), 103);
    }
}
