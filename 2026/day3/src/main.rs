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
    let data = get_data(&args)?;
    let grid = as_grid(data);
    println!("read square of size {} x {}", grid.width, grid.height);

    let mut squares: i32 = 0;
    for pt in grid.points_ordered.clone() {
        squares += count_aligned_squares(pt, &grid);
    }
    println!("found {} aligned squares", squares);

    squares = 0;
    for pt in grid.points_ordered.clone() {
        squares += count_rotated_squares(pt, &grid);
    }
    println!("found {} rotated squares", squares);

    Ok(())
}

fn count_aligned_squares(pt: Point, grid: &Grid) -> i32 {
    let mut count = 0;
    let max = grid.height - pt.1;
    for i in 1..max {
        let pt2 = (pt.0 + i, pt.1 + i);
        if aligned_square_exists(pt, pt2, grid) {
            // println!(
            //     "found square between ({},{}) and ({},{})",
            //     pt.0, pt.1, pt2.0, pt2.1
            // );
            count += 1;
        }
    }
    return count;
}

fn aligned_square_exists(pt1: Point, pt2: Point, grid: &Grid) -> bool {
    let square = Square {
        pt1: pt1,
        pt2: pt2,
        pt3: (pt1.0, pt2.1),
        pt4: (pt2.0, pt1.1),
    };
    return points_exist(square, grid);
}

struct Square {
    pt1: Point,
    pt2: Point,
    pt3: Point,
    pt4: Point,
}

fn points_exist(square: Square, grid: &Grid) -> bool {
    return grid.points.contains(&square.pt1)
        && grid.points.contains(&square.pt2)
        && grid.points.contains(&square.pt3)
        && grid.points.contains(&square.pt4);
}

fn count_rotated_squares(pt: Point, grid: &Grid) -> i32 {
    let mut count = 0;
    let max = grid.height - pt.1;
    for i in 1..max {
        for square in get_rotated_squares(pt, i) {
            if points_exist(square, grid) {
                println!("found square at ({},{}) size {}", pt.0, pt.1, i,);
                count += 1;
            }
        }
    }
    return count;
}

// .#...
// ....#
// .....
// #....
// ...#.

fn get_rotated_squares(pt1: Point, size: usize) -> Vec<Square> {
    let mut squares = Vec::new();
    for x_dist in 1..=size {
        let y_dist = size - x_dist;
        if y_dist > pt1.0 {
            continue;
        }
        let corner2 = (pt1.0 + x_dist, pt1.1 + y_dist);
        let corner3 = (corner2.0 - y_dist, corner2.1 + x_dist);
        let corner4 = (corner3.0 - x_dist, corner3.1 - y_dist);
        // println!(
        //     "candidate square: ({},{}) ({},{}) ({},{}) ({},{})",
        //     pt1.0, pt1.1, corner2.0, corner2.1, corner3.0, corner3.1, corner4.0, corner4.1,
        // );
        squares.push(Square {
            pt1: pt1,
            pt2: corner2,
            pt3: corner3,
            pt4: corner4,
        });
    }
    return squares;
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;

    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}

// column (x) & row (y)
type Point = (usize, usize);

struct Grid {
    height: usize,
    width: usize,
    points: HashSet<Point>,
    points_ordered: Vec<Point>,
}

fn as_grid(data: String) -> Grid {
    let lines: Vec<&str> = data.trim().split("\n").collect();
    let mut grid = Grid {
        height: lines.len(),
        width: lines.get(0).unwrap().len(),
        points: HashSet::new(),
        points_ordered: Vec::new(),
    };
    for line in lines.iter().enumerate() {
        for char in line.1.char_indices() {
            if char.1 == '#' {
                let pt = (char.0, line.0);
                grid.points.insert(pt);
                grid.points_ordered.push(pt);
            }
        }
    }
    return grid;
}
