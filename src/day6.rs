use std::collections::{ HashMap, HashSet };
use std::fs::read_to_string;

pub fn check_one(xx: usize, yy: usize, xx_to_check: usize, yy_to_check: usize, width: usize, to_check: &mut HashSet<i32>, graph: &HashMap<i32, Vec<i32>>, completed: &mut Vec<i32>) -> i32 {
  let mut now_using = -1;
  for corner in to_check.iter() {
    if graph[&corner].contains(&completed[yy_to_check*width + xx_to_check]) {
      completed[yy*width + xx] = *corner;
      now_using = *corner;
      break;
    }
  }
  if now_using == -1 { println!("WÖÖ {:?}", to_check); }
  to_check.remove(&now_using);
  return now_using
}

pub fn check_two(xx: usize, yy: usize, xx_to_check: usize, yy_to_check: usize, width: usize, to_check: &mut HashSet<i32>, graph: &HashMap<i32, Vec<i32>>, completed: &mut Vec<i32>) -> i32 {
  let mut now_using = -1;
  for corner in to_check.iter() {
    if graph[&corner].contains(&completed[yy*width + xx_to_check]) && graph[&corner].contains(&completed[yy_to_check*width + xx]) {
      completed[yy*width + xx] = *corner;
      now_using = *corner;
      break;
    }
  }
  if now_using == -1 { println!("WÖÖ {:?}", to_check); }
  to_check.remove(&now_using);
  return now_using
}

// pub fn print_table(completed: &Vec<i32>, width: usize) {
//   for yy in 0..width {
//     for xx in 0..width {
//       print!("{:>4} ", completed[yy*width + xx]);
//     }
//     println!("");
//   }
// }

pub fn create_map(fname: String) -> Vec<i32> {
  let contents: String = read_to_string(fname).expect("Should have been able to read the file").trim().to_string();
  // // println!("{:?}", contents);
  let splitted = contents.split('\n');
  let mut graph : HashMap<i32, Vec<i32>> = HashMap::new();
  for line in splitted {
    let splitted_line_str : Vec<&str> = line.split('-').collect();
  
    let first: i32 = splitted_line_str[0].parse().expect("Not a int");
    for num_stri in splitted_line_str[1].split(",") {
      let num: i32 = num_stri.parse().expect("Not a int");
      graph.entry(first).or_insert(Vec::new()).push(num);
      graph.entry(num).or_insert(Vec::new()).push(first);
    }
  }
  // println!("{:?} {}", graph, graph.len());
  
  let mut corners: HashSet<i32> = HashSet::new(); 
  let mut edges: HashSet<i32> = HashSet::new(); 
  let mut middles: HashSet<i32> = HashSet::new();
  
  for (num, neigh) in &graph {
    if neigh.len() == 2 { corners.insert(*num); }
    else if neigh.len() == 3 { edges.insert(*num); }
    else { middles.insert(*num); }
  }
  
  // println!("Corners {:?}", corners);
  // println!("Edges   {:?}", edges);
  // println!("Middles {:?}", middles);
  
  let mut completed: Vec<i32> = vec![-1; graph.len()];
  let width = graph.len().isqrt();
  for yy in 0..width {
    for xx in 0..width {
      if yy == 0 && xx == 0 {
        completed[yy*width + xx] = *corners.iter().next().expect("This should have");
        corners.remove(&completed[yy*width + xx]);
      } else if yy == 0 && xx == width -1 {
        check_one(xx, yy, xx-1, yy, width, &mut corners, &graph, &mut completed);
      } else if yy == width -1 && xx == 0 {
        check_one(xx, yy, xx, yy-1, width, &mut corners, &graph, &mut completed);
      } else if yy == 0 {
        check_one(xx, yy, xx-1, yy, width, &mut edges, &graph, &mut completed);
      } else if xx == 0 {
        check_one(xx, yy, xx, yy-1, width, &mut edges, &graph, &mut completed);
      } else if yy == width -1 && xx == width -1 {
        check_two(xx, yy, xx-1, yy-1, width, &mut corners, &graph, &mut completed);
      } else if yy == width -1 {
        check_two(xx, yy, xx-1, yy-1, width, &mut edges, &graph, &mut completed);
      } else if xx == width -1 {
        check_two(xx, yy, xx-1, yy-1, width, &mut edges, &graph, &mut completed);
      } else {
        check_two(xx, yy, xx-1, yy-1, width, &mut middles, &graph, &mut completed);
      }
    }
  }
  
  // print_table(&completed, width);
  return completed;
}

pub fn mirror(completed: &Vec<i32>, width: usize) -> Vec<i32> {
  let mut new_vec = completed.clone();
  for yy in 0..width {
    for xx in 0..width {
      new_vec[xx*width +yy] = completed[yy*width +xx];
    }
  }
  return new_vec;
}

pub fn rot90(completed: &Vec<i32>, width: usize) -> Vec<i32> {
  let mut new_vec = completed.clone();
  for yy in 0..width {
    for xx in 0..width {
      let xx_new = width-yy-1; 
      let yy_new = xx;
      new_vec[yy_new*width +xx_new] = completed[yy*width +xx];
    }
  }
  return new_vec;
}

pub fn part1(fname: String) -> String {
  let completed: Vec<i32> = create_map(fname);
  let width = completed.len().isqrt();
  return completed[(width/2)*width+width/2].to_string();
}

pub fn part2(fname: String) -> String {
  let completed: Vec<i32> = create_map(fname);
  let width = completed.len().isqrt();
  let rote90  = rot90(&completed, width);
  let rote180 = rot90(&rote90, width);
  let rote270 = rot90(&rote180, width);
  let mcomp = mirror(&completed, width);
  let mrote90 = rot90(&mcomp, width);
  let mrote180 = rot90(&mrote90, width);
  let mrote270 = rot90(&mrote180, width);
  
  // print_table(&completed, width);
  // let e1s = (11,20);
  // let e2s = (10,22);
  // let e3s = (12,20);
  // let search_for = 7;
  let e1s = (47,30);
  let e2s = (29,59);
  let e3s = (56,35);
  let search_for = 2026;
  for ele in [&completed, &rote90, &rote180, &rote270, &mcomp, &mrote90, &mrote180, &mrote270]{
    let idx1 = ele.iter().position(|n| *n == 1).expect("Not found");
    let x1 = (idx1 % width) as i32;
    let y1 = (idx1 / width) as i32;
    let idx2 = ele.iter().position(|n| *n == 2).expect("Not found");
    let x2 = (idx2 % width) as i32;
    let y2 = (idx2 / width) as i32;
    let idx3 = ele.iter().position(|n| *n == 3).expect("Not found");
    let x3 = (idx3 % width) as i32;
    let y3 = (idx3 / width) as i32;

    if ((x1 - x2 == e1s.0 - e2s.0) && (y1 - y2 == e1s.1 - e2s.1)) &&
       ((x2 - x3 == e2s.0 - e3s.0) && (y2 - y3 == e2s.1 - e3s.1)) &&
       ((x1 - x3 == e1s.0 - e3s.0) && (y1 - y3 == e1s.1 - e3s.1)) { 
        let xdiff = e1s.0 - x1;
        let ydiff = e1s.1 - y1;
        let idx = ele.iter().position(|n| *n == search_for).expect("Not found") as i32;
        let xpos = xdiff+idx%(width as i32);
        let ypos = ydiff+idx/(width as i32);
        return format!("{},{}", xpos, ypos)
    }
  }
  return (-1).to_string();
}