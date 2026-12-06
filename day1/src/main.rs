use itertools::Itertools;
use std::io::{self};
use std::ops::Mul;
use std::{fs::File, io::BufRead};

fn read_from_file() -> Vec<u32> {
    let mut file = File::open("inputs");
    let result: Vec<u32> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: Vec<u32> = Vec::new();
            for line in lines {
                if let Ok(line) = line {
                    let num = line.parse::<u32>().unwrap();
                    result.push(num);
                }
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    result
}

fn do_task_one(inputs: Vec<u32>) {
    let ma = inputs.iter().counts();
    let masorted: Vec<_> = ma.iter().sorted_by(|x,y| y.1.cmp(&x.1)).collect();
    println!("{:?}", masorted.get(0).unwrap().0.mul(**masorted.get(1).unwrap().0).mul(**masorted.get(2).unwrap().0));
}

fn do_task_two(inputs: Vec<u32>) {
    let ma = inputs.iter().counts();
    let masorted: Vec<_> = ma.iter().sorted_by(|x,y| x.1.cmp(&y.1)).collect();
    println!("{:?}", masorted.get(0).unwrap().0.mul(**masorted.get(1).unwrap().0).mul(**masorted.get(2).unwrap().0));
}



fn main() {
    let inputs: Vec<u32> = read_from_file();
    //do_task_one(inputs);
    do_task_two(inputs);
    // println!("{:?}", &inputs);
}
