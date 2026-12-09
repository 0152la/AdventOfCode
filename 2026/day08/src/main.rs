#[derive(Debug)]
struct PassProps {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_props(data: &str) -> PassProps {
    let seed_str = "Seed:";
    let pass_start_str = "Password start:";
    let pass_len_str = "Password length:";

    let mut data_lines = data.lines();
    let mut parse_line = |pref| {
        data_lines
            .next()
            .unwrap()
            .strip_prefix(pref)
            .unwrap()
            .trim()
    };
    PassProps {
        seed: parse_line(seed_str).to_string(),
        start: parse_line(pass_start_str).parse().unwrap(),
        length: parse_line(pass_len_str).parse().unwrap(),
    }
}

// Part 1
fn gen_pass(props: PassProps) -> String {
    let mut count = 0;
    let mut pass = props.seed;
    let needed = props.start + props.length;

    while pass.len() < needed {
        let new_substr = &pass[count..(count * 2 + 1)];
        pass.push_str(&new_substr.chars().rev().collect::<String>());
        count += 1;
    }

    pass[(props.start - 1)..(props.start - 1 + props.length)].to_string()
}

fn get_password(data: &str) -> String {
    let props = parse_props(&data);
    gen_pass(props)
}

// Part 2
fn gen_pass_smart(props: PassProps) -> String {
    let needed = props.start + props.length;
    let steps_needed = {
        let mut i = 1;
        let mut got = props.seed.len();
        while got < needed {
            got += i;
            i += 1;
        }
        println!("NEEDED {needed} GOT {got} I {i}");
        i
    };
    "42".to_string()

}
fn get_password_smart(data: &str) -> String {
    gen_pass_smart(parse_props(&data))
}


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
    //let p1 = get_password(&data);
    //println!("PART 1 {p1}");
    let p2 = get_password_smart(&data);
    println!("PART 2 {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let ex = "./inputs/example".to_string();
        let data = parse_input(ex);
        assert_eq!(get_password(&data), "dceacbed");
    }

    #[test]
    fn test_p2() {}
}
