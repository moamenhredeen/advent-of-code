//! # Day 3: Foggy Forest
//!
//! ## Part 1
//!
//! The train comes to a stop in a large, misty forest. The Elves are here for
//! petrichor, and they need the highest quality petrichor possible. The best
//! petrichor comes from natural forests, but the Elves are having trouble
//! remembering whether this part of the forest is natural or artificial.
//!
//! The local afforestation protocols call for trees in artificial forests to be
//! somewhat evenly spaced, causing them to sometimes appear in predictable
//! arrangements. Even if the forest has been left unattended for a while, these
//! predictable arrangements can sometimes still be detected.
//!
//! That's where you come in. The Elves hand you a map of all of the trees in
//! the area (your puzzle input).
//!
//! The map is a grid where each position either contains a tree (#) or just
//! ground (.). Your job is to count the number of times that four trees occur
//! exactly at the four corners of a grid-aligned square.
//!
//! For example, each of these small maps contains one square:
//! ```
//! #...#
//! .....
//! .....
//! .....
//! #...#
//! ```
//!
//! ```
//! .#..#
//! .....
//! .....
//! .#..#
//! .....
//! ```
//!
//! ```
//! .....
//! .....
//! .##..
//! .##..
//! .....
//! ```
//!
//! ```
//! #.###
//! .##.#
//! ##.##
//! .#.#.
//! .##.#
//! ```
//!
//! These maps each contain two squares:
//!
//! ```
//! #..#
//! .##.
//! .##.
//! #..#
//! ```
//!
//! ```
//! #...#
//! .....
//! ..#.#
//! .....
//! #.#.#
//! ```
//!
//! ```
//! #...#..
//! .......
//! ..#...#
//! .......
//! #...#..
//! .......
//! ..#...#
//! ```
//!
//! ```
//! .##..
//! .##.#
//! .....
//! #.##.
//! ..##.
//! ```
//!
//! This map contains 5 squares (four small and one large):
//!
//! ```
//! #.#.#
//! .....
//! #.#.#
//! .....
//! #.#.#
//! ```
//!
//! This map contains 30 squares:
//!
//! ```
//! #####
//! #####
//! #####
//! #####
//! #####
//! ```
//!
//! Analyze your map of all the trees in the area. How many squares does the map
//! contain?

use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day03.txt");

// #(1,1)    .   #(1,3)   .   #(1,5)
// .         .      .     .     .
// #(3,1)    .   #(3,3)   .   #(3,5)
// .         .      .     .      .
// #(5,1)    .   #(5,3)   .   #(5,5)
//
// 1:1 - 1:3
// 2:1 - 2:3
//
// rows:
// - 1 [ 1, 3, 5 ] *
// - 3 [ 1, 3, 5 ]
// - 5 [ 1, 3, 5 ]

fn main() {
    let mut map: HashMap<usize, Vec<usize>> = HashMap::new();
    let matrix: Vec<Vec<usize>> = INPUT
        .lines()
        .map(|line| {
            line.bytes()
                .enumerate()
                .filter(|e| e.1 == b'#')
                .map(|e| e.0)
                .collect()
        })
        .collect();

    let mut total: u32 = 0;
    for (i, row) in matrix.iter().enumerate() {
        if row.len() <= 1 {
            continue;
        }
        let mut vlines: HashMap<usize, Vec<usize>> = HashMap::new();
        for &col in row {
            let curr_vlines: Vec<usize> = matrix
                .iter()
                .enumerate()
                .take(i)
                .filter(|e| e.1.contains(&col))
                .map(|e| e.0)
                .collect();
            for curr_vline in curr_vlines.iter() {
                if vlines.contains_key(&(i - curr_vline)) {
                    total += 1;
                    todo!();
                }
            }
            vlines.insert(col, curr_vlines);
        }
    }

    println!("part 1: {}", total);
}
