use std::{ collections::HashSet, fs::read_to_string };

// [9] [*9] [/2] [1->9] [oct] [bksp]

pub fn oct(num : i64) -> i64 {
  let mut num_mut = num;
  
  let mut ret = 0;
  for ii in (0..15).rev() {
    let thing = 8i64.pow(ii);
    ret *= 10;
    ret += num_mut / thing;
    num_mut %= thing
  }
  return ret;
}

pub fn push_val(num : i64, val : i64) -> i64 {
  return num*10 + val;
}

pub fn change(num : i64, from : i64, to : i64) -> i64 {
  let mut num_mut = num;
  let mut ret = 0;

  let mut is_already = false;
  for ii in (0..15).rev() {
    let thing = 10i64.pow(ii);
    let digit = num_mut / thing;
    if digit != 0 { is_already = true; };
    ret *= 10;
    if digit == from && (is_already || ii == 0) { 
      ret += to; 
    } else { 
      ret += digit; 
    };

    num_mut %= thing
  }
  return ret;
}

pub fn rec_part1(
  original_num : i64,
  left : i64,
  numbers : &mut HashSet<i64>,
  add_nums : &Vec<i64>,
  div_nums : &Vec<i64>,
  mult_nums : &Vec<i64>,
  change_nums : &Vec<(i64, i64)>
) {
  if left == 0 { return; }
  for num in add_nums.iter() {
    let ret = push_val(original_num, *num);
    numbers.insert(ret);
    rec_part1(ret, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for num in mult_nums.iter() {
    numbers.insert(original_num * num);
    rec_part1(original_num * num, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for num in div_nums.iter() {
    numbers.insert(original_num / num);
    rec_part1(original_num / num, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for nums in change_nums.iter() {
    let ret = change(original_num, nums.0, nums.1);
    numbers.insert(ret);
    rec_part1(ret, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
  }

  let ret1 = oct(original_num);
  numbers.insert(ret1);
  rec_part1(ret1, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
  
  let ret2 = original_num/10;
  numbers.insert(ret2);
  rec_part1(ret2, left - 1, numbers, add_nums, div_nums, mult_nums, change_nums);
}

pub fn rec_part2(
  original_num : i64,
  left : i64,
  numbers : &mut HashSet<i64>,
  add_nums : &Vec<i64>,
  div_nums : &Vec<i64>,
  mult_nums : &Vec<i64>,
  change_nums : &Vec<(i64, i64)>
) {
  for num in add_nums.iter() {
    let ret = push_val(original_num, *num);
    if numbers.contains(&ret) { continue; };
    if ret >= 10_000 { continue; }
    numbers.insert(ret);
    rec_part2(ret, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for num in mult_nums.iter() {
    let ret = original_num * num;
    if numbers.contains(&ret) { continue; };
    if ret >= 10_000 { continue; }
    numbers.insert(ret);
    rec_part2(original_num * num, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for num in div_nums.iter() {
    let ret = original_num / num;
    if numbers.contains(&ret) { continue; };
    if ret >= 10_000 { continue; }
    numbers.insert(ret);
    rec_part2(original_num / num, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
  for nums in change_nums.iter() {
    let ret = change(original_num, nums.0, nums.1);
    if numbers.contains(&ret) { continue; };
    if ret >= 10_000 { continue; }
    numbers.insert(ret);
    rec_part2(ret, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  }

  let ret1 = oct(original_num);
  if !numbers.contains(&ret1) && ret1 < 10_000 { 
    numbers.insert(ret1);
    rec_part2(ret1, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  };
  
  let ret2 = original_num/10;
  if !numbers.contains(&ret2) && ret2 < 10_000 {
    numbers.insert(ret2);
    rec_part2(ret2, left, numbers, add_nums, div_nums, mult_nums, change_nums);
  }
}

pub fn day5(fname: String, func: impl Fn(i64, i64, &mut HashSet<i64>, &Vec<i64>, &Vec<i64>, &Vec<i64>, &Vec<(i64, i64)>)) -> String {
  let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
  // println!("{:?}", contents);
  let splitted = contents.split(' ');
  let mut add_nums: Vec<i64> = Vec::new();
  let mut div_nums: Vec<i64> = Vec::new();
  let mut mult_nums: Vec<i64> = Vec::new();
  let mut change_nums: Vec<(i64, i64)> = Vec::new();
  for ch in splitted {
    if ch == "[oct]" {
    } else if ch == "[bksp]" {
    } else if ch.chars().nth(1).expect("Not long enough") == '*' {
      mult_nums.push(ch.chars().nth(2).expect("Not long enough").to_digit(10).expect("Not a number") as i64);
    } else if ch.chars().nth(1).expect("Not long enough") == '/' {
      div_nums.push(ch.chars().nth(2).expect("Not long enough").to_digit(10).expect("Not a number") as i64);
    } else if ch.chars().nth(2).expect("Not long enough") == '-' {
      let inpt = (
        ch.chars().nth(1).expect("Not long enough").to_digit(10).expect("Not a number") as i64, 
        ch.chars().nth(4).expect("Not long enough").to_digit(10).expect("Not a number") as i64
      );
      change_nums.push(inpt);
    } else {
      add_nums.push(ch.chars().nth(1).expect("Not long enough").to_digit(10).expect("Not a number") as i64);
    }
  }
  // println!("Add: {:?}", add_nums);
  // println!("Div: {:?}", div_nums);
  // println!("Mult: {:?}", mult_nums);
  // println!("Change: {:?}", change_nums);

  let mut numbers: HashSet<i64> = HashSet::new();
  func(0, 3, &mut numbers, &add_nums, &div_nums, &mult_nums, &change_nums);
  let mut sum = 0;
  for ele in numbers.iter() {
    sum += ele;
  }
  // println!("Numbers: {:?} (len: {}) sum: {}", numbers, numbers.len(), sum);

  return sum.to_string();
}


pub fn part1(fname: String) -> String {
  return day5(fname, rec_part1);
}

pub fn part2(fname: String) -> String {
  return day5(fname, rec_part2);
}