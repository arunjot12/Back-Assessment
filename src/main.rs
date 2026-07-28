use std::fs;

fn main() {
   let a = fs::read_to_string("sample.csv").expect("No file Found");
}
