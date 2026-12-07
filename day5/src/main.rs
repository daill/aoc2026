use itertools::Itertools;
use std::arch::x86_64;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::io::{self};
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};
use regex::Regex;


fn read_from_file() -> (Vec<String>)  {
    let mut file = File::open("inputs");
    let result: Vec<String> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: Vec<String> = Vec::new();
            for line in lines {
                if let Ok(line) = line {
                    println!("{:?}", line);
                    result = line.split(" ").map(|s| s.to_string()).collect();
                }
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    (result)
}

fn convert_to_vec(num: u32) -> Vec<char> {
    let num_vec = num.to_string().chars().collect();
    num_vec
}

fn convert_to_num(num: Vec<char>) -> u32 {
    let number = num
        .into_iter()
        .map(|c| c.to_digit(10))
        .try_fold(0, |ans, i| i.map(|i| ans * 10 + i)).unwrap();
    number
}

fn decode_op(op: &String, result: u32) -> u32 {
    let mut res: u32 = result.clone();
    

    if (op.contains("/")) {
        if res != 0 {
            let re = Regex::new(r"\[/(?<num>\d+)\]").unwrap();
            let caps = re.captures(op).unwrap();
            res = res / &caps["num"].parse().unwrap();
        }
    } else  if (op.contains("*")) {
        if res != 0 {
            let re = Regex::new(r"\[\*(?<num>\d+)\]").unwrap();
            let caps = re.captures(op).unwrap();
            res = res * &caps["num"].parse().unwrap();
        }
    } else if (op.contains("->")) {
            let re = Regex::new(r"\[(?<num1>\d+)->(?<num2>\d+)]").unwrap();
            let caps = re.captures(op).unwrap();
            let mut num = convert_to_vec(res);
            let s: char = caps["num1"].chars().next().unwrap();
            let r: char = caps["num2"].chars().next().unwrap();

            for i in 0..num.len() {
                if num[i] == s {
                    num[i] = r;
                }
            }
            res = convert_to_num(num);
    } else if (op.contains("oct")) {
        res = format!("{res:o}").parse().unwrap();
    } else if (op.contains("bksp")) {
        let mut num = convert_to_vec(res);
        if num.len() == 1 {
            num[0] = '0';
        } else {
            num.remove(num.len()-1);
        }
        
        res = convert_to_num(num);
    }  else {
        let re = Regex::new(r"\[(?<num>\d+)\]").unwrap();
        let caps = re.captures(op).unwrap();
        if res != 0 {
            let mut new_num: Vec<char> = caps["num"].chars().collect();
            let mut num_vec = convert_to_vec(res);
            num_vec.append(&mut new_num);
            res = convert_to_num(num_vec);
        } else {
            res = caps["num"].parse().unwrap();
        }
    }
    //println!("decode {:?} {:?} {:?}", op, result, res);
    res
}

fn calc_ops(depth: u32,  ops: &Vec<String>, result: u32, path: Vec<String>, results: &mut HashSet<u32>) {
    println!("{:?} {:?}", depth, path);
    
    if depth <  3 {
    
        for o in ops {
            let mut res = result.clone();
            let mut p: Vec<String> = path.clone();
            p.push(o.clone());
            res = decode_op(o, res);
            results.insert(res);

            calc_ops(depth+1, ops, res, p.clone(), results);
        }
    } else {
        if result > 0 {
            results.insert(result);
            println!("path {:?} {:?}", path, result);
        }
    }
}


fn do_task_one(ops: &Vec<String>) {
    println!("{:?}", ops);
    let mut results: HashSet<u32> = HashSet::new();
    // start with whole numbers or 1->B

    for o in ops {
            let mut res = decode_op(o, 0);
            results.insert(res);
            let mut path: Vec<String> = Vec::new();
            path.push(o.clone());

            calc_ops(1,  ops, res, path.clone(), &mut results);
    }

    
    let sum: u32 = results.iter().sum();

    println!("{:?} {:?}", sum, results);
}

fn calc_ops_two(ops: &Vec<String>, results: &mut HashSet<u32>, max_depth: u32) {
    let mut queue: VecDeque<(u32, u32, Vec<String>)> = VecDeque::new(); // (depth, value, path)
    let mut visited: HashSet<u32> = HashSet::new();

    for o in ops {
        let res = decode_op(o, 0);
        if convert_to_vec(res).len() <= 4 {
            if visited.insert(res) {
                results.insert(res);
                if max_depth > 1 {
                    queue.push_back((1, res, vec![o.clone()]));
                }
            }
        }
    }

    while let Some((depth, current, path)) = queue.pop_front() {
        if depth >= max_depth {
            continue;
        }

        for o in ops {
            let res = decode_op(o, current);
            
            if convert_to_vec(res).len() > 4 {
                continue;
            }

            if visited.insert(res) {
                results.insert(res);
                let mut new_path = path.clone();
                new_path.push(o.clone());
                queue.push_back((depth + 1, res, new_path));
            }
        }
    }
}


fn do_task_two(ops: &Vec<String>) {
    let mut results: HashSet<u32> = HashSet::new();
    calc_ops_two(ops, &mut results, 50);  // hard cap at 20 operations
    let sum: u32 = results.iter().sum();
    println!("{:?}", sum);
}


fn main() {
    let mut inputs: Vec<String> = read_from_file();
    do_task_two(&inputs);
    // println!("{:?}", &inputs);
}

