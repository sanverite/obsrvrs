//! Reads raw system information from Linux.

use std::fs;
use std::io;

const MEMINFO_PATH: &str = "/proc/meminfo";
const STAT_PATH: &str = "/proc/stat";

/// Returns the current memory information as text.
pub fn read_meminfo() -> io::Result<String> {
    fs::read_to_string(MEMINFO_PATH)
}

/// Returns the current CPU information as text.
pub fn read_stat() -> io::Result<String> {
    fs::read_to_string(STAT_PATH)
}
