use lazy_static::lazy_static;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::io::{BufRead, BufReader, Read};
use std::iter;
use std::str::FromStr;
use std::{self, fs::File};

mod day1;
mod day2;
fn main() {
    println!("Hello, world!");
    day2::day2_2();
}
