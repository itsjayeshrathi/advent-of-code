use std::fs;

fn main() {
    let txt = fs::read_to_string("file.txt").unwrap();

    let grid: Vec<Vec<char>> = txt.lines().map(|line| line.chars().collect()).collect();


    // part one
    let rows = grid.len();
    let cols = grid[0].len();

    let mut count = 0;
    for r1 in 0..rows {
        for r2 in (r1 + 1)..rows {
            let d = r2 - r1;
            {
                for c in 0..cols.saturating_sub(d) {
                    if grid[r1][c] == '#'
                        && grid[r1][c + d] == '#'
                        && grid[r2][c] == '#'
                        && grid[r2][c + d] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{}", count);
}
