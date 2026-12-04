use anyhow::{Error, Result};
use clap::Parser;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let barcodes = get_data(&args)?;

    let mut count = 0;
    for barcode in barcodes.trim().split("\n") {
        count += shortest_repeated_code(barcode);
    }

    println!("count = {}", count);

    Ok(())
}

// ?rv -> 2, o??v???y -> 5
fn shortest_repeated_code(barcode: &str) -> usize {
    println!("calculating shortest repeating for {}", barcode);
    for i in 1..barcode.len() {
        let chunks: Vec<&str> = barcode
            .as_bytes()
            .chunks(i)
            .map(|chunk| std::str::from_utf8(chunk).unwrap())
            .collect();
        println!("checking chunks {}", chunks.join(","));
        if compatible_strings(chunks, i) {
            println!("shortest repeating char for {} = {}", barcode, i);
            return i;
        }
    }

    println!(
        "shortest repeating char for {} = {}",
        barcode,
        barcode.len()
    );
    return barcode.len();
}

fn compatible_strings(strings: Vec<&str>, size: usize) -> bool {
    for i in 0..size {
        let chars: Vec<char> = strings.iter().map(|s| s.chars().nth(i)).flatten().collect();
        if !compatible_chars(chars) {
            return false;
        }
    }
    return true;
}

fn compatible_chars(chars: Vec<char>) -> bool {
    let mut set = HashSet::new();
    for c in &chars {
        set.insert(c);
    }
    if set.len() == 1 || (set.len() == 2 && set.contains(&'?')) {
        return true;
    }
    return false;
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;

    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}
