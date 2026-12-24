use anyhow::{Error, Result, anyhow};
use clap::Parser;
use std::collections::{HashMap, HashSet, VecDeque};
use std::convert::TryInto;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::LazyLock;

// Considering just the buttons on the Elves' fancy microwave,
// what is the sum of every number reachable in at most three button presses?

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
}

// The light with ID 1 goes at coordinates 47,30.
// The light with ID 2 goes at coordinates 29,59.
// The light with ID 3 goes at coordinates 56,35.
static LOC_MAP: LazyLock<HashMap<i32, [i32; 2]>> =
    LazyLock::new(|| HashMap::from([(1, [47, 30]), (2, [29, 59]), (3, [56, 35])]));

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let graph = to_graph(&get_data(&args)?)?;
    let corners = get_corners_nums(&graph);
    let mut dists = dists_from(&graph, &corners)?;
    let center = get_center(&graph, &corners, &dists)?;

    println!("center = {}", center);

    // add distances from known base locations to dists map
    let bases = LOC_MAP.keys().copied().collect::<Vec<_>>();
    let base_dists = dists_from(&graph, &bases)?;
    dists.extend(base_dists);

    // locate corners
    // let corner_coords = get_corner_coords(&graph)?;
    // println!("corner coords = {:?}", corner_coords);
    // let bases = locate_bases(&dists, &corners)?;
    // println!("bases = {:?}", bases);
    let grid = to_grid(&graph, &dists, &LOC_MAP)?;

    println!("loc of  {} is {:?}", 2026, grid.get(&2026));

    Ok(())
}

fn get_corners_nums(graph: &HashMap<i32, Vec<i32>>) -> [i32; 4] {
    return graph
        .iter()
        .filter(|(_, values)| values.len() == 2)
        .map(|(&key, _)| key)
        .collect::<Vec<_>>()
        .try_into()
        .expect("expected exactly four corners");
}

// fn get_corner_coords(graph: &HashMap<i32, Vec<i32>>) -> Result<HashSet<[i32; 2]>, Error> {
//     let len = i32::try_from(graph.len().isqrt())?;
//     Ok(HashSet::from([
//         [0, 0],
//         [0, len - 1],
//         [len - 1, 0],
//         [len - 1, len - 1],
//     ]))
// }
//
fn dists_from(
    graph: &HashMap<i32, Vec<i32>>,
    locs: &[i32],
) -> Result<HashMap<i32, HashMap<i32, i32>>, Error> {
    let mut dists: HashMap<i32, HashMap<i32, i32>> = HashMap::new();
    // get distance from corners to each point
    for corner in locs.iter().copied() {
        let res: HashMap<i32, i32> = bfs(&graph, corner)?;
        dists.insert(corner, res);
    }
    Ok(dists)
}

fn get_center(
    graph: &HashMap<i32, Vec<i32>>,
    corners: &[i32; 4],
    dists: &HashMap<i32, HashMap<i32, i32>>,
) -> Result<i32, Error> {
    // find point where all are equal
    // let values: Vec<i32> = i
    for (loc, _) in graph {
        let dists: [i32; 4] = corners
            .iter()
            .filter_map(|outer_key| dists.get(outer_key)?.get(&loc).copied())
            .collect::<Vec<_>>()
            .try_into()
            .expect("expected exactly four corners");
        if dists.iter().all(|dist| *dist == dists[0]) {
            return Ok(*loc);
        }
    }
    Err(anyhow!("no center found"))
}

fn bfs(graph: &HashMap<i32, Vec<i32>>, start: i32) -> Result<HashMap<i32, i32>, Error> {
    let mut res: HashMap<i32, i32> = HashMap::from([(start, 0)]);
    let mut stack = VecDeque::from([start]);
    while !stack.is_empty() {
        let item = stack.pop_front().unwrap();
        if let Some(children) = graph.get(&item) {
            for &child in children {
                if !res.contains_key(&child) {
                    res.insert(child, res[&item] + 1);
                    stack.push_back(child);
                }
            }
        }
    }

    Ok(res)
}

