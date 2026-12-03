use clap::Parser;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Error, Read};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let data = get_data(&args)?;

    let mut counts = HashMap::new();

    // put count each occurance
    for num in data.split("\n") {
        let i = match counts.get(num) {
            Some(count) => count + 1,
            None => 1,
        };
        _ = counts.insert(num, i);
    }

    // get sorted list
    let mut vec: Vec<_> = counts.iter().collect();
    vec.sort_by(|a, b| b.1.cmp(a.1));

    // aggregate top three
    let mut val: i64 = 1;
    for i in &vec[0..3] {
        let v: i64 = i.0.parse().unwrap();
        print!("\nmultiplying {} by {}", val, v);
        val = val * v
    }

    print!("\nanswer: {}", val);
    Ok(())
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;

    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}
