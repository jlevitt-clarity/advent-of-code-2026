fn main() {
    let seed = "rvjqnghc";
    // let seed = "abcde";
    let start = 1239 + 100000000000000;
    // let start = 60 + 100000000000000;
    // let length = 8;
    let length = 16;
let answer: String = get_str(start - 1, length, &seed, true).chars().rev().collect();
    println!("{}", answer);

    /*
    let mut adjust_str = seed.to_string();
    let mut pointer = 0;
    let mut copy_length = 1;

    while (adjust_str.len() as u64) < start + length {
        let new_str = adjust_str[pointer..pointer + copy_length].to_string();
        let new_str: String = new_str.chars().rev().collect();
        adjust_str = format!("{}{}", adjust_str, new_str);
        copy_length += 1;
        pointer += 1;
    }

    let bound_low = (start - 1) as usize;
    let bound_high = (start + length-1) as usize;
    println!("{}", adjust_str[bound_low..bound_high].to_string()); */
}

fn get_str(start: u64, length: u64, seed: &str, rev: bool) -> String {
    if start < seed.len() as u64 {
        let bound_low = start as usize;
        let mut offset = seed.len() as u64 - start;
        let take = length.min(offset) as usize;
        let bound_high = bound_low + take;
        let chars = seed[bound_low..bound_high].chars();
        let new_str: String = if rev {
            chars.rev().collect()
        } else {
            chars.collect()
        };

        let remaining = length - take as u64;
        if remaining == 0 {
            return new_str;
        }
        let append = get_str(seed.len() as u64, remaining, seed, rev);
        return if rev {
            format!("{}{}", append, new_str)
        } else {
            format!("{}{}", new_str, append)
        };
    }
    let seed_len = seed.len() as u64;
    let start_ptr_length = find_n(start - seed_len);
    let copy_block_begin = seed_len + ((start_ptr_length * (start_ptr_length + 1)) / 2);
    let copy_block_end = seed_len + (((start_ptr_length + 1) * (start_ptr_length + 2)) / 2);
    println!(
        "{} {} {} {}",
        start, length, copy_block_begin, copy_block_end
    );
    let offset = copy_block_end - start;
    let take = length.min(offset);
    let k = start - copy_block_begin;
    let source_start = 2 * start_ptr_length + 1 - k - take;
    let copied = get_str(source_start, take, seed, !rev);
    let remaining = length - take;
    if remaining == 0 {
        copied
    } else {
        let append = get_str(copy_block_end, remaining, seed, rev);
        return if rev {
            format!("{}{}", append, copied)
        } else {
            format!("{}{}", copied, append)
        }
    }
}

fn find_n(x: u64) -> u64 {
    let mut n = (2.0 * x as f64).sqrt() as u64;
    if (n * (n + 1)) / 2 > x {
        n -= 1;
    }
    n
}
