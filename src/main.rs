use std::io;
use std::io::Read;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

fn main() {
    enable_raw_mode().unwrap();
    for b in io::stdin().bytes() {
        let b = b.unwrap();
        let chr = b as char;
        if chr.is_control() {
            println!("Binary: {0:08b} ASCII: {0:#03} \r", b)
        } else {
            println!("Binary: {0:08b} ASCII: {0:#03} Character: {1:#?}\r", b, chr)
        }
        if chr.to_ascii_lowercase() == 'q' {
            disable_raw_mode().unwrap();
            break;
        }
    }
}
