mod cpu;
mod display;
mod memory;
mod reader;

use obsrvrs_shared::{CpuTimes, Disk, Memory};

use std::process::ExitCode;
use std::thread;
use std::time::Duration;

const CPU_INTERVAL: Duration = Duration::from_secs(1);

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
    let memory = read_memory()?;

    let earlier = read_cpu()?;
    thread::sleep(CPU_INTERVAL);
    let later = read_cpu()?;

    let disk = read_disk()?;

    println!("{}", display::format_memory(&memory));
    println!(
        "{}",
        display::format_cpu(later.used_percentage_since(&earlier))
    );
    println!("{}", display::format_disk(&disk));
    Ok(())
}

fn read_memory() -> Result<Memory, String> {
    let text = reader::read_meminfo()
        .map_err(|error| format!("could not read memory information: {error}"))?;

    memory::parse(&text)
        .ok_or_else(|| "memory information was not in the expected format".to_string())
}

fn read_cpu() -> Result<CpuTimes, String> {
    let text =
        reader::read_stat().map_err(|error| format!("could not read CPU information: {error}"))?;

    cpu::parse(&text).ok_or_else(|| "CPU information was not in the expected format".to_string())
}

fn read_disk() -> Result<Disk, String> {
    reader::read_disk().map_err(|error| format!("could not read disk information: {error}"))
}
