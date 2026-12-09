use std::{
    collections::VecDeque,
    fmt::{Display, Write},
    fs::File,
    io::{self, Read},
};

use grid::Grid;
use GridItem::*;

#[derive(Debug, PartialEq, Clone, Copy)]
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
            Obstruction => f.write_char('#'),
            Damaged => f.write_char('.'),
            TopLeft => f.write_char('F'),
            TopRight => f.write_char('7'),
            BottomLeft => f.write_char('L'),
            BottomRight => f.write_char('J'),
            Horizontal => f.write_char('-'),
            Vertical => f.write_char('|'),
        }
    }
}

impl GridItem {
    fn micro(&self) -> u64 {
        match self {
            Vertical => 2,
            Horizontal => 3,
            TopLeft => 5,
            TopRight => 7,
            BottomLeft => 11,
            BottomRight => 13,
            _ => 0,
        }
    }

    // Top, Bottom, Left, Right
    fn connections(&self) -> [bool; 4] {
        match self {
            TopLeft     => [false, true, false, true],
            TopRight    => [false, true, true, false],
            BottomLeft  => [true, false, false, true],
            BottomRight => [true, false, true, false],
            Horizontal  => [false, false, true, true],
            Vertical    => [true, true, false, false],
            _           => [false; 4],
        }
    }
}

fn main() {
    let file = File::open("input.txt").unwrap();
    let mut reader = io::BufReader::new(file);
    let mut contents = String::new();
    reader.read_to_string(&mut contents).unwrap();
    let mut grid = create_grid(contents);

    // Part One: Deduce all immediately identifiable tiles.
    let mut coord_queue = VecDeque::new();

    for ((row, col), item) in grid.indexed_iter() {
        if item == &Damaged {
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

        if grid_item != &Damaged {
            continue;
        }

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
            // No connections above or to the left
            (top, _, left, _)
                if matches!(
                    top,
                    None | Some(Obstruction | Horizontal | BottomRight | BottomLeft)
                ) && matches!(
                    left,
                    None | Some(Obstruction | Vertical | TopRight | BottomRight)
                ) =>
            {
                Some(TopLeft)
            }

            // No connections above or to the right
            (top, _, _, right)
                if matches!(
                    top,
                    None | Some(Obstruction | Horizontal | BottomRight | BottomLeft)
                ) && matches!(
                    right,
                    None | Some(Obstruction | Vertical | TopLeft | BottomLeft)
                ) =>
            {
                Some(TopRight)
            }

            // No connections below or to the left
            (_, bottom, left, _)
                if matches!(
                    bottom,
                    None | Some(Obstruction | Horizontal | TopLeft | TopRight)
                ) && matches!(
                    left,
                    None | Some(Obstruction | Vertical | TopRight | BottomRight)
                ) =>
            {
                Some(BottomLeft)
            }

            // No connections below or to the right
            (_, bottom, _, right)
                if matches!(
                    bottom,
                    None | Some(Obstruction | Horizontal | TopLeft | TopRight)
                ) && matches!(
                    right,
                    None | Some(Obstruction | Vertical | TopLeft | BottomLeft)
                ) =>
            {
                Some(BottomRight)
            }

            // Connections from both sides
            (_, _, left, right)
                if matches!(left, Some(Horizontal | TopLeft | BottomLeft))
                    && matches!(right, Some(Horizontal | TopRight | BottomRight)) =>
            {
                Some(Horizontal)
            }

            // No connections above or below
            (top, bottom, _, _)
                if matches!(
                    top,
                    None | Some(Obstruction | Horizontal | BottomLeft | BottomRight)
                ) && matches!(
                    bottom,
                    None | Some(Obstruction | Horizontal | TopLeft | TopRight)
                ) =>
            {
                Some(Horizontal)
            }

            // Connections from above and below
            (top, bottom, _, _)
                if matches!(top, Some(Vertical | TopLeft | TopRight))
                    && matches!(bottom, Some(Vertical | BottomLeft | BottomRight)) =>
            {
                Some(Vertical)
            }

            // No connections to either side
            (_, _, left, right)
                if matches!(
                    left,
                    None | Some(Obstruction | Vertical | TopRight | BottomRight)
                ) && matches!(
                    right,
                    None | Some(Obstruction | Vertical | TopLeft | BottomLeft)
                ) =>
            {
                Some(Vertical)
            }

            // Connections from above and the left
            (top, _, left, _)
                if matches!(top, Some(Vertical | TopLeft | TopRight))
                    && matches!(left, Some(Horizontal | TopLeft | BottomLeft)) =>
            {
                Some(BottomRight)
            }

            // Connections from above and the right
            (top, _, _, right)
                if matches!(top, Some(Vertical | TopLeft | TopRight))
                    && matches!(right, Some(Horizontal | TopRight | BottomRight)) =>
            {
                Some(BottomLeft)
            }

            // Connections from below and the left
            (_, bottom, left, _)
                if matches!(bottom, Some(Vertical | BottomLeft | BottomRight))
                    && matches!(left, Some(Horizontal | TopLeft | BottomLeft)) =>
            {
                Some(TopRight)
            }

            // Connections from below and the right
            (_, bottom, _, right)
                if matches!(bottom, Some(Vertical | BottomLeft | BottomRight))
                    && matches!(right, Some(Horizontal | TopRight | BottomRight)) =>
            {
                Some(TopLeft)
            }

            _ => None,
        };

        if new_item.is_none() {
            continue;
        }

        if let Some(update) = grid.get_mut(row, col) {
            *update = new_item.unwrap();

            coord_queue.push_back((row + 1, col));

            if row > 0 {
                coord_queue.push_back((row - 1, col));
            }

            coord_queue.push_back((row, col + 1));

            if col > 0 {
                coord_queue.push_back((row, col - 1));
            }
        }
    }

    // Part Two: Resolve remaining damaged tiles.
    let trace_count = grid
        .indexed_iter()
        .filter(|(_, item)| **item != Obstruction)
        .count();

    assert!(solve(&mut grid, trace_count), "No solution found");

    // Calculate total printing time.
    let mut total = 0;

    for ((row, col), item) in grid.indexed_iter() {
        let base = item.micro();
        total += base * (1 + row as u64 + col as u64 * 1000);
    }

    print_grid(grid);
    println!("{}", total);
}

