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
    let mut counts = [0; 6];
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

            counts[num] += 1;
        }
    }
    println!("{:?}", counts);
    let mut total = 0;
    for count in counts{
        total += 6 * count;
    }
    println!("{}", total);
    // subtract 5, add back 1 for every empty column, subtract one for every previous column that is empty
    Ok(())
}
