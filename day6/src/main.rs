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


fn do_task_one(ops: &Vec<String>) {





fn do_task_two(ops: &Vec<String>) {

}


fn main() {
    let mut inputs: Vec<String> = read_from_file();
    do_task_two(&inputs);
    // println!("{:?}", &inputs);
}

