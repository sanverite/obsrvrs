mod reader;

use std::process::ExitCode;

fn main() -> ExitCode {
    match reader::read_meminfo() {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("obsrvrs: could not read memory information: {error}");
            ExitCode::FAILURE
        }
    }
}