// NOTE: this is painfully slow, bad
fn to_grid(
    graph: &HashMap<i32, Vec<i32>>,
    dists: &HashMap<i32, HashMap<i32, i32>>,
    bases: &HashMap<i32, [i32; 2]>,
) -> Result<HashMap<i32, [i32; 2]>, Error> {
    let mut positions = bases.clone();
    let mut used_coords: HashSet<[i32; 2]> = bases.values().copied().collect();
    loop {
        let mut progress = false;
        for (node, neighbors) in graph {
            if positions.contains_key(node) {
                continue;
            }
            // for any neighbors of n which have a known location in positions, append
            // all its neighbors as candidates
            let Some(cands) = neighbors
                .iter()
                .filter_map(|node| positions.get(node))
                .map(|&[x, y]| HashSet::from([[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]))
                .reduce(|acc, set| &acc & &set)
            else {
                // no neighbors, skip this one for now
                continue;
            };
            // filter to distances which map dists
            let cands: Vec<[i32; 2]> = cands
                .into_iter()
                .filter(|coord| !used_coords.contains(coord))
                .filter(|coord| {
                    LOC_MAP.iter().all(|(other, pt)| {
                        (coord[0] - pt[0]).abs() + (coord[1] - pt[1]).abs() == dists[other][node]
                    })
                })
                .collect();
            // if there is a single possible candidate, add to positions
            if let [c] = cands[..] {
                positions.insert(*node, c);
                used_coords.insert(c);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }

    return Ok(positions);
}

// // get the LOC_MAP with corners appended
// fn locate_bases(
//     dists: &HashMap<i32, HashMap<i32, i32>>,
//     corners: &[i32; 4],
// ) -> Result<HashMap<i32, [i32; 2]>, Error> {
//     let res = LOC_MAP.clone();
//     for corner in corners {
//         println!("corner = {:?}", corner);
//         let candidates = possible_locs(&res, dists, corner)?;
//         println!("candidates = {:?}", candidates);
//         // let [loc] = candidates
//         //     .intersection(corner_coords)
//         //     .collect::<Vec<_>>()
//         //     .try_into()
//         //     .expect("should be only one valid location for each corner");
//         // println!("loc = {:?}", loc);
//         // res.insert(*corner, *loc);
//     }
//     Ok(res)
// }
//
// // get possible locations for a point given the distance
// fn possible_locs(
//     known_locs: &HashMap<i32, [i32; 2]>,
//     dists: &HashMap<i32, HashMap<i32, i32>>,
//     loc: &i32,
// ) -> Result<HashSet<[i32; 2]>, Error> {
//     let mut res: HashSet<[i32; 2]> = HashSet::new();
//     // handle case for known locations
//     if known_locs.contains_key(&loc) {
//         res.insert(known_locs[loc]);
//         return Ok(res);
//     }
//     // get the points at distance set for each base
//     let cands = known_locs
//         .iter()
//         .map(|(base, &coord)| points_at_distance(coord, dists[base][loc]))
//         .reduce(|acc, ring| &acc & &ring)
//         .unwrap_or_default();
//     Ok(cands)
// }
//
// fn points_at_distance(loc: [i32; 2], dist: i32) -> HashSet<[i32; 2]> {
//     let mut ret: HashSet<[i32; 2]> = HashSet::new();
//     for i in 0..=dist {
//         let remainder = dist - i;
//         // add / remove i from first, dist-i from second
//         ret.insert([loc[0] + i, loc[1] + remainder]);
//         ret.insert([loc[0] - i, loc[1] + remainder]);
//         ret.insert([loc[0] + i, loc[1] - remainder]);
//         ret.insert([loc[0] - i, loc[1] - remainder]);
//     }
//     return ret;
// }

fn to_graph(lines: &str) -> Result<HashMap<i32, Vec<i32>>, Error> {
    let mut map: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in lines.trim().split("\n") {
        // split into exactly two parts around `-`
        let parts: [&str; 2] = line
            .trim()
            .split("-")
            .collect::<Vec<_>>()
            .try_into()
            .expect("expected exactly two parts");
        let key = parts[0].trim().parse()?;
        for other in parts[1].split(",") {
            let val = other.trim().parse()?;
            map.entry(key).or_default().push(val);
            map.entry(val).or_default().push(key);
        }
    }
    Ok(map)
}

fn get_data(args: &Args) -> Result<String, Error> {
    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = File::open(&args.file)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    return Ok(s);
}
