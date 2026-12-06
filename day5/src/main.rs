use itertools::Itertools;
use std::arch::x86_64;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self};
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};
use regex::Regex;


fn read_from_file() -> (Vec<String>)  {
    let mut file = File::open("test");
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
        if res != 0 {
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
        }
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
    println!("decode {:?} {:?} {:?}", op, result, res);
    res
}

fn calc_ops(depth: u32, op: &String, ops: &Vec<String>, result: u32, path: Vec<String>) -> u32 {
    
    if depth < 3 {
        for o in ops {
            let mut res = result.clone();
            let mut p: Vec<String> = path.clone();
            p.push(o.clone());
            if (depth != 0) {
                res = decode_op(o, res);
            }
            calc_ops(depth+1, o, ops, res, p);
        }
    } else {
        if result > 0 {
            println!("path {:?} {:?}", path, result);
        }
        return result
    }

    0
}


fn do_task_one(ops: &Vec<String>) {
    println!("{:?}", ops);
    // start with whole numbers or 1->B
    
    let path: Vec<String> = Vec::new();
    calc_ops(0, &"root".to_string(), &ops, 0, path.clone());
    
}


fn do_task_two(ops: Vec<String>) {

}



fn main() {
    let mut inputs: Vec<String> = read_from_file();
    do_task_one(&inputs);
    // println!("{:?}", &inputs);
}
