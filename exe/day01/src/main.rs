use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead},
};

fn main() {
    let file = File::open("input.txt").unwrap();
    let reader = io::BufReader::new(file);
    let mut map: HashMap<u32, u32> = HashMap::new();
    for line in reader.lines().filter_map(|x| x.ok()) {
        let num = line.parse::<u32>().unwrap();
        let entry = map.entry(num).or_insert(0);
        *entry += 1;
    }
    
}
