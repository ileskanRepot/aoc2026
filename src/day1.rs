use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use std::fs::File;

pub fn is_inc(num1: i32, num2: i32) -> bool{
    return num1 < num2;
}
pub fn is_dec(num1: i32, num2: i32) -> bool{
    return num1 > num2;
}

pub fn day1(fname : String, order_func : impl Fn(i32, i32) -> bool, init_val:i32) -> String{
    let mut values: HashMap<i32, i32> = HashMap::<i32, i32>::new();
    
    // let fname = "input/day1small.txt";
    // let fname = "input/day1.txt";
    let file = File::open(fname).expect("Should have been able to read the file");
    let reader = BufReader::new(file);
    
    for line in reader.lines() {
        let line = line.expect("Should have been able to read the file");
        let xx: i32 = line
            .trim()
            .parse()
            .expect("Input not an integer");
        *values.entry(xx).or_insert(0) += 1;
    }
    
    let mut max1_val = init_val;
    let mut max2_val = init_val;
    let mut max3_val = init_val;
    let mut max1_id = 0;
    let mut max2_id = 0;
    let mut max3_id = 0;
    for (key, value) in &values {
        if order_func(max1_val, *value) {
            max3_val = max2_val;
            max3_id = max2_id;
            max2_val = max1_val;
            max2_id = max1_id;
    
            max1_val = *value;
            max1_id = *key;
        }
        else if order_func(max2_val, *value) {
            max3_val = max2_val;
            max3_id = max2_id;
            max2_val = *value;
            max2_id = *key;
        }
        else if order_func(max3_val, *value) {
            max3_val = *value;
            max3_id = *key;
        }
    }
    let ans = max1_id*max2_id*max3_id;
    // println!("Answer {max1_id} {max2_id} {max3_id} = {ans}");
    return ans.to_string();
}

pub fn part1(fname: String) -> String {
    let ans = day1(fname, is_inc, 0);
    return ans;
}

pub fn part2(fname: String) -> String {
    let ans = day1(fname, is_dec, i32::MAX);
    return ans;
}