// Get the coordinates of an adjacent tile.
fn step(row: usize, col: usize, dir: usize) -> Option<(usize, usize)> {
    match dir {
        0 => Some((row.checked_sub(1)?, col)),
        1 => Some((row + 1, col)),
        2 => Some((row, col.checked_sub(1)?)),
        3 => Some((row, col + 1)),
        _ => None,
    }
}

// Find every valid shape for a damaged tile.
fn possibilities(
    grid: &Grid<GridItem>,
    row: usize,
    col: usize,
) -> Vec<GridItem> {
    [
        TopLeft,
        TopRight,
        BottomLeft,
        BottomRight,
        Horizontal,
        Vertical,
    ]
    .iter()
    .copied()
    .filter(|item| {
        (0..4).all(|dir| {
            let connects = item.connections()[dir];

            match step(row, col, dir).and_then(|(r, c)| grid.get(r, c)) {
                Some(Damaged) => true,
                Some(neighbor) => connects == neighbor.connections()[dir ^ 1],
                None => !connects,
            }
        })
    })
    .collect()
}

// Follow a trace and determine whether it forms a closed circuit.
fn cycle_length(
    grid: &Grid<GridItem>,
    start: (usize, usize),
) -> Option<usize> {
    let mut current = start;
    let mut incoming = None;
    let mut length = 0;

    loop {
        let item = grid.get(current.0, current.1)?;

        if matches!(item, Damaged | Obstruction) {
            return None;
        }

        let connections: [bool;4] = item.connections();

        if let Some(dir) = incoming {
            let connection: bool = connections[dir];
            if !connection {
                return None;
            }
        }

        let dir = (0..4).find(|&d| {
            connections[d] && Some(d) != incoming
        })?;

        current = step(current.0, current.1, dir)?;
        length += 1;

        incoming = Some(dir ^ 1);

        if current == start {
            let start_item = grid.get(start.0, start.1)?;

            if !start_item.connections()[dir ^ 1] {
                return None;
            }

            return Some(length);
        }
    }
}

// Resolve damaged tiles through backtracking.
fn solve(grid: &mut Grid<GridItem>, total: usize) -> bool {
    let mut best: Option<(usize, usize, Vec<GridItem>)> = None;

    // Find the damaged tile with the fewest possibilities.
    for ((row, col), item) in grid.indexed_iter() {
        if item != &Damaged {
            continue;
        }

        let options = possibilities(grid, row, col);

        // This configuration is impossible.
        if options.is_empty() {
            return false;
        }

        if best
            .as_ref()
            .map_or(true, |(_, _, b)| options.len() < b.len())
        {
            best = Some((row, col, options));
        }
    }

    // No damaged tiles remain.
    let Some((row, col, options)) = best else {
        let start = grid
            .indexed_iter()
            .find(|(_, item)| **item != Obstruction)
            .unwrap()
            .0;

        return cycle_length(grid, start) == Some(total);
    };

    // Attempt each possible shape.
    for item in options {
        *grid.get_mut(row, col).unwrap() = item;

        // Reject circuits that close prematurely.
        if let Some(length) = cycle_length(grid, (row, col)) {
            if length != total {
                continue;
            }
        }

        if solve(grid, total) {
            return true;
        }
    }

    // Restore the damaged tile if no shape worked.
    *grid.get_mut(row, col).unwrap() = Damaged;

    false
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
    let lines: Vec<&str> = contents.lines().collect();
    let row_count = lines.len();

    let vec: Vec<GridItem> = lines
        .iter()
        .flat_map(|x| {
            x.chars()
                .filter_map(|y| match y {
                    '#' => Some(Obstruction),
                    '.' => Some(Damaged),
                    'F' => Some(TopLeft),
                    '7' => Some(TopRight),
                    'L' => Some(BottomLeft),
                    'J' => Some(BottomRight),
                    '|' => Some(Vertical),
                    '-' => Some(Horizontal),
                    _ => None,
                })
                .collect::<Vec<GridItem>>()
        })
        .collect();

    let column_count = vec.len() / row_count;

    Grid::from_vec(vec, column_count)
}