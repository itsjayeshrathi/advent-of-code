use std::{collections::HashMap, fs};

fn main() {
    let txt = fs::read_to_string("file.txt").unwrap();
    let nums: Vec<i32> = txt
        .lines()
        .into_iter()
        .map(|x| x.parse().unwrap())
        .collect();

    let frequencies = nums.iter().copied().fold(HashMap::new(), |mut map, val| {
        map.entry(val).and_modify(|frq| *frq += 1).or_insert(1);
        map
    });

    let mut counter = frequencies.iter().collect::<Vec<_>>();

    counter.sort_by_key(|entry| entry.1);

    println!("{:?}", counter);

    // first part
    // let mut rev = counter.iter().rev();
    // let (first, second, third) = (rev.next(), rev.next(), rev.next());

    // second part
    let (first, second, third) = (
        counter[0], counter[1], counter[2]
    );
    
    print!("{:?}", (first.0 * second.0 * third.0));
}
