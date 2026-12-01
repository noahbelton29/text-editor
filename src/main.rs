use std::io::{self, Read as _};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    for byte_result in io::stdin().bytes() {
        let byte = byte_result?;
        let character = char::from(byte);

        if character.is_control() {
            println!("Binary: {byte:08b} ASCII: {byte:#03}");
        } else {
            println!(
                "Binary: {byte:02x} ASCII: {character:#03} Character: {character}",
            );
        }

        if byte.eq_ignore_ascii_case(&b'q') {
            break;
        }
    }

    disable_raw_mode()?;
    Ok(())
}
