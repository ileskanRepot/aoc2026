use std::fs::{File};
use std::io::prelude::*;
use std::cmp::{min};
use std::collections::HashSet;

pub fn part1(fname: String) -> String {
  let mut file = File::open(fname).expect("Should have been able to read the file");
  let mut contents = String::new();
  file.read_to_string(&mut contents).expect("Unable to read the file");
  contents = contents.trim().to_string();

  let lines_split = contents.split("\n");
  let height = lines_split.clone().count();
  let width = lines_split.clone().collect::<Vec<&str>>()[0].len();

  let mut inpt:Vec<Vec<char>> = vec![vec![' '; width]; height];

  for (ys,line) in lines_split.enumerate() {
    for (xs,ch) in line.chars().enumerate() {
      inpt[ys][xs] = ch;
    }
  }
  
  let mut count = 0;
  for yy in 0..height {
    for xx in 0..width {
      if inpt[yy][xx] == '.' { continue; }
      
      let ma = min(height-yy, width-xx);
      for dd in 1..ma {
        if inpt[yy][xx+dd] == '.' { continue; }
        if inpt[yy+dd][xx] == '.' { continue; }
        if inpt[yy+dd][xx+dd] == '.' { continue; }
        count += 1;
      }
    }
    // println!("");
    
  }
  return count.to_string();
}

pub fn part2(fname: String) -> String {
  let mut file = File::open(fname).expect("Should have been able to read the file");
  let mut contents = String::new();
  file.read_to_string(&mut contents).expect("Unable to read the file");
  contents = contents.trim().to_string();

  let lines_split = contents.split("\n");
  // let height = lines_split.clone().count();
  // let width = lines_split.clone().collect::<Vec<&str>>()[0].len();

  let mut trees_vec:Vec<(i32, i32)> = Vec::new();
  let mut trees_set:HashSet<(i32, i32)> = HashSet::new();
  for (yy,line) in lines_split.enumerate() {
    for (xx,ch) in line.chars().enumerate() {
      if ch == '.' { continue; }
      trees_vec.push((xx as i32, yy as i32));
      trees_set.insert((xx as i32, yy as i32));
    }
  }
  
  let mut count = 0;
  for ii in 0..trees_vec.len() {
    let tree0 = &trees_vec[ii];
    for jj in (ii+1)..trees_vec.len() {
      let tree1 = &trees_vec[jj];
      let dx = tree0.0 - tree1.0;
      let dy = tree0.1 - tree1.1;
      let tree3 = (tree0.0 + dy, tree0.1 - dx);
      let tree4 = (tree1.0 + dy, tree1.1 - dx);

      if !trees_set.contains(&tree3) { continue; };
      if !trees_set.contains(&tree4) { continue; };

      count += 1;
    }
  }
  count /= 2;
  return count.to_string();
}