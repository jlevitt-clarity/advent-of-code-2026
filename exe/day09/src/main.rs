use std::{
    cmp::min,
    collections::VecDeque,
    fmt::{Display, Write},
    fs::File,
    io::{self, Read},
};

use grid::Grid;

#[derive(Debug, PartialEq)]
enum GridItem {
    Obstruction,
    Damaged,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Horizontal,
    Vertical,
}

impl Display for GridItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GridItem::Obstruction => f.write_char('#'),
            GridItem::Damaged => f.write_char('.'),
            GridItem::TopLeft => f.write_char('F'),
            GridItem::TopRight => f.write_char('7'),
            GridItem::BottomLeft => f.write_char('L'),
            GridItem::BottomRight => f.write_char('J'),
            GridItem::Horizontal => f.write_char('|'),
            GridItem::Vertical => f.write_char('-'),
        }
    }
}

impl GridItem {
    fn micro(&self) -> u64 {
        match self {
            GridItem::Vertical => 2,
            GridItem::Horizontal => 3,
            GridItem::TopLeft => 5,
            GridItem::TopRight => 7,
            GridItem::BottomLeft => 11,
            GridItem::BottomRight => 13,
            _ => 0,
        }
    }
}

fn main() {
    let file = File::open("input.txt").unwrap();
    let mut reader = io::BufReader::new(file);
    let mut contents = String::new();
    reader.read_to_string(&mut contents).unwrap();
    let mut grid = create_grid(contents);

    // Create Queue to check all damaged tiles
    let mut coord_queue = VecDeque::new();
    for ((row, col), item) in grid.indexed_iter() {
        if item == &GridItem::Damaged {
            coord_queue.push_back((row, col));
        }
    }

    while !coord_queue.is_empty() {
        let front = coord_queue.pop_front();
        let (row, col) = front.unwrap();
        let grid_item_opt = grid.get(row, col);
        if grid_item_opt.is_none() {
            continue;
        }
        let grid_item = grid_item_opt.unwrap();
        if grid_item != &GridItem::Damaged {
            continue;
        }
        println!("{}", grid_item);
        let top = if row >= 1 {
            grid.get(row - 1, col)
        } else {
            None
        };
        let bottom = grid.get(row + 1, col);
        let left = if col >= 1 {
            grid.get(row, col - 1)
        } else {
            None
        };
        let right = grid.get(row, col + 1);
        let new_item: Option<GridItem> = match (top, bottom, left, right) {
            (top, _, left, _)
                if matches!(
                    top,
                    None | Some(GridItem::Obstruction)
                        | Some(GridItem::BottomRight)
                        | Some(GridItem::BottomLeft)
                ) && matches!(
                    left,
                    None | Some(GridItem::Obstruction)
                        | Some(GridItem::TopRight)
                        | Some(GridItem::BottomRight)
                ) =>
            {
                Some(GridItem::TopLeft)
            }
            (top, _, _, right)
                if matches!(
                    top,
                    None | Some(GridItem::Obstruction)
                        | Some(GridItem::BottomRight)
                        | Some(GridItem::BottomLeft)
                ) && matches!(right, None | Some(GridItem::Obstruction)) =>
            {
                Some(GridItem::TopRight)
            }
            (_, bottom, left, _)
                if matches!(bottom, None | Some(GridItem::Obstruction))
                    && matches!(
                        left,
                        None | Some(GridItem::Obstruction)
                            | Some(GridItem::TopRight)
                            | Some(GridItem::BottomRight)
                    ) =>
            {
                Some(GridItem::BottomLeft)
            }
            (_, bottom, _, right)
                if matches!(bottom, None | Some(GridItem::Obstruction))
                    && matches!(right, None | Some(GridItem::Obstruction)) =>
            {
                Some(GridItem::BottomRight)
            }
            (_, _, left, right)
                if matches!(left, Some(GridItem::TopLeft) | Some(GridItem::Horizontal))
                    && matches!(right, Some(GridItem::TopRight) | Some(GridItem::Horizontal)) =>
            {
                Some(GridItem::Horizontal)
            }
            (_, _, left, right)
                if matches!(
                    left,
                    Some(GridItem::BottomLeft) | Some(GridItem::Horizontal)
                ) && matches!(
                    right,
                    Some(GridItem::BottomRight) | Some(GridItem::Horizontal)
                ) =>
            {
                Some(GridItem::Horizontal)
            }
            (top, bottom, _, _)
                if matches!(top, Some(GridItem::TopLeft) | Some(GridItem::Vertical))
                    && matches!(
                        bottom,
                        Some(GridItem::BottomLeft) | Some(GridItem::Horizontal)
                    ) =>
            {
                Some(GridItem::Vertical)
            }
            (top, bottom, _, _)
                if matches!(top, Some(GridItem::TopRight) | Some(GridItem::Vertical))
                    && matches!(
                        bottom,
                        Some(GridItem::BottomRight) | Some(GridItem::Horizontal)
                    ) =>
            {
                Some(GridItem::Vertical)
            }
            (top, _, left, _)
                if top == Some(&GridItem::Vertical) && left == Some(&GridItem::Horizontal) =>
            {
                Some(GridItem::BottomRight)
            }
            (top, _, _, right)
                if top == Some(&GridItem::Vertical) && right == Some(&GridItem::Horizontal) =>
            {
                Some(GridItem::BottomLeft)
            }
            (_, bottom, left, _)
                if bottom == Some(&GridItem::Vertical) && left == Some(&GridItem::Horizontal) =>
            {
                Some(GridItem::TopRight)
            }
            (_, bottom, _, right)
                if bottom == Some(&GridItem::Vertical) && right == Some(&GridItem::Horizontal) =>
            {
                Some(GridItem::TopLeft)
            }
            _ => None,
        };
        println!("{:?}{:?}{:?}{:?}", top, bottom, left, right);
        if new_item.is_none() {
            continue;
        }
        if let Some(update) = grid.get_mut(row, col) {
            *update = new_item.unwrap();
            println!("{} {}: {}", row, col, *update);
            coord_queue.push_back((row + 1, col));
            if row > 1 {
                coord_queue.push_back((row - 1, col));
            }
            coord_queue.push_back((row, col + 1));
            if col > 1 {
                coord_queue.push_back((row, col - 1));
            }
        }
    }
    let mut total = 0;
    for ((row, col), item) in grid.indexed_iter() {
        let base = item.micro();
        total += base * (1 + row as u64 + col as u64 * 1000);
    }
    print_grid(grid);
    println!("{}", total);
}

fn print_grid(grid: Grid<GridItem>) {
    for row in grid.iter_rows() {
        for col in row {
            print!("{}", col);
        }
        print!("\n");
    }
}

fn create_grid(contents: String) -> Grid<GridItem> {
    let lines: Vec<&str> = contents.lines().into_iter().collect();
    let row_count = lines.len();
    let vec: Vec<GridItem> = lines
        .iter()
        .flat_map(|x| {
            x.chars()
                .filter_map(|y| match y {
                    '#' => Some(GridItem::Obstruction),
                    '.' => Some(GridItem::Damaged),
                    'F' => Some(GridItem::TopLeft),
                    '7' => Some(GridItem::TopRight),
                    'L' => Some(GridItem::BottomLeft),
                    'J' => Some(GridItem::BottomRight),
                    '|' => Some(GridItem::Horizontal),
                    '-' => Some(GridItem::Vertical),
                    _ => None,
                })
                .collect::<Vec<GridItem>>()
        })
        .collect();
    let column_count = vec.len() / row_count;
    let grid = Grid::from_vec(vec, column_count);
    grid
}
