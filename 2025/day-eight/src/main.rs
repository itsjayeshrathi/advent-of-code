use std::{cmp::Reverse, collections::BinaryHeap, env, fs, io};

type Key = u32;
type Value = ((u32, u32, u32), (u32, u32, u32));

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let _total_no_circuits: u32 = args[2].parse().expect("number is expected");
    read_my_file(&file_path)?;
    let data = fs::read_to_string(file_path)?;
    let mut grid: Vec<(u32, u32, u32)> = Vec::new();
    for raw in data.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut iter = line.split(",");
        let position: (u32, u32, u32) = (
            iter.next().unwrap().parse().unwrap(),
            iter.next().unwrap().parse().unwrap(),
            iter.next().unwrap().parse().unwrap(),
        );
        grid.push(position);
    }

    //println!("{:?}", grid);

    let mut junctions = get_min_distances(grid);
    //let power = make_circuits(&mut junctions, total_no_circuits);
    while let Some(std::cmp::Reverse((dist, (p, q)))) = junctions.pop() {
        println!("dist={}  p={:?}  q={:?}", dist, p, q);
    }

    Ok(())
}

fn _make_circuits(
    junctions: &mut BinaryHeap<Reverse<(Key, Value)>>,
    total_no_circuits: u32,
) -> u128 {
    for i in 0..total_no_circuits {
        let junction = junctions.pop();
    }
    0
}

fn get_min_distances(grid: Vec<(u32, u32, u32)>) -> BinaryHeap<Reverse<(Key, Value)>> {
    let n = grid.len();
    let mut heap: BinaryHeap<Reverse<(Key, Value)>> = BinaryHeap::new();
    for i in 0..n {
        for j in i + 1..n {
            let p = grid[i];
            let q = grid[j];
            let distance = get_euclidean_distance_int(p, q);
            heap.push(std::cmp::Reverse((distance as u32, (p, q))));
        }
    }
    heap
}

fn get_euclidean_distance_int(p: (u32, u32, u32), q: (u32, u32, u32)) -> usize {
    let dx = p.0 as isize - q.0 as isize;
    let dy = p.1 as isize - q.1 as isize;
    let dz = p.2 as isize - q.2 as isize;
    let sum = dx * dx + dy * dy + dz * dz;
    usize::isqrt(sum as usize)
}

fn read_my_file(file_path: &str) -> std::io::Result<()> {
    let metadata = fs::metadata(file_path)?;
    println!("File size: {}", metadata.len());
    Ok(())
}
