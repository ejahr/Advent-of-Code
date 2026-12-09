use std::{fs, io};
use std::fs::File;
use std::io::BufRead;
use std::path::Path;

pub fn read_input_to_string(path:&str) -> String {
    return fs::read_to_string(path).unwrap();
}

pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename).expect("no such file");
    Ok(io::BufReader::new(file).lines())
}