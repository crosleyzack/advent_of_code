use anyhow::{Error, Result, anyhow};
use clap::Parser;
use itertools::Itertools;
use regex::{Regex, RegexSet};
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::LazyLock;

// Considering just the buttons on the Elves' fancy microwave, what is the sum of every number reachable in at most three button presses?

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let lines = get_data(&args)?;

    let mut nums = HashSet::new();
    for line in lines.trim().split("\n") {
        let commands = get_commands(line);
        for perm in commands
            .into_iter()
            .array_combinations_with_replacement::<3>()
        {
            let val = process_commands(&perm.to_vec())?;
            println!("val for {:?} is {:?}", perm, val);
            nums.insert(val);
        }
    }

    let total: i64 = nums.iter().sum();
    println!("count = {}", total);
    Ok(())
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}

fn get_commands(line: &str) -> Vec<&str> {
    let re = Regex::new(r"\[([a-z0-9\-\*>/]+)\]").unwrap();
    return re
        .captures_iter(line)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str()))
        .collect();
}

fn process_commands(commands: &Vec<&str>) -> Result<i64> {
    let mut i = 0;
    for command in commands {
        i = process_command(command, &i)?;
    }
    return Ok(i);
}

const PATTERNS: &[&str] = &[
    r"^oct$",
    r"^bksp$",
    r"^(\d+)$",
    r"^\*(\d+)$",
    r"^/(\d+)$",
    r"^(\d+)->(\d+)$",
];
static COMMANDS: LazyLock<RegexSet> = LazyLock::new(|| RegexSet::new(PATTERNS).unwrap());

fn process_command(command: &str, input: &i64) -> Result<i64> {
    // Match on the first pattern index that matched
    match COMMANDS.matches(command).into_iter().next() {
        Some(0) => Ok(format!("{:o}", input).parse::<i64>()?), // to octal
        Some(1) => Ok(input / 10),                             // remove last digit
        Some(2) => Ok(input * 10_i64.pow(command.len() as u32) + command.parse::<i64>()?), // append N digits to end
        Some(3) => Ok(input * command[1..].parse::<i64>()?), // multiply
        Some(4) => Ok(input / command[1..].parse::<i64>()?), // divide
        Some(5) => {
            // pull strings out of capture group, replace in string and convert back to int
            if let Some(caps) = Regex::new(PATTERNS[5]).unwrap().captures(command) {
                return Ok(input
                    .to_string()
                    .replace(&caps[1], &caps[2])
                    .parse::<i64>()?);
            };
            panic!("invalid pattern - this should never happen!");
        }
        _ => Err(anyhow!("No match for command {:?}", command)),
    }
}

#[cfg(test)]
mod tests {
    use super::*; // Brings parent functions into scope

    #[test]
    fn test_oct() {
        assert_eq!(process_command("oct", &123).unwrap(), 173);
        assert_eq!(process_command("oct", &173).unwrap(), 255);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(process_command("bksp", &123).unwrap(), 12);
        assert_eq!(process_command("bksp", &999).unwrap(), 99);
    }

    #[test]
    fn test_append() {
        assert_eq!(process_command("4", &123).unwrap(), 1234);
        assert_eq!(process_command("200", &999).unwrap(), 999200);
    }

    #[test]
    fn test_mult() {
        assert_eq!(process_command("*4", &2).unwrap(), 8);
        assert_eq!(process_command("*12", &12).unwrap(), 144);
    }

    #[test]
    fn test_div() {
        assert_eq!(process_command("/4", &8).unwrap(), 2);
        assert_eq!(process_command("/12", &144).unwrap(), 12);
    }

    #[test]
    fn test_replace() {
        assert_eq!(process_command("1->9", &10).unwrap(), 90);
        assert_eq!(process_command("8->2", &808).unwrap(), 202);
    }

    #[test]
    fn test_process_commands() {
        assert_eq!(process_commands(&vec!["90", "bksp", "9->1"]).unwrap(), 1);
        assert_eq!(process_commands(&vec!["9", "*2", "/3"]).unwrap(), 6);
        assert_eq!(
            process_commands(&vec![
                "*6", "4", "oct", "7", "bksp", "*9", "1->9", "/2", "0->9"
            ])
            .unwrap(),
            18
        );
    }

    #[test]
    fn test_get_commands() {
        assert_eq!(
            get_commands("[*6] [4] [oct] [7]"),
            vec!["*6", "4", "oct", "7"]
        );
        assert_eq!(
            get_commands("[bksp] [*9] [1->9] [/2] [0->9]"),
            vec!["bksp", "*9", "1->9", "/2", "0->9"]
        );
    }
}
