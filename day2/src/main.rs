use itertools::Itertools;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self};
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};


fn read_from_file() -> (Vec<char>, Vec<char>)  {
    let waypoints = "roygbv".chars().collect();
    let mut file = File::open("inputs");
    let result: Vec<char> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: Vec<char> = Vec::new();
            for line in lines {
                if let Ok(line) = line {
                    println!("{:?}", line);
                    result = line.chars().collect();
                }
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    (result, waypoints)
}

fn do_task_one(prog: Vec<char>, waypoint: Vec<char>) {
    println!("{:?}", prog);
    let mut count = 0;
    let mut counter = 0;
    let mut prev = 0;
    prog.iter().for_each(|c: &char| {
        
        counter = prev;
        
        while true {
            counter += 1;
            count += 1;
            if counter > 5 {
                counter = 0;
            } 
            if c == waypoint.get(counter).unwrap() {
                if counter > 5 {
                    counter = 0;
                } 
                prev = counter;
                break;
            }
            
        }
    });

    println!("{:?}", count);
}

fn consume_operation(prog: &mut Vec<char>, start: &char, first: bool) -> (char, u32, Vec<char>) {
    let mut wayhash: HashMap<char, u32> = HashMap::from([('r', 1), ('o', 2),('y', 3),('g', 4),('b', 5),('v', 6)]);
    let result: (char, u32, Vec<char>) = ('x', 0, Vec::new());
    let mut dist: u32 = 0;
    let mut index = 0;
    for j in 0..prog.len() {
        let c2 = prog.get(j).unwrap();
        let mut lo_di: u32 = 0;
        let a: &u32 = wayhash.get(start).unwrap();
        let b: &u32 = wayhash.get(c2).unwrap();
        //println!("{:?}{:?} {:?} {:?}", a,b, start, c2);
        if a == b {
            if !first {
                prog.swap_remove(j);
            }
            return (start.clone(), 6, prog.clone());
        } else if a < b {
            lo_di = b - a;
        } else {
            lo_di = 6 - a + b;
        }

        if lo_di > dist {
            dist = lo_di;
            index = j;
        }

    }
    let ret_c = prog.get(index).unwrap().clone();
    if !first {
        prog.swap_remove(index);
    }
    (ret_c, dist, prog.clone())
}

fn do_task_two(prog: &mut Vec<char>, waypoint: Vec<char>) {
    let mut new_prog: Vec<char> = Vec::new();
    let mut c = 'r';
    let mut total_dist = 0;
    let mut first = true;
    
    while true {
        let res = consume_operation(prog, &c, first);
        if first {
            first = false;
        } else {
            new_prog.push(res.0.clone());
            total_dist += res.1;
        }
        
        c = res.0.clone();
        *prog = res.2;
        //println!("{:?} {:?} {:?} {:?}", prog, total_dist, new_prog, res.1);
        
        if prog.len() == 0 {
            break;
        }
    }

    println!("{:?} {:?}", total_dist, new_prog);
    
}



fn main() {
    let mut inputs: (Vec<char>, Vec<char>) = read_from_file();
    do_task_two(&mut inputs.0, inputs.1);
    // println!("{:?}", &inputs);
}
