//! Reads raw system information from Linux.

use std::fs;
use std::io;

const MEMINFO_PATH: &str = "/proc/meminfo";

/// Returns the current memory information as text.
pub fn read_meminfo() -> io::Result<String> {
    fs::read_to_string(MEMINFO_PATH)
}
