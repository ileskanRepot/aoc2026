// use std::io::{BufRead, BufReader};
use std::fs::{File};
use std::io::prelude::*;

pub fn ch_to_pos(cc : char) -> i32 {
  return match cc {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => 10
  }
  // return 1;
}

// pub fn ch_to_pos_u8(cc : u8) -> i32 {
//   return match cc {
//     114 => 0,
//     111 => 1,
//     121 => 2,
//     103 => 3,
//     98 => 4,
//     118 => 5,
//     _ => 10
//   }
//   // return 1;
// }


pub fn part1(fname : String) -> String {
  let mut file = File::open(fname).expect("Should have been able to read the file");
  let mut contents = String::new();
  file.read_to_string(&mut contents).expect("Unable to read the file");

  let mut counter = 0;
  for cc in contents.chars() {
    // xx = (ch_to_pus(cc)-(counter %6)) %6
    let dist = ch_to_pos(cc) - counter;
    let tmp = (dist).rem_euclid(6);
    
    counter += if 0 == tmp { 6 } else {tmp};
    // println!("{cc}: ch num: {} counter: {} tmp: {}", ch_to_pos(cc), counter, tmp);
  }

  return counter.to_string();
}

pub fn part2(fname: String) -> String {
  let mut file = File::open(fname).expect("Should have been able to read the file");
  let mut contents = String::new();
  file.read_to_string(&mut contents).expect("Unable to read the file");

  let mut vec1:Vec<i32> = vec![0,0,0,0,0,0];
  for cc in contents.chars() {
    vec1[ch_to_pos(cc) as usize] += 1
  }

  let mut prev: i32 = 0;
  let mut count: i32 = 0;
  let nums:Vec<i32> = vec![0,5,4,3,2,1];
  for ii in nums {
    let pos = ii as usize;
    if vec1[pos] == 0 {
      continue;
    }
    let dist = ii - prev;
    let tmp = (dist).rem_euclid(6);
    
    count += if 0 == tmp { 6 } else {tmp};
    let tmp2:i32 = (vec1[pos]-1)*6;
    count += tmp2;
    prev = ii;
  }

  return count.to_string();
}