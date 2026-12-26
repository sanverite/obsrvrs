mod cpu;
mod display;
mod memory;
mod reader;

use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("obsrvrs: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let text = reader::read_meminfo()
        .map_err(|error| format!("could not read memory information: {error}"))?;
    let memory = memory::parse(&text).ok_or("memory information was not in the expected format")?;

    let text =
        reader::read_stat().map_err(|error| format!("could not read CPU information: {error}"))?;
    let cpu = cpu::parse(&text).ok_or("CPU information was not in the expected format")?;

    println!("{}", display::format_memory(&memory));
    println!("{}", display::format_cpu_time(&cpu));
    Ok(())
}
