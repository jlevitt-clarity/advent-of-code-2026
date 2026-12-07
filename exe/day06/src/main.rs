use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, Error};

fn main() -> Result<(), Error> {
    let reader = io::BufReader::new(File::open("input.txt")?);
    let mut hash_init: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in reader.lines() {
        let input = line.unwrap();

        let (b, a) = input.split_once('-').unwrap();

        let b: u32 = b.parse().unwrap();
        let a: Vec<u32> = a.split(',').map(|n| n.parse().unwrap()).collect();
        let entry = hash_init.entry(b).or_insert(Vec::new());
        for item in &a {
            entry.push(*item);
        }

        for item in a {
            let a_entry = hash_init.entry(item).or_insert(Vec::new());
            a_entry.push(b);
        }
    }

    let corners = [405, 1537, 404, 105];

    for c1 in corners {
        let d1 = bfs(&hash_init, c1);

        for c2 in corners {
            if d1[&c2] != 40 {
                continue;
            }

            let d2 = bfs(&hash_init, c2);

            let coords = |id: u32| ((d1[&id] - d2[&id] + 40) / 2, (d1[&id] + d2[&id] - 40) / 2);

            let (x, y) = coords(1);
            let offset = (47 - x, 30 - y);

            let absolute = |id: u32| {
                let (x, y) = coords(id);
                (x + offset.0, y + offset.1)
            };

            if absolute(2) == (29, 59) && absolute(3) == (56, 35) {
                println!("{:?}", absolute(2026));
            }
        }
    }

    Ok(())

    // let mut hash = hash_init.clone();
    // let mut distance_map = HashMap::new();
    // let mut queue = VecDeque::new();

    // distance_map.insert(625, 0);
    // queue.push_back(625);

    // while let Some(id) = queue.pop_front() {
    //     let distance = distance_map[&id];

    //     for neighbor in &hash[&id] {
    //         if !distance_map.contains_key(neighbor) {
    //             distance_map.insert(*neighbor, distance + 1);
    //             queue.push_back(*neighbor);
    //         }
    //     }
    // }

    // println!("{}", distance_map.get(&1).unwrap());
    // println!("{}", distance_map.get(&2).unwrap());
    // println!("{}", distance_map.get(&3).unwrap());

    // let border_ids: Vec<u32> = hash
    //     .iter()
    //     .filter(|(x, list)| list.len() == 2)
    //     .map(|x| *x.0)
    //     .collect();

    // for id in border_ids{
    //     println!("{}",id);
    // }
    // while hash.len() > 1 {
    //     println!("{}", hash.len());
    //     let border_ids: Vec<u32> = hash
    //         .iter()
    //         .filter(|(x, list)| list.len() < 4)
    //         .map(|x| *x.0)
    //         .collect();

    //     for id in &border_ids {
    //         hash.remove(id);
    //     }

    //     for (_id, entry) in hash.iter_mut(){
    //         entry.retain(|x| !border_ids.contains(x));
    //     }
    // }

    // println!("{}", hash.keys().last().unwrap());
    // Ok(())
}

fn bfs(hash: &HashMap<u32, Vec<u32>>, start: u32) -> HashMap<u32, i32> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(id) = queue.pop_front() {
        let d = distances[&id];

        for &neighbor in &hash[&id] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, d + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}
