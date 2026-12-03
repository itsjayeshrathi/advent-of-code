use std::{collections::HashMap, fs};

fn main() {
    let txt = fs::read_to_string("file.txt").unwrap();
    let mut count = 0;

    // println!("{:?}", pattern);

    //part one
    //let pattern = "roygbv".repeat(1500);
    // let mut last_idx = 0;
    // if !txt.ends_with('\n') && !pattern.ends_with('\n') {
    //     let mut txt_chars = txt.chars().peekable();

    //     for (i, c) in pattern.chars().enumerate().skip(1) {
    //         if txt_chars.peek() == Some(&c) {
    //             txt_chars.next();
    //             count += i - last_idx;
    //             last_idx = i;
    //         }
    //     }
    // }

    //part two
    let pattern = "roygbv"; 
    let mut freq_map: HashMap<char, i32> = HashMap::new();

    for ch in txt.trim().chars() {
        freq_map.entry(ch).and_modify(|key| *key += 1).or_insert(1);
    }

    for (key, val) in freq_map.iter() {
        if *key == 'r' {
            count = count + (val * 6);
        } else {
            count = count + (val - 1) * 6;
        }
    }
    freq_map.iter().is_sorted_by()
    println!("{:?}", freq_map);
}
