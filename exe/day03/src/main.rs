use std::{
    cmp::min,
    fs::File,
    io::{self, Read},
};

use grid::Grid;

#[derive(Debug, PartialEq)]
enum GridItem {
    Tree,
    None,
}

fn main() {
    let file = File::open("input.txt").unwrap();
    let mut reader = io::BufReader::new(file);
    let mut contents = String::new();
    reader.read_to_string(&mut contents).unwrap();
    let grid = create_grid(contents);
    let mut square_count: u32 = 0;
    for ((row, col), item) in grid.indexed_iter() {
        if item == &GridItem::None {
            continue;
        }
        let max_offset_col = grid.cols() - col;
	let max_offset_row = grid.rows() - row;
        for i in 1..max_offset_col {
	   for j in 0..max_offset_row {
		let grid_candidate_opt = grid.get(row + j,col + i);
		if grid_candidate_opt.is_none(){
			continue;
		}
		let grid_candidate = grid_candidate_opt.unwrap();
		if grid_candidate == &GridItem::None{
			continue;
		}
		if j > col{
            continue;
        }
		let grid_candidate_opt = grid.get(row + i,col - j);
		if grid_candidate_opt.is_none(){
			continue;
		}
		let grid_candidate = grid_candidate_opt.unwrap();
		if grid_candidate == &GridItem::None{
			continue;
		}

        if j > (col + i) {
            continue;
        }
		let grid_candidate_opt = grid.get(row + i + j,col + i - j);
		if grid_candidate_opt.is_none(){
			continue;
		}
		let grid_candidate = grid_candidate_opt.unwrap();
		if grid_candidate == &GridItem::None{
			continue;
		}
		square_count += 1;
		
	   }
        }
    }
    println!("{}", square_count);
}

fn create_grid(contents: String) -> Grid<GridItem> {
    let lines: Vec<&str> = contents.lines().into_iter().collect();
    let row_count = lines.len();
    let vec: Vec<GridItem> = lines
        .iter()
        .flat_map(|x| {
            x.chars()
                .filter_map(|y| match y {
                    '#' => Some(GridItem::Tree),
                    '.' => Some(GridItem::None),
                    _ => None,
                })
                .collect::<Vec<GridItem>>()
        })
        .collect();
    let column_count = vec.len() / row_count;
    let grid = Grid::from_vec(vec, column_count);
    grid
}
