use std::fs::File;
use std::io::{BufRead, BufReader, Result};

fn posible_game_part_1(game_rounds: &str, red: i32, blue: i32, green: i32) -> bool {
    let rounds = game_rounds.split(';');

    for round in rounds {
        let cubes_counts = round.split(',');

        let mut total_red = 0;
        let mut total_blue = 0;
        let mut total_green = 0;

        for cube_count in cubes_counts {
            let mut parts = cube_count.split_whitespace();

            let count_str = parts.next().unwrap();
            let color = parts.next().unwrap();

            let count = count_str.parse::<i32>().unwrap();

            if color == "red" {
                total_red += count;
            } else if color == "blue" {
                total_blue += count;
            } else if color == "green" {
                total_green += count;
            }
        }

        if total_red > red || total_blue > blue || total_green > green {
            return false;
        }
    }

    true
}

fn sum_part_1() -> Result<i32> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        println!("{line}");

        let (num_game, game) = line.split_once(':').unwrap();

        if posible_game_part_1(game, 12, 14, 13) {
            let num = num_game.split_whitespace().nth(1).unwrap();
            total += num.parse::<i32>().unwrap();
        }
    }

    Ok(total)
}


fn get_multiplied_best_comb(game_rounds: &str) -> i32 {
    let rounds = game_rounds.split(';');

    let mut max_red = 0;
    let mut max_blue = 0;
    let mut max_green = 0;

    for round in rounds {
        let cubes_counts = round.split(',');

        for cube_count in cubes_counts {
            let mut parts = cube_count.split_whitespace();

            let count_str = parts.next().unwrap();
            let color = parts.next().unwrap();

            let count = count_str.parse::<i32>().unwrap();

            if color == "red" && max_red<count{
                max_red = count;
            } else if color == "blue" && max_blue<count{
                max_blue = count;
            } else if color == "green" && max_green<count {
                max_green = count;
            }
        }
    }

    max_red * max_blue * max_green
}

fn sum_part_2() -> Result<i32> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        // println!("{line}");

        let (_, game) = line.split_once(':').unwrap();

        total+= get_multiplied_best_comb(&game);
    }

    Ok(total)
}

fn main() {
    match sum_part_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match sum_part_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}