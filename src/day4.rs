use std::fs::{File};
use std::io::{BufRead, BufReader};

// use std::io::prelude::*;
// use std::cmp::{min};
// use std::collections::HashSet;

pub fn eq2(vec : &mut Vec<char>, _first1 : usize, last1 : usize, _first2 : usize, last2 : usize) -> bool {
  let mut first1 = _first1;
  let mut first2 = _first2;
  
  while (first1 != last1) && (first2 != last2) {
    if vec[first1] != vec[first2] {
      if vec[first1] == '?' {
        vec[first1] = vec[first2];
      } else if vec[first2] == '?' {
        vec[first2] = vec[first1];
      } else {
        return false;
      }
    }
    first1 += 1;
    first2 += 1;
  }
  return true;
}


pub fn check_would_work(vec : &mut Vec<char>, ii: usize) -> bool {
  let ma = vec.len().div_ceil(ii);
  for jj in 0..ma {
    let start_id_str = jj*ii;
    let end_id_str = if (jj+1)*ii < vec.len() { (jj+1)*ii } else { vec.len() };
    
    let end_id_start = ii;

    if !eq2(vec, start_id_str, end_id_str, 0, end_id_start) { 
      return false;
    };

  }
  return true;
}

pub fn would_work(vec_original : &Vec<char> ) -> i32 {
  
  for ii in 1..(vec_original.len()+1) {
    let mut vec = vec_original.clone();
    let ret = check_would_work(vec.as_mut(), ii);
    if ret {
      return ii as i32;
    }
  }

  return 0;
}

pub fn part1(fname: String) -> String {
  let file = File::open(fname).expect("Should have been able to read the file");
  let reader = BufReader::new(file);
  
  let mut su = 0;
  for line in reader.lines() {
    let line = line.expect("Should have been able to read the file");
    let letters: Vec<char> = line.chars().collect();
    let ret = would_work(&letters);
    su += ret;
  }

  return su.to_string()
}

pub fn part2(fname: String) -> String {
  let file = File::open(fname).expect("Should have been able to read the file");
  let reader = BufReader::new(file);
  let mut stri = String::new();
  let mut su = 0;
  for line in reader.lines() {
    let line = line.expect("Should have been able to read the file");
    stri.push_str(&line);
  }

  let letters: Vec<char> = stri.chars().collect();
  let ret = would_work(&letters);
  su += ret;

  return su.to_string();
}