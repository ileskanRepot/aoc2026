use std::fs::{ read_to_string };

pub fn len_n(start_len: usize, nn: usize) -> usize {
  return start_len + nn*(nn+1)/2;
}

pub fn len2round(_start_len: usize, _le: usize) -> usize {
  let start_len = _start_len as f64;
  let le = _le as f64;
  
  let upper: f64 = 1.0+(1.0-4.0*(-2.0*(le-start_len))).sqrt();
  let whole: f64 = upper/2.0;
  return whole.floor() as usize;
}

pub fn brute(seed: String, start_pass: usize, len_pass: usize) -> String {
  let mut pass = seed.clone();
  let mut nn = 0;

  while pass.len() < start_pass+len_pass {
    let new_peace: String = (&pass[(nn)..(2*(nn)+1)]).chars().rev().collect();
    pass.push_str(&new_peace);
    nn += 1;
  }
  return pass[(start_pass-1)..(start_pass+len_pass-1)].to_string().to_string();
}

pub fn get_prev(start_len: usize, num: usize) -> usize {
  let round = len2round(start_len, num);
  let last_round_end = len_n(start_len, round-1);
  let prev = 2*(round-1)-(num-last_round_end);
  return prev;
}

pub fn rec(start_len: usize, num: usize) -> usize {
  if num < start_len { return num; }
  return rec(start_len, get_prev(start_len, num))
}

pub fn part1(fname: String) -> String {
  let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
  let splitted: Vec<&str> = contents.split('\n').collect();
  let seed: String = splitted[0].split(' ').collect::<Vec<&str>>()[1].to_string();
  let start_pass: usize = splitted[1].split(' ').collect::<Vec<&str>>()[2].parse().expect("Should be int");
  let len_pass: usize = splitted[2].split(' ').collect::<Vec<&str>>()[2].parse().expect("Should be int");

  let pass = brute(seed, start_pass, len_pass);
  // println!("Pass {}", pass);

  return pass;
}

pub fn part2(fname: String) -> String {
  let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
  let splitted: Vec<&str> = contents.split('\n').collect();
  let seed: String = splitted[0].split(' ').collect::<Vec<&str>>()[1].to_string();

  let start_pass: usize = splitted[1].split(' ').collect::<Vec<&str>>()[2].parse::<usize>().expect("Should be int") + 100000000000000;
  let len_pass: usize = splitted[2].split(' ').collect::<Vec<&str>>()[2].parse().expect("Should be int");
  let seed_len = seed.len();

  let mut ret: Vec<char> = vec!['?'; len_pass];
  for ii in 0..len_pass {
    let ret_ret = rec(seed_len, start_pass-1+ii);
    let ret_ch = seed.clone().chars().nth(ret_ret).expect("Should be in arr");
    ret[ii] = ret_ch;
    // println!("ret_ch {}", ret_ch);
  }
  let ret_str: String = ret.iter().collect();

  return ret_str.to_string();
}

// pub fn part2(fname: String) -> String {
//   let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
//   // // println!("{:?}", contents);
//   let splitted = contents.split('\n');
//   return (-1).to_string();
// }