use std::collections::HashSet;

const MAX_DEPTH: u32 = 3;
const MAX_LENGTH: u32 = 10_u32.pow(4);

#[derive(Debug)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Repl(u32, u32),
    Oct,
    Bksp,
}

fn add_op(val: u32, op: &Button) -> u32 {
    let new_val = match op {
        Button::Append(x) => val * 10 + x,
        Button::Mul(x) => val * x,
        Button::Div(x) => val / x,
        Button::Repl(x, y) => val
            .to_string()
            .replace(&x.to_string(), &y.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{:o}", val).parse().unwrap(),
        Button::Bksp => val / 10,
    };
    if new_val >= MAX_LENGTH {
        return val;
    }
    new_val
}

// Old Part 1 solution
/*
fn apply_all_ops(val: u32, res: &mut HashSet<u32>, depth: u32, ops: &Vec<Button>) {
    if depth > MAX_DEPTH {
        return;
    }

    for op in ops {
        let new_val = add_op(val, op);
        println!("DEPTH {depth} == APPLY {op:?} TO {val} == GET {new_val}");
        res.insert(new_val);
        apply_all_ops(new_val, res, depth + 1, ops);
    }
}
*/

fn parse_data(data_raw: String) -> Vec<Button> {
    let data = data_raw.split(' ');
    let mut buttons = Vec::new();
    for d in data {
        let d = d.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        buttons.push(match d {
            "bksp" => Button::Bksp,
            "oct" => Button::Oct,
            d if d.starts_with("*") => Button::Mul(d.strip_prefix('*').unwrap().parse().unwrap()),
            d if d.starts_with("/") => Button::Div(d.strip_prefix('/').unwrap().parse().unwrap()),
            d if d.contains("->") => {
                let args: Vec<u32> = d
                    .split("->")
                    .map(str::parse)
                    .map(std::result::Result::unwrap)
                    .collect();
                Button::Repl(args[0], args[1])
            }
            _ => Button::Append(d.parse().unwrap()),
        });
    }
    buttons
}

fn get_opts(data: String) -> (HashSet<u32>, HashSet<u32>) {
    let buttons = parse_data(data);
    let mut p1_res = HashSet::new();
    let mut vals = Vec::new();
    p1_res.insert(0 as u32);

    // Init with appends
    for b in &buttons {
        if let Button::Append(val) = b {
            vals.push(val);
            p1_res.insert(*val);
        } else if let Button::Repl(0, val) = b {
            vals.push(val);
            p1_res.insert(*val);
        }
    }

    let mut p2_res = p1_res.clone();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut to_proc: Vec<u32> = p1_res.clone().into_iter().collect();
    let mut next_proc: Vec<u32> = Vec::new();
    let mut depth = 2;

    loop {
        let Some(next_val) = to_proc.pop() else {
            if next_proc.is_empty() {
                break;
            }

            std::mem::swap(&mut to_proc, &mut next_proc);
            depth += 1;
            continue;
        };

        if seen.contains(&next_val) {
            continue;
        }

        seen.insert(next_val);
        for op in &buttons {
            let new_val = add_op(next_val, &op);
            next_proc.push(new_val);

            if depth <= MAX_DEPTH {
                p1_res.insert(new_val);
            }

            if new_val < MAX_LENGTH {
                p2_res.insert(new_val);
            }
        }
    }

    (p1_res, p2_res)
}

// Utilities
fn parse_input(file_name: String) -> String {
    std::fs::read_to_string(&file_name)
        .unwrap_or_else(|err| {
            eprintln!("Error parsing file {file_name} : {err}");
            std::process::exit(1);
        })
        .trim_end()
        .to_string()
}

fn main() {
    let input_file = match std::env::args().nth(1) {
        Some(s) => s,
        _ => "./inputs/input".to_string(),
    };
    let data = parse_input(input_file);
    let (p1, p2) = get_opts(data);
    println!(
        "PART 1 {} -- PART 2 {}",
        p1.iter().sum::<u32>(),
        p2.iter().sum::<u32>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let ex1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let (opts, _) = get_opts(ex1.to_string());
        assert_eq!(opts.len(), 22);
        assert_eq!(opts.iter().sum::<u32>(), 4268);
    }

    #[test]
    fn test_p2() {
        let ex2 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let (_, opts) = get_opts(ex2.to_string());
        println!("{opts:?}");
        assert_eq!(opts.iter().sum::<u32>(), 35332647);
    }

    #[test]
    fn test_p2_simple() {
        let ex2 = "[1] [bksp]";
        let (_, opts) = get_opts(ex2.to_string());
        println!("{opts:?}");
        assert_eq!(opts.iter().sum::<u32>(), 1234);
    }
}
