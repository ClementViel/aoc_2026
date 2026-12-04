use lazy_static::lazy_static;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::io::{BufRead, BufReader, Read};
use std::iter;
use std::str::FromStr;
use std::{self, fs::File};

fn read_file<T: FromStr + Debug>(path: &str) -> Result<Vec<T>, Box<dyn std::error::Error>>
where
    <T as FromStr>::Err: Debug,
{
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let ret_vec: Vec<T> = reader
        .lines()
        .map(|l| l.unwrap())
        .into_iter()
        .map(|x| x.parse::<T>().unwrap())
        .collect();
    Ok(ret_vec)
}

fn day1() -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<u32> = read_file("inputs/input1")?;
    let mut uniq = HashSet::<u32>::from_iter(inputs.clone().into_iter());
    println!("{:?}", uniq);
    let mut first: u32 = 0;
    let mut first_count: u32 = 0;
    let mut second: u32 = 0;
    let mut second_count: u32 = 0;
    let mut third: u32 = 0;
    let mut third_count: u32 = 0;
    for val in uniq.iter() {
        let count = inputs.iter().filter(|x| x == &val).count();
        if count >= first_count.try_into().unwrap() {
            third = second;
            second = first;
            first = *val;
            third_count = second_count;
            second_count = first_count;
            first_count = count.try_into().unwrap();
        } else if count >= second_count.try_into().unwrap()
            && count < first_count.try_into().unwrap()
        {
            third = second;
            second = *val;
            third_count = second_count;
            second_count = count.try_into().unwrap();
        } else if count >= third_count.try_into().unwrap()
            && count < second_count.try_into().unwrap()
        {
            third = *val;
            third_count = count.try_into().unwrap();
        } else {
        }
        println!(
            "val {}, count {}, first {}, second {}, third {}",
            val, count, first, second, third
        );
        println!(
            "first count {}, second count {}, third count {}",
            first_count, second_count, third_count
        );
        println!("--------")
    }
    println!(
        "first {}, second {} third {} --- mult {}",
        first,
        second,
        third,
        first * second * third
    );

    Ok(())
}

fn day1_1() -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<u32> = read_file("inputs/input1")?;
    let mut uniq = HashSet::<u32>::from_iter(inputs.clone().into_iter());
    println!("{:?}", uniq);
    let mut first: u32 = 0;
    let mut first_count: u32 = 10;
    let mut second: u32 = 0;
    let mut second_count: u32 = 10;
    let mut third: u32 = 0;
    let mut third_count: u32 = 10;
    for val in uniq.iter() {
        let count = inputs.iter().filter(|x| x == &val).count();
        if count <= first_count.try_into().unwrap() {
            third = second;
            second = first;
            first = *val;
            third_count = second_count;
            second_count = first_count;
            first_count = count.try_into().unwrap();
        } else if count <= second_count.try_into().unwrap()
            && count > first_count.try_into().unwrap()
        {
            third = second;
            second = *val;
            third_count = second_count;
            second_count = count.try_into().unwrap();
        } else if count <= third_count.try_into().unwrap()
            && count > second_count.try_into().unwrap()
        {
            third = *val;
            third_count = count.try_into().unwrap();
        } else {
        }
        println!(
            "val {}, count {}, first {}, second {}, third {}",
            val, count, first, second, third
        );
        println!(
            "first count {}, second count {}, third count {}",
            first_count, second_count, third_count
        );
        println!("--------")
    }
    println!(
        "first {}, second {} third {} --- mult {}",
        first,
        second,
        third,
        first * second * third
    );

    Ok(())
}
