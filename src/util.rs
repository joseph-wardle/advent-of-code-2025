use std::fs;
use std::io;
use std::path::PathBuf;

pub fn input_path(day: u8) -> PathBuf {
    let file_name = format!("day{day:02}.txt");
    ["inputs", &file_name].iter().collect()
}

pub fn read_input(day: u8) -> io::Result<String> {
    let path = input_path(day);
    fs::read_to_string(&path)
}
