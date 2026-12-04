const ANY_COL: char = '?';

// Part 1
fn shortest_inst_seq(seq: &String) -> String {
    let mut seen_cols = std::collections::HashSet::new();
    for c in seq.chars() {
        if c != ANY_COL {
            seen_cols.insert(c);
        }
    }

    for mask_len in std::cmp::max(1, seen_cols.len())..seq.len() {
        let mut mask: Vec<char> = seq.chars().take(mask_len).collect();
        let mut incompat = false;
        for (s_idx, c) in seq.chars().enumerate() {
            if c != ANY_COL {
                let mask_c_idx = s_idx % mask_len;
                if mask[mask_c_idx] != ANY_COL {
                    if mask[mask_c_idx] != c {
                        incompat = true;
                        break;
                    }
                } else {
                    mask[mask_c_idx] = c;
                }
            }
        }

        if !incompat {
            return mask.into_iter().collect();
        }
    }
    seq.to_string()
}

fn count_total_insts(data_raw: String) -> usize {
    let data: Vec<String> = data_raw.lines().map(String::from).collect();
    data.iter().map(|s| shortest_inst_seq(s).len()).sum()
}

// Part 2
fn count_longest(mut data_raw: String) -> usize {
    data_raw.retain(|c| !c.is_whitespace());
    shortest_inst_seq(&data_raw).len()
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

    let p1 = count_total_insts(data.clone());
    let p2 = count_longest(data);
    println!("pART 1 {p1} PART 2 {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_substring(s: &String, ss: &String) -> bool {
        let ss_rep = ss.repeat(s.len() / ss.len() + 1);
        let it = s.chars().zip(ss_rep.chars());
        for (s_chr, ss_chr) in it {
            if s_chr != ss_chr && (s_chr != ANY_COL && ss_chr != ANY_COL) {
                return false;
            }
        }
        true
    }

    #[test]
    fn test_p1_substr() {
        let tests = vec![
            ("rgbrgbrgb", "rgb", true),
            ("rgbrgbrgbr", "rgb", true),
            ("vrv", "vr", true),
            ("v", "v", true),
            //("bbb", "bbbb", false),
            ("vyobvyob", "vyob", true),
        ];
        for t in tests {
            println!("TEST SUBSTR {} OF {}", t.1, t.0);
            assert_eq!(check_substring(&t.0.to_string(), &t.1.to_string()), t.2);
        }
    }

    #[test]
    fn test_p1() {
        let inputs = vec![
            ("rgbrgbrgb", "rgb"),
            ("?rv", "vr"),
            ("o??v???y", "ovyvo"),
            ("??bg?v??", "bvbg"),
            ("??b?????", "b"),
            ("???", "r"),
        ];
        let mut res = 0;
        for i in inputs {
            println!("TEST {}", i.0);
            let s = shortest_inst_seq(&i.0.to_string());
            assert_eq!(check_substring(&s, &i.1.to_string()), true);
            res += s.len();
        }
        assert_eq!(res, 16);
    }

    #[test]
    fn test_p2() {
        let ts = vec![
            ("./inputs/p2_ex1", 16)];
        for t in ts {
            let data = parse_input(t.0.to_string());
            assert_eq!(count_longest(data), t.1);
        }
    }
}
