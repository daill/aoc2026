use itertools::Itertools;
use std::arch::x86_64;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self};
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};


fn read_from_file() -> (Vec<(u32, u32)>, u32, u32)  {
    let mut file = File::open("inputs");
    let mut linecount:u32 = 0;
    let mut colcount: u32 = 0;
    let result: Vec<(u32, u32)> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: Vec<(u32, u32)> = Vec::new();
            for line in lines {
                if let Ok(line) = line {
                    colcount = line.len() as u32;
                    println!("{:?}", line);
                    line.chars().enumerate().for_each(|c| if c.1 == '#' { result .push((linecount, c.0 as u32));});
                }
                linecount += 1;
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    (result, linecount, colcount)
}



fn do_task_one(map: &Vec<(u32, u32)>, height: u32, width: u32) {
    println!("{:?}", map);
    let mut count = 0;

    for p in map {
        // check for horizontal neighbor
        
        let mut w: u32 = p.0+1;
        let mut h: u32 = p.1+1;
        while true {
            if w < width && h < height {
                if map.contains(&(w, p.1)) && map.contains(&(w, h)) && map.contains(&(p.0, h)) {
                    count += 1;
                }
            } else {
                break;
            }
            w += 1;
            h += 1;
        }
    }

    println!("{:?}", count);
}


fn do_task_two(map: &Vec<(u32, u32)>, height: u32, width: u32) {
    println!("{:?}", map);
    let mut count = 0;

    for p in map {
        // other 3 corners of a (possibly rotated) square:
        // (a,b), (-b,a), (a-b, a+b)
        for a in 1..height {
            for b in 0..width {
                let r = p.0 as i64;
                let c = p.1 as i64;
                let a = a as i64;
                let b = b as i64;

                let c1 = (r + a, c + b);
                let c2 = (r - b, c + a);
                let c3 = (r + a - b, c + a + b);

                let in_bounds = |rc: (i64, i64)| {
                    (0..height as i64).contains(&rc.0)
                        && (0..width as i64).contains(&rc.1)
                };

                if in_bounds(c1) && in_bounds(c2) && in_bounds(c3)
                    && map.contains(&(c1.0 as u32, c1.1 as u32))
                    && map.contains(&(c2.0 as u32, c2.1 as u32))
                    && map.contains(&(c3.0 as u32, c3.1 as u32)) {
                    count += 1;
                }
            }
        }
    }

    println!("{:?}", count);
}



fn main() {
    let mut inputs: (Vec<(u32, u32)>, u32, u32) = read_from_file();
    do_task_two(&inputs.0, inputs.1, inputs.2);
    // println!("{:?}", &inputs);
}
