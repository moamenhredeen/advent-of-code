//! Advent of Code 2023 Day 2: Cube Conundrum

use std::cmp::max;

const INPUT: &str = include_str!("../../inputs/day02.txt");

fn main() {
    let mut possible_games: Vec<u32> = Vec::new();

    'next_line: for line in INPUT.lines() {
        let mut line_segments = line.split(":");
        let game_id = line_segments
            .next()
            .unwrap()
            .split(" ")
            .nth(1)
            .unwrap()
            .parse::<u32>()
            .unwrap();

        let games = line_segments.next().unwrap();
        for game in games.split(";") {
            for game_colors in game.split(",") {
                let mut game_segments = game_colors.trim().split(" ");
                let count = game_segments.next().unwrap().parse::<u32>().unwrap();
                match game_segments.next().unwrap() {
                    "red" => {
                        if count > 12 {
                            continue 'next_line;
                        }
                    }
                    "green" => {
                        if count > 13 {
                            continue 'next_line;
                        }
                    }
                    "blue" => {
                        if count > 14 {
                            continue 'next_line;
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }

        possible_games.push(game_id);
    }

    let sum: u32 = possible_games.iter().sum();
    println!("part 1 solution: {}", sum);

    let mut power = 0;
    for line in INPUT.lines() {
        let mut red = 0;
        let mut green = 0;
        let mut blue = 0;

        for round in line.split(":").nth(1).unwrap().split(";") {
            for game in round.split(",") {
                let mut game_segments = game.trim().split(" ");
                let count = game_segments.next().unwrap().parse::<u32>().unwrap();
                match game_segments.next().unwrap() {
                    "red" => red = max(red, count),
                    "green" => green = max(green, count),
                    "blue" => blue = max(blue, count),
                    _ => unreachable!(),
                }
            }
        }

        power += red * green * blue;
    }

    println!("part 2 solution: {}", power);
}
