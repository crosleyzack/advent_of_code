use anyhow::{Error, Result, anyhow};
use clap::Parser;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv

const FULL_CYCLE: i32 = 6;

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let mut chars: Vec<char> = get_data(&args)?.trim().chars().collect();
    // always start at r
    chars.insert(0, 'r');

    let dist = path_distance(&chars)?;

    println!("total distance = {}", dist);

    let max = max_distance(&chars)?;

    println!("max distance = {}", max);

    Ok(())
}

fn path_distance(chars: &Vec<char>) -> Result<i32> {
    let mut dist: i32 = 0;
    for pair in chars.windows(2) {
        let d = distance(pair[0], pair[1])?;
        println!("dist between {} and {} = {}", pair[0], pair[1], d);
        dist = dist + d
    }
    return Ok(dist);
}

fn distance(c: char, d: char) -> Result<i32, Error> {
    let cv = get_val(c)?;
    let dv = get_val(d)?;
    if cv < dv {
        // just distance from c to d
        return Ok(dv - cv);
    } else if dv < cv {
        // move from c to end, then to d
        return Ok((FULL_CYCLE - cv) + dv);
    } else {
        // equal, move exactly one rotation
        return Ok(FULL_CYCLE);
    }
}

fn get_val(c: char) -> Result<i32, Error> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(anyhow!("invalid input")),
    }
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;

    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}

fn max_distance(chars: &Vec<char>) -> Result<i32> {
    let counts = count_chars(chars);
    let path = max_path(counts)?;
    path_distance(&path)
}

fn max_path(counts: HashMap<char, i32>) -> Result<Vec<char>> {
    let mut vec = Vec::new();
    for c in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = match counts.get(&c) {
            Some(i) => *i as usize,
            None => 0,
        };
        vec.extend(std::iter::repeat_n(c, count));
    }
    Ok(vec)
}

fn count_chars(chars: &Vec<char>) -> HashMap<char, i32> {
    let mut map = HashMap::new();

    for char in chars {
        let count = match map.get(char) {
            Some(val) => val + 1,
            None => 1,
        };
        _ = map.insert(*char, count);
    }

    return map;
}
