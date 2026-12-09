use std::collections::{ HashMap };
use std::fs::read_to_string;

pub fn where_is(
  looking_for: String,
  at: &mut HashMap<String, (i32, i32)>,
  from: &mut HashMap<String, (String, (i32, i32))>,
  between: &mut HashMap<String, (String, String)>,
  extrapolate: &mut HashMap<String, (String, String)>
) -> (i32, i32) {
  // println!("{} {} {} {}", at.len(), from.len(), between.len(), extrapolate.len());
  if at.contains_key(&looking_for) {
    return at[&looking_for];
  } else if from.contains_key(&looking_for) {
    let name = from[&looking_for].0.clone();
    // println!("From {}", name);

    let xx_d = from[&looking_for].1.0;
    let yy_d = from[&looking_for].1.1;
    let ret = where_is(name, at, from, between, extrapolate);
    let xx_new = ret.0;
    let yy_new = ret.1;
    at.entry(looking_for).insert_entry((xx_new+xx_d, yy_new+yy_d));
    return (xx_new+xx_d, yy_new+yy_d);
  } else if between.contains_key(&looking_for) {
    let name0 = between[&looking_for].0.clone();
    let name1 = between[&looking_for].1.clone();
    // println!("Between {} {}", name0, name1);
    let ret0 = where_is(name0, at, from, between, extrapolate);
    let ret1 = where_is(name1, at, from, between, extrapolate);
    let new_xx = (ret0.0+ret1.0)/2;
    let new_yy = (ret0.1+ret1.1)/2;
    at.entry(looking_for).insert_entry((new_xx, new_yy));
    return (new_xx, new_yy);
  }
  // } else if extrapolate.contains_key(&looking_for) {
  //   let name0 = extrapolate[&looking_for].0.clone();
  //   let name1 = extrapolate[&looking_for].1.clone();
  //   println!("Extrapolate {} {}", name0, name1);
  //   let ret0 = where_is(name0, at, from, between, extrapolate);
  //   let ret1 = where_is(name1, at, from, between, extrapolate);
  //   let new_xx = ret1.0+ret1.0-ret0.0;
  //   let new_yy = ret1.1+ret1.1-ret0.1;
  //   at.entry(looking_for).insert_entry((new_xx, new_yy));
  //   return (new_xx, new_yy);
  // }

  return (0, 0);
}

pub fn part1(fname: String) -> String {
  let at_str: String = String::from("at");
  let from_str: String = String::from("from");
  let between_str: String = String::from("between");
  let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
  // // println!("{:?}", contents);
  let splitted = contents.split('\n');
  let mut at: HashMap<String, (i32, i32)> = HashMap::new();
  let mut from: HashMap<String, (String, (i32, i32))> = HashMap::new();
  let mut between: HashMap<String, (String, String)> = HashMap::new();
  let mut extrapolate: HashMap<String, (String, String)> = HashMap::new();

  for line in splitted {
    let splitted_line_str : Vec<&str> = line.split(' ').collect();
    let name: String = splitted_line_str[0].to_string();
    if splitted_line_str[2] == at_str {
      let coords: Vec<&str> = splitted_line_str[3].split(',').collect();
      let xx: i32 = coords[0].parse().expect("Wasn't a number");
      let yy: i32 = coords[1].parse().expect("Wasn't a number");
      at.entry(name).insert_entry((xx, yy));
    } else if splitted_line_str[3] == from_str {
      let coords: Vec<&str> = splitted_line_str[2].split(',').collect();
      let xx: i32 = coords[0].parse().expect("Wasn't a number");
      let yy: i32 = coords[1].parse().expect("Wasn't a number");
      from.entry(name.clone()).insert_entry((splitted_line_str[4].to_string(), (xx, yy)));
      // from.entry(splitted_line_str[4].to_string()).insert_entry((name.clone(), (-xx, -yy)));
    } else if splitted_line_str[2] == between_str {
      between.entry(name).insert_entry((splitted_line_str[3].to_string(), splitted_line_str[5].to_string()));
    } 
  }
  // println!("{:?}", at);
  // println!("{:?}", from);
  // println!("{:?}", between);
  let shovel_pos = where_is(String::from("SHOVEL"), &mut at, &mut from, &mut between, &mut extrapolate);
  // println!("{:?}", shovel_pos);

  return format!("{},{}", shovel_pos.0, shovel_pos.1);
}

pub fn part2(_fname: String) -> String {
  // let at_str: String = String::from("at");
  // let from_str: String = String::from("from");
  // let between_str: String = String::from("between");
  // let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();

  // let splitted = contents.split('\n');
  // let mut at: HashMap<String, (i32, i32)> = HashMap::new();
  // let mut from: HashMap<String, (String, (i32, i32))> = HashMap::new();
  // let mut between: HashMap<String, (String, String)> = HashMap::new();
  // let mut extrapolate: HashMap<String, (String, String)> = HashMap::new();
  
  // for line in splitted {
  //   let splitted_line_str : Vec<&str> = line.split(' ').collect();
  //   let name: String = splitted_line_str[0].to_string();
  //   if splitted_line_str[2] == at_str {
  //     let coords: Vec<&str> = splitted_line_str[3].split(',').collect();
  //     let xx: i32 = coords[0].parse().expect("Wasn't a number");
  //     let yy: i32 = coords[1].parse().expect("Wasn't a number");
  //     at.entry(name).insert_entry((xx, yy));
  //   } else if splitted_line_str[3] == from_str {
  //     let coords: Vec<&str> = splitted_line_str[2].split(',').collect();
  //     let xx: i32 = coords[0].parse().expect("Wasn't a number");
  //     let yy: i32 = coords[1].parse().expect("Wasn't a number");
  //     from.entry(name.clone()).insert_entry((splitted_line_str[4].to_string(), (xx, yy)));
  //     from.entry(splitted_line_str[4].to_string()).insert_entry((name.clone(), (-xx, -yy)));
  //   } else if splitted_line_str[2] == between_str {
  //     let name0 = splitted_line_str[3].to_string();
  //     let name1 = splitted_line_str[5].to_string();
  //     let name_between = name;
  //     between.entry(name_between.clone()).insert_entry((name0.clone(), name1.clone()));
  //     extrapolate.entry(name1.clone()).insert_entry((name0.clone(), name_between.clone()));
  //     extrapolate.entry(name0.clone()).insert_entry((name1.clone(), name_between.clone()));      
  //   } 
  // }

  // println!("{:?}", at);
  // println!("{:?}", from);
  // println!("{:?}", between);
  return (-1).to_string();
  // let shovel_pos = where_is(String::from("X"), &mut at, &mut from, &mut between, &mut extrapolate);
  // println!("{:?}", shovel_pos);
  // return ()
  // return format!("{},{}", shovel_pos.0, shovel_pos.1);
}