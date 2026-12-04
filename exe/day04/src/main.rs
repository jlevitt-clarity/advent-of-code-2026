use std::{
    cmp::{Reverse, min},
    collections::HashMap,
    fs::File,
    io::{self, BufRead, Error},
};

fn main() -> Result<(), Error> {
    let file = File::open("input.txt").unwrap();
    let reader = io::BufReader::new(file);
    let line = reader.lines().collect::<Result<Vec<_>, _>>()?.concat();
    let mut instructions = 0;
    // for line in reader.lines() {
    // let line = line.unwrap();
    for pattern_length in 1..=line.len() {
        let pattern = &line[0..pattern_length];
        let mut pattern_match = true;
        let mut pattern_chars: Vec<char> = pattern.chars().collect();
        'outer: for offset in 0..(line.len() / pattern_length) + 1 {
            let test =
                &line[offset * pattern_length..min((offset + 1) * pattern_length, line.len())];
            let test_chars: Vec<char> = test.chars().collect();
            for i in 0..test_chars.len() {
                if test_chars[i] == '?' {
                    continue;
                }

                if pattern_chars[i] == '?' {
                    pattern_chars[i] = test_chars[i];
                    continue;
                }

                if pattern_chars[i] != test_chars[i] {
                    pattern_match = false;
                    break 'outer;
                }
            }
        }
        if pattern_match {
            instructions += pattern.len();
            break;
        }
    }
    // }
    println!("{}", instructions);
    Ok(())
}
