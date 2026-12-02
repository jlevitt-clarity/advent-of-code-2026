use std::{
    cmp::Reverse,
    collections::HashMap,
    fs::File,
    io::{self, BufRead, Error},
};

fn main() -> Result<(), Error> {
    let file = File::open("input.txt").unwrap();
    let reader = io::BufReader::new(file);
    let mut current_index: u32 = 0;
    let mut count: u32 = 0;
    for line in reader.lines() {
        for char in line?.chars() {
            let num = match char {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => 0,
            };

            if num == current_index {
                count += 6;
            } else if num > current_index {
                count += num - current_index;
            } else {
                count += 6 - (current_index - num);
            }
            println!("{}", count);
            current_index = num;
        }
    }
    println!("{}", count);
    Ok(())
}
