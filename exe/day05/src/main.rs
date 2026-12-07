use std::collections::{HashSet, VecDeque};

#[derive(Debug)]
enum Action {
    OneToNine,
    Mul7,
    Oct,
    ZeroToNine,
    Three,
    Mul9,
    Backspace,
    Div2,
    Six,
}

fn to_digits(num: &u32, base: &u32) -> Vec<u32> {
    let mut digits = Vec::new();
    if num == &0 {
        digits.push(0);
        return digits;
    }
    let mut running_number = *num;
    while running_number > 0 {
        digits.push(running_number % base);
        running_number = running_number / base;
    }
    digits
}

fn to_num(digits: &Vec<u32>, base: &u32) -> u32 {
    let mut total = 0;
    for (index, digit) in digits.iter().enumerate() {
        total += digit * base.pow(index as u32);
    }
    total
}

impl Action {
    fn apply(&self, num: &u32) -> u32 {
        match self {
            Action::OneToNine => {
                let mut digits = to_digits(num, &10);
                for digit in &mut digits {
                    if digit == &1 {
                        *digit = 9;
                    }
                }
                to_num(&digits, &10)
            }
            Action::Mul7 => num * 7,
            Action::Oct => {
                let digits = to_digits(num, &8);
                to_num(&digits, &10)
            }
            Action::ZeroToNine => {
                let mut digits = to_digits(num, &10);
                for digit in &mut digits {
                    if digit == &0 {
                        *digit = 9;
                    }
                }
                to_num(&digits, &10)
            }
            Action::Three => num * 10 + 3,
            Action::Mul9 => num * 9,
            Action::Backspace => num / 10,
            Action::Div2 => num / 2,
            Action::Six => num * 10 + 6,
        }
    }
}

fn main() {
    let mut unvisited: VecDeque<u32> = VecDeque::new();
    unvisited.push_back(0);
    let action_list = vec![
        Action::OneToNine,
        Action::Mul7,
        Action::Oct,
        Action::ZeroToNine,
        Action::Three,
        Action::Mul9,
        Action::Backspace,
        Action::Div2,
        Action::Six,
    ];
    let mut visited: HashSet<u32> = HashSet::new();
    while !unvisited.is_empty(){
        let to_visit = unvisited.pop_back().unwrap();
        for action in &action_list{
            let new_num = action.apply(&to_visit);
            if new_num > 9999{
                continue;
            }
            if !visited.contains(&new_num){
                visited.insert(new_num);
                unvisited.push_back(new_num);
            }
        }
    }
    let mut total = 0;
    for item in visited {
        total += item;
    }
    println!("{}", total);
}
