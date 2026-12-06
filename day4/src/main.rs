use itertools::Itertools;
use std::arch::x86_64;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self};
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};


fn read_from_file() -> (Vec<String>)  {
    let mut file = File::open("inputs");
    let result: Vec<String> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: Vec<String> = Vec::new();
            for line in lines {
                if let Ok(line) = line {
                    println!("{:?}", line);
                    result.push(line.clone());
                }
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    (result)
}



fn do_task_one(barcodes: Vec<String>) {
    let mut sum = 0;
    for mask in barcodes {
        print!("{:?}", mask);
        // find indexes of 
        let mut mask_char: Vec<char> = mask.chars().collect::<Vec<char>>();
        let mut qc = mask_char.iter().filter(|c: &&char| **c != '?').count();
        if (qc <= 1) {
            println!("{:?} {:?}", mask, 1);
            sum += 1;
            continue;
        }
        
        for i in 1..mask.len()+1 {
            let mut valid = true;
            let mut bin: Vec<char> = vec!['0'; mask.len()];

            for (j, ch) in mask_char.iter().enumerate() {
                if ch != &'?' {
                    let r = j % i;
                    if bin[r] != '0' && bin[r] != *ch {
                        valid = false;
                        break;
                    }
                    bin[r] = *ch;
                }
            }
            if valid {
                println!("{:?} {:?}", bin, i);
                sum += i;
                break;
            }
        }
    }
    println!("{:?}", sum);
}


fn do_task_two(barcodes: Vec<String>) {
    let mut sum = 0;

    let mask = barcodes.join("");

    print!("{:?}", mask);
    // find indexes of 
    let mut mask_char: Vec<char> = mask.chars().collect::<Vec<char>>();
    
    for i in 1..mask.len()+1 {
        let mut valid = true;
        let mut bin: Vec<char> = vec!['0'; mask.len()];

        for (j, ch) in mask_char.iter().enumerate() {
            if ch != &'?' {
                let r = j % i;
                if bin[r] != '0' && bin[r] != *ch {
                    valid = false;
                    break;
                }
                bin[r] = *ch;
            }
        }
        if valid {
            println!("{:?} {:?}", bin, i);
            sum += i;
            break;
        }
    }
    
    println!("{:?}", sum);
}



fn main() {
    let mut inputs: Vec<String> = read_from_file();
    do_task_two(inputs);
    // println!("{:?}", &inputs);
}
