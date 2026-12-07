use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, Error};

#[derive(Debug)]
struct Equation {
    terms: Vec<(String, f64)>,
    x: f64,
    y: f64,
}

fn main() -> Result<(), Error> {
    let reader = io::BufReader::new(File::open("input.txt")?);
    let mut equations = Vec::new();

    // Parse instructions into linear equations.
    for line in reader.lines() {
        let line = line?;
        let split: Vec<_> = line
            .split(&[' ', ','])
            .filter(|s| !s.is_empty())
            .collect();

        let equation = match split.as_slice() {
            // A = (x, y)
            [a, "is", "at", x, y] => Equation {
                terms: vec![(a.to_string(), 1.0)],
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            },

            // 2A - B - C = 0
            [a, "is", "between", b, "and", c] => Equation {
                terms: vec![
                    (a.to_string(), 2.0),
                    (b.to_string(), -1.0),
                    (c.to_string(), -1.0),
                ],
                x: 0.0,
                y: 0.0,
            },

            // A - B = (x, y)
            [a, "is", x, y, "from", b] => Equation {
                terms: vec![
                    (a.to_string(), 1.0),
                    (b.to_string(), -1.0),
                ],
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            },

            _ => continue,
        };

        equations.push(equation);
    }

    // Find every equation connected to X.
    let mut queue = VecDeque::from(["X".to_string()]);
    let mut visited = HashSet::new();
    let mut relevant = HashSet::new();

    while let Some(label) = queue.pop_front() {
        if !visited.insert(label.clone()) {
            continue;
        }

        for (i, equation) in equations.iter().enumerate() {
            if equation.terms.iter().any(|(name, _)| name == &label)
                && relevant.insert(i)
            {
                queue.extend(
                    equation.terms.iter().map(|(name, _)| name.clone())
                );
            }
        }
    }

    // Assign each label a matrix column.
    let mut labels: Vec<_> = visited.into_iter().collect();
    labels.sort();

    let indices: HashMap<_, _> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| (label.clone(), i))
        .collect();

    let n = labels.len();
    let m = relevant.len();

    // Construct augmented matrix with two RHS columns.
    let mut matrix = vec![vec![0.0; n + 2]; m];

    for (row, i) in relevant.into_iter().enumerate() {
        let equation = &equations[i];

        for (label, coefficient) in &equation.terms {
            matrix[row][indices[label]] += coefficient;
        }

        matrix[row][n] = equation.x;
        matrix[row][n + 1] = equation.y;
    }

    println!("Variables: {n}, Equations: {m}");

    // Gauss-Jordan elimination.
    const EPS: f64 = 1e-9;
    let mut pivot_row = 0;

    for col in 0..n {
        if pivot_row == m {
            break;
        }

        let pivot = (pivot_row..m)
            .max_by(|&a, &b| {
                matrix[a][col]
                    .abs()
                    .total_cmp(&matrix[b][col].abs())
            })
            .unwrap();

        if matrix[pivot][col].abs() < EPS {
            continue;
        }

        matrix.swap(pivot_row, pivot);

        // Normalize the pivot.
        let divisor = matrix[pivot_row][col];

        for value in &mut matrix[pivot_row] {
            *value /= divisor;
        }

        // Eliminate the column from every other row.
        for row in 0..m {
            if row == pivot_row {
                continue;
            }

            let factor = matrix[row][col];

            if factor.abs() < EPS {
                continue;
            }

            for j in col..n + 2 {
                matrix[row][j] -= factor * matrix[pivot_row][j];
            }
        }

        pivot_row += 1;
    }

    // Check for contradictory equations.
    for row in &matrix {
        if row[..n].iter().all(|v| v.abs() < EPS)
            && (row[n].abs() >= EPS || row[n + 1].abs() >= EPS)
        {
            println!("Inconsistent equations");
            return Ok(());
        }
    }

    // Extract the row that uniquely determines X.
    let target = indices["X"];

    for row in &matrix {
        if (row[target] - 1.0).abs() < EPS
            && (0..n).all(|j| j == target || row[j].abs() < EPS)
        {
            println!("X: {},{}", row[n], row[n + 1]);
            return Ok(());
        }
    }

    println!("Unable to uniquely resolve X");

    Ok(())
}