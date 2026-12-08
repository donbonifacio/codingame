use std::collections::HashSet;
use std::str::FromStr;

const MAX_NUMBER: i32 = 9999;

struct FancyMicrowave {
    number: i32,
}

impl FancyMicrowave {
    fn new() -> Self {
        FancyMicrowave { number: 0 }
    }

    fn run(&mut self, cmds: &[Cmd]) {
        for cmd in cmds {
            self.apply(cmd);
        }
    }

    fn apply(&mut self, cmd: &Cmd) {
        let next = match cmd {
            Cmd::Append(value) => self.number * 10 + value,
            Cmd::Multiply(value) => self.number * value,
            Cmd::Divide(value) => self.number / value,
            Cmd::Backspace => self.number / 10,
            Cmd::Oct => format!("{:o}", self.number).parse().unwrap(),
            Cmd::Replace(from, to) => self
                .number
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
        };

        if next <= MAX_NUMBER {
            self.number = next;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cmd {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

impl FromStr for Cmd {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("unknown command: {s:?}"))?;

        if digits == "oct" {
            Ok(Cmd::Oct)
        } else if digits == "bksp" {
            Ok(Cmd::Backspace)
        } else if let Some((from, to)) = digits.split_once("->") {
            Ok(Cmd::Replace(parse_number(from)?, parse_number(to)?))
        } else if let Some(rest) = digits.strip_prefix('*') {
            parse_number(rest).map(Cmd::Multiply)
        } else if let Some(rest) = digits.strip_prefix('/') {
            parse_number(rest).map(Cmd::Divide)
        } else {
            parse_number(digits).map(Cmd::Append)
        }
    }
}

fn parse_number(s: &str) -> Result<i32, String> {
    s.parse().map_err(|e| format!("invalid number {s:?}: {e}"))
}

fn parse_cmds(input: &str) -> Result<Vec<Cmd>, String> {
    input.split(' ').map(str::parse).collect()
}

fn solve(input: &str) -> Result<i32, String> {
    let mut microwave = FancyMicrowave::new();
    microwave.run(&parse_cmds(input)?);
    Ok(microwave.number)
}

fn combinations(input: &str) -> Result<i32, String> {
    let cmds = parse_cmds(input)?;
    let mut bag: Vec<Vec<Cmd>> = vec![vec![]];

    for _ in 0..3 {
        let extended: Vec<Vec<Cmd>> = bag
            .iter()
            .flat_map(|seq| {
                cmds.iter().map(move |&cmd| {
                    let mut next = seq.clone();
                    next.push(cmd);
                    next
                })
            })
            .collect();
        bag.extend(extended);
    }

    let numbers: HashSet<i32> = bag
        .iter()
        .map(|seq| {
            let mut microwave = FancyMicrowave::new();
            microwave.run(seq);
            microwave.number
        })
        .collect();

    Ok(numbers.iter().sum())
}

fn any_combinations(input: &str) -> Result<i32, String> {
    let cmds = parse_cmds(input)?;
    let mut numbers: HashSet<i32> = HashSet::from([0]);

    loop {
        let reached: Vec<i32> = numbers
            .iter()
            .flat_map(|&number| {
                cmds.iter().map(move |cmd| {
                    let mut microwave = FancyMicrowave { number };
                    microwave.apply(cmd);
                    microwave.number
                })
            })
            .filter(|number| !numbers.contains(number))
            .collect();

        if reached.is_empty() {
            break;
        }
        numbers.extend(reached);
    }

    Ok(numbers.iter().sum())
}

fn main() {
    println!("{:?}", solve("[2]"));
    println!("{:?}", combinations("[9]"));}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_append() {
        assert_eq!(parse_cmds("[2]"), Ok(vec![Cmd::Append(2)]));
    }

    #[test]
    fn parses_multiply() {
        assert_eq!(parse_cmds("[*2]"), Ok(vec![Cmd::Multiply(2)]));
    }

    #[test]
    fn parses_divide() {
        assert_eq!(parse_cmds("[/7]"), Ok(vec![Cmd::Divide(7)]));
    }

    #[test]
    fn parses_replace() {
        assert_eq!(parse_cmds("[1->8]"), Ok(vec![Cmd::Replace(1, 8)]));
    }

    #[test]
    fn parses_oct() {
        assert_eq!(parse_cmds("[oct]"), Ok(vec![Cmd::Oct]));
    }

    #[test]
    fn parses_backspace() {
        assert_eq!(parse_cmds("[bksp]"), Ok(vec![Cmd::Backspace]));
    }

    #[test]
    fn solves_programs() {
        assert_eq!(solve("[2] [*10]"), Ok(20));
        assert_eq!(solve("[*2]"), Ok(0));
        assert_eq!(solve("[1] [2] [3] [*11]"), Ok(1353));
        assert_eq!(solve("[1] [1] [8] [/7]"), Ok(16));
        assert_eq!(solve("[1] [0] [1] [1->8]"), Ok(808));
        assert_eq!(solve("[1] [2] [3] [oct]"), Ok(173));
        assert_eq!(solve("[1] [2] [3] [oct] [oct]"), Ok(255));
        assert_eq!(solve("[2] [6] [bksp]"), Ok(2));
        assert_eq!(solve("[2] [6] [bksp] [bksp]"), Ok(0));
        assert_eq!(solve("[2] [6] [bksp] [bksp] [bksp]"), Ok(0));
    }

    #[test]
    fn combines_single_command() {
        // distinct numbers: 0, 9, 99, 999
        assert_eq!(combinations("[9]"), Ok(1107));
    }

    #[test]
    fn combines_all_commands() {
        assert_eq!(
            combinations("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            Ok(4268)
        );
        assert_eq!(
            combinations("[*9] [0->3] [/3] [*5] [5] [oct] [1->9] [9] [bksp]"),
            Ok(19872)
        );
    }

    #[test]
    fn any_combinations_all_commands() {
        assert_eq!(
            any_combinations("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            Ok(35332647)
        );
        assert_eq!(
            any_combinations("[*9] [0->3] [/3] [*5] [5] [oct] [1->9] [9] [bksp]"),
            Ok(38115539)
        );
    }

    #[test]
    fn ignores_commands_that_exceed_four_digits() {
        assert_eq!(solve("[9] [9] [9] [9] [*2]"), Ok(9999));
        assert_eq!(solve("[9] [9] [9] [9] [5]"), Ok(9999));
    }

    #[test]
    fn runs_single_append() {
        let mut microwave = FancyMicrowave::new();
        microwave.run(&parse_cmds("[2]").unwrap());
        assert_eq!(microwave.number, 2);
    }

    #[test]
    fn runs_multiple_appends() {
        let mut microwave = FancyMicrowave::new();
        microwave.run(&parse_cmds("[1] [2] [3]").unwrap());
        assert_eq!(microwave.number, 123);
    }
}
