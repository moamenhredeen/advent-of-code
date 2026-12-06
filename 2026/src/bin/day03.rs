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
//!
//! ## Part 2
//!
//! As you're finishing your analysis, one of the Elves points out that the
//! local afforestation protocols don't actually require that the trees be
//! planted in a grid-aligned way. The resulting squares might be rotated!
//!
//! Your job is once again to count squares, but now, you'll need to include
//! squares at any rotation. For example, these maps each contain one square:
//! ```
//! #...#
//! .....
//! .....
//! .....
//! #...#
//! ```
//!
//! ```
//! .#...
//! ....#
//! .....
//! #....
//! ...#.
//! ```
//!
//! ```
//! ..#..
//! .....
//! #...#
//! .....
//! ..#..
//! ```
//!
//! ```
//! ....#..
//! .......
//! #......
//! .......
//! ......#
//! .......
//! ..#....
//! ```
//!
//! These maps each contain 6 squares (four small squares, a medium square, and
//! a large square):
//!
//! ```
//! #..#..#
//! .......
//! .......
//! #..#..#
//! .......
//! .......
//! #..#..#
//! ```
//!
//! ```
//! ..#....
//! ....#..
//! .#....#
//! ...#...
//! #....#.
//! ..#....
//! ....#..
//! ```
//!
//! This map contains 5 squares:
//!
//! ```
//! #.###
//! .##.#
//! ##.##
//! .#.#.
//! .##.#
//! ```
//!
//! This map contains 196 squares:
//!
//! ```
//! #######
//! #######
//! #######
//! #######
//! #######
//! #######
//! #######
//! ```
//!
//! Analyze your map again. Allowing for rotated squares, how many squares does
//! the map contain?

const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    let part1 = part1();
    println!("Part 1: {}", part1);

    let part2 = part2();
    println!("Part 2: {}", part2);
}

fn part1() -> u32 {
    let matrix: Vec<Vec<bool>> = INPUT
        .lines()
        .map(|line| {
            line.bytes()
                .map(|e| if e == b'#' { true } else { false })
                .collect()
        })
        .collect();

    let l = matrix.len();
    let mut total: u32 = 0;
    for i in 0..l {
        for j in 0..l {
            if matrix[i][j] {
                for k in (j + 1)..l {
                    if matrix[i][k] {
                        let rect_width = k - j;
                        if i + rect_width >= l {
                            continue;
                        }
                        if matrix[i + rect_width][k] && matrix[i + rect_width][j] {
                            total += 1;
                        }
                    }
                }
            }
        }
    }
    total
}

fn part2() -> u32 {
    let matrix: Vec<Vec<bool>> = INPUT
        .lines()
        .map(|line| {
            line.bytes()
                .map(|e| if e == b'#' { true } else { false })
                .collect()
        })
        .collect();

    let l = matrix.len();
    let mut total: u32 = 0;
    for i in 0..l {
        for j in 0..l {
            if matrix[i][j] {
                for v in i..l {
                    for k in (j + 1)..l {
                        if matrix[v][k] {
                            // d =  p2 - p1 (displacement vector)
                            let d_x = v - i;
                            let d_y = k - j;

                            // n = (dy, -dx)
                            // did not calculate it to avoid casting

                            if (j as i32 - d_x as i32) < 0 || (k as i32 - d_x as i32) < 0 {
                                continue;
                            }

                            // p3 = p1 + n
                            let p3_x = i + d_y;
                            let p3_y = j - d_x;

                            // p4 = p2 + n
                            let p4_x = v + d_y;
                            let p4_y = k - d_x;

                            if p3_x >= l || p3_y >= l || p4_x >= l || p4_y >= l {
                                continue;
                            }

                            if matrix[p3_x][p3_y] && matrix[p4_x][p4_y] {
                                total += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    total
}
