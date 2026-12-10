use itertools::Itertools;
use std::clone;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::io::{self};
use std::iter::Map;
use std::ops::{Index, Mul};
use std::{fs::File, io::BufRead};
use regex::Regex;


fn read_from_file() -> HashMap<i32, Vec<i32>>  {
    let mut file = File::open("inputs");
    let result: HashMap<i32, Vec<i32>> = match file {
        Ok(file) => {
            let lines = io::BufReader::new(file).lines();
            let mut result: HashMap<i32, Vec<i32>> = HashMap::new();
            for line in lines {
                if let Ok(line) = line {
                    let split = line.split("-").collect::<Vec<&str>>();
                    let a = split[0].parse().unwrap();
                    let sub = split[1].split(",").map(|f| f.parse().unwrap()).collect::<Vec<i32>>();

                    let mut vec = result.entry(a).or_insert_with(|| Vec::new());
                    
                    for n in sub.iter() {
                        vec.push(n.clone());
                    }

                     for n in sub.iter() {
                        vec = result.entry(n.clone()).or_insert_with(|| Vec::new());
                        vec.push(a);
                    }
                }
            }
            result
        }
        Err(e) => panic!("Cannot process file: {}", e),
    };
    (result)
}


fn do_task_one(inputs: &HashMap<i32, Vec<i32>>) {
    println!("{:?}", inputs);
    let edges: Vec<_> = inputs.iter().filter(|(k,v)| v.len() == 2).collect();
    let mut total_dists: Vec<HashMap<i32, i32>> = Vec::new();


    for e in edges {
        let mut queue: VecDeque<i32> = VecDeque::new();
        let mut dists: HashMap<i32, i32> = HashMap::new();


        let first = (e).0;
        queue.push_back(first.clone());
        while queue.len() > 0 {
            let node = queue.pop_front().unwrap();
            for n in inputs.get(&node).unwrap() {
                if !dists.contains_key(n) {
                    dists.insert(n.clone(), dists.get(&node).or(Some(&0)).unwrap()+1);
                    queue.push_back(n.clone());

                }
            }
        }
        total_dists.push(dists.clone());
    }

    for (k,_) in inputs {
        if total_dists.get(0).unwrap().get(k).unwrap() 
        == total_dists.get(1).unwrap().get(k).unwrap() 
        && total_dists.get(0).unwrap().get(k).unwrap() 
        == total_dists.get(2).unwrap().get(k).unwrap() 
        && total_dists.get(0).unwrap().get(k).unwrap() 
        == total_dists.get(3).unwrap().get(k).unwrap(){
            println!("{:?}", k);
        }
    }

    //println!("{:?}", total_dists);


}

fn get_dists(inputs: &HashMap<i32, Vec<i32>>, root: i32)  -> HashMap<i32, i32> {
    let mut queue: VecDeque<i32> = VecDeque::new();
    let mut dists: HashMap<i32, i32> = HashMap::new();


    queue.push_back(root);
    while queue.len() > 0 {
        let node = queue.pop_front().unwrap();
        for n in inputs.get(&node).unwrap() {
            if !dists.contains_key(n) && node != 2026 {
                dists.insert(n.clone(), dists.get(&node).or(Some(&0)).unwrap()+1);
                queue.push_back(n.clone());

            }
        }
    }

    dists
}


fn do_task_two(inputs: &HashMap<i32, Vec<i32>>) {
    //println!("{:?}", inputs);
    let mut total_dists: Vec<(i32, i32)> = Vec::new();
    let mut p: HashMap<i32, (i32, i32)> = [(1,(47,30)), (2,(29,59)), (3,(56,35))].into();


    for e in inputs.keys().sorted() {
        let locp = p.clone();

        let mut d = *get_dists(inputs, 1).get(e).unwrap();
        let circle = get_circle(d, locp[&1]);
        let cands: HashSet<(i32, i32)> = HashSet::from_iter(circle);

        for (k, v) in p.clone() {
            d = get_dists(inputs, k)[e];
            let circle2 = get_circle(d, v);
            let cands2 = HashSet::from_iter(circle2);
            let inter: HashSet<_> = cands.intersection(&cands2).collect();
            if inter.len() == 1 {
                if e == &(2026 as i32) {
                    println!("{:?}", e);
                }
                let y = **inter.iter().next().unwrap();
                p.insert(e.clone(), y);
                //println!("f {:?}", &inter);
            }

        }
    }



    println!("{:?}", p);


    //println!("{:?}", inputs.get(&2026).unwrap());
}

fn get_circle(dist: i32, point: (i32, i32)) -> Vec<(i32,i32)>{
    let mut cp: Vec<(i32,i32)> = Vec::new();
    if (dist == 0) {
        cp.push(point);
    }
    for dc in 0..dist {
        cp.push((point.0+dc, point.1-dist+dc));
        cp.push((point.0+dist-dc, point.1+dc));
        cp.push((point.0-dc, point.1+dist-dc));
        cp.push((point.0-dist+dc, point.1-dc));
    }
    return cp.to_owned();
    
}


fn main() {
    let mut inputs: HashMap<i32, Vec<i32>> = read_from_file();
    do_task_two(&inputs);
    // println!("{:?}", &inputs);
}

