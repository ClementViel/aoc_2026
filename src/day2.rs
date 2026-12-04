use lazy_static::lazy_static;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::io::{BufRead, BufReader, Read};
use std::iter;
use std::str::FromStr;
use std::{self, fs::File};

lazy_static! {
    static ref char_map: HashMap<char, u32> = {
        let mut m = HashMap::new();
        m.insert('r', 0);
        m.insert('o', 1);
        m.insert('y', 2);
        m.insert('g', 3);
        m.insert('b', 4);
        m.insert('v', 5);
        m
    };
}

static R: &'static [u32] = &[6, 1, 2, 3, 4, 5];
static O: &'static [u32] = &[5, 6, 1, 2, 3, 4];
static Y: &'static [u32] = &[4, 5, 6, 1, 2, 3];
static G: &'static [u32] = &[3, 4, 5, 6, 1, 2];
static B: &'static [u32] = &[2, 3, 4, 5, 6, 1];
static V: &'static [u32] = &[1, 2, 3, 4, 5, 6];
//  r o y g b v
//r 6 1 2 3 4 5
//o 5 6 1 2 3 4
//y 4 5 6 1 2 3
//g 3 4 5 6 1 2
//b 2 3 4 5 6 1
//v 1 2 3 4 5 6
fn get_distance(orig: char, end: char) -> u32 {
    let index = *char_map.get(&end).unwrap() as usize;
    println!("orig is {} end is {} index is {}", orig, end, index);
    match orig {
        'r' => R[index],
        'o' => O[index],
        'y' => Y[index],
        'g' => G[index],
        'b' => B[index],
        'v' => V[index],
        _ => 0,
    }
}

fn rework_instructions(old: Vec<char>) -> Vec<char> {
    let mut ret_vec: Vec<char> = Vec::new();
    // starting from red point implies : r -> v -> b -> g -> y -> o
    let rs = old.iter().filter(|x| **x == 'r').count();
    let vs = old.iter().filter(|x| **x == 'v').count();
    let bs = old.iter().filter(|x| **x == 'b').count();
    let gs = old.iter().filter(|x| **x == 'g').count();
    let ys = old.iter().filter(|x| **x == 'y').count();
    let os = old.iter().filter(|x| **x == 'o').count();
    if rs != 0 {
        ret_vec.extend(iter::repeat('r').take(rs));
    }
    if vs != 0 {
        ret_vec.extend(iter::repeat('v').take(vs));
    }
    if bs != 0 {
        ret_vec.extend(iter::repeat('b').take(bs));
    }
    if gs != 0 {
        ret_vec.extend(iter::repeat('g').take(gs));
    }
    if ys != 0 {
        ret_vec.extend(iter::repeat('y').take(ys));
    }
    if os != 0 {
        ret_vec.extend(iter::repeat('o').take(os));
    }

    println!("ret {:?}", ret_vec);

    ret_vec
}
pub fn day2_2() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open("inputs/input2")?;
    let mut ret_vec: Vec<u8> = Vec::new();
    _ = file.read_to_end(&mut ret_vec);
    let instructions: Vec<char> = ret_vec.iter().map(|x| *x as char).collect();
    let mut rest = rework_instructions(instructions);
    let len = rest.len();
    let mut count = 2;
    let mut dist = 0;
    println!("len = {}", len);
    while count <= len {
        let waypoint: Vec<_> = rest.iter().take(2).collect();

        println!("{:?}\r\n", rest);
        dist = dist + get_distance(*waypoint[0], *waypoint[1]);

        println!("dist {} count {}", dist, count);
        rest = rest.iter().skip(1).map(|x| *x).collect();
        count = count + 1;
    }

    Ok(())
}
pub fn day2() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open("inputs/input2_test")?;
    let mut ret_vec: Vec<u8> = Vec::new();
    _ = file.read_to_end(&mut ret_vec);
    let instructions: Vec<char> = ret_vec.iter().map(|x| *x as char).collect();
    let mut rest = instructions.clone();
    let len = instructions.len();
    let mut count = 2;
    let mut dist = 0;
    println!("len = {}", len);
    while count < len {
        let waypoint: Vec<_> = rest.iter().take(2).collect();

        println!("{:?}\r\n", rest);
        dist = dist + get_distance(*waypoint[0], *waypoint[1]);

        rest = rest.iter().skip(1).map(|x| *x).collect();
        count = count + 1;
    }
    println!("dist {}", dist);
    Ok(())
}
