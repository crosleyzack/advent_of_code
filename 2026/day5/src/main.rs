use anyhow::{Error, Result, anyhow};
use clap::Parser;
// use itertools::{Itertools, repeat_n};
use regex::{Regex, RegexSet};
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};
use std::time::Instant;

// Considering just the buttons on the Elves' fancy microwave,
// what is the sum of every number reachable in at most three button presses?

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let lines = get_data(&args)?;

    let start = Instant::now();
    for line in lines.trim().split("\n") {
        let commands = get_commands(line);
        // let set = possible_outputs(commands, 5)?;
        recusive_outs(&commands, 0)?;
        // let sum: i64 = set.iter().sum();
        let sum: i64 = SET.read().unwrap().iter().sum();
        println!("count {} in {:?}", sum, start.elapsed());
    }

    Ok(())
}

// fn possible_inputs(commands: Vec<&str>, p: usize) -> Vec<Vec<&str>> {
//     return repeat_n(commands, p).multi_cartesian_product().collect();
// }

// fn possible_outputs(commands: Vec<&str>, p: usize) -> Result<HashSet<i64>, Error> {
//     let mut nums = HashSet::new();
//     for perm in possible_inputs(commands, p) {
//         if let Ok(val) = process_commands(&perm) {
//             if val > 0 {
//                 nums.insert(val);
//             }
//         }
//     }
//     return Ok(nums);
// }

static SET: LazyLock<RwLock<HashSet<i64>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

fn recusive_outs(commands: &Vec<&str>, val: i64) -> Result<(), Error> {
    for command in commands {
        let out = process_command(command, &val)?;
        if out > 0 && out <= 9999 {
            if SET.write().unwrap().insert(out) {
                recusive_outs(&commands, out)?;
            }
        }
    }
    return Ok(());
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

// static CACHE: LazyLock<RwLock<HashMap<String, i64>>> =
//     LazyLock::new(|| RwLock::new(HashMap::new()));

// fn process_commands(commands: &[&str]) -> Result<i64, Error> {
//     let Some((tail, head)) = commands.split_last() else {
//         // empty
//         return Ok(0);
//     };
//     let key = make_key(&commands);
//     if let Some(value) = CACHE.read().unwrap().get(&key) {
//         // println!("cache hit {}", key);
//         return Ok(value.to_owned());
//     }
//     let head_total = process_commands(head)?;
//     if head_total == -1 {
//         return Err(anyhow!("invalid head"));
//     }
//     let mut result = process_command(tail, &head_total)?;
//     // if value is more than four digits at any point, bail
//     if result > 9999 {
//         result = -1
//     }
//     CACHE.write().unwrap().insert(key, result);
//     return Ok(result);
// }

// fn make_key(cmds: &[&str]) -> String {
//     return cmds.iter().join(",");
// }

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
