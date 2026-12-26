mod memory;
mod reader;

use std::process::ExitCode;

fn main() -> ExitCode {
    let text = match reader::read_meminfo() {
        Ok(text) => text,
        Err(error) => {
            eprintln!("obsrvrs: could not read memory information: {error}");
            return ExitCode::FAILURE;
        }
    };

    let Some(memory) = memory::parse(&text) else {
        eprintln!("obsrvrs: memory information was not in the expected format");
        return ExitCode::FAILURE;
    };

    println!("Total: {} kB", memory.total_kb);
    println!("Available: {} kB", memory.available_kb);
    ExitCode::SUCCESS
}
