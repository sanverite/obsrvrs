//! Reads raw system information from Linux.

use obsrvrs_shared::Disk;
use rustix::fs::statvfs;
use std::fs;
use std::io;

const MEMINFO_PATH: &str = "/proc/meminfo";
const STAT_PATH: &str = "/proc/stat";
const ROOT_PATH: &str = "/";
const BYTES_PER_KB: u64 = 1024;

/// Returns the current memory information as text.
pub fn read_meminfo() -> io::Result<String> {
    fs::read_to_string(MEMINFO_PATH)
}

/// Returns the current CPU information as text.
pub fn read_stat() -> io::Result<String> {
    fs::read_to_string(STAT_PATH)
}

/// Returns the current disk space on the main disk.
pub fn read_disk() -> io::Result<Disk> {
    let stats = statvfs(ROOT_PATH)?;
    let to_kb = |blocks: u64| blocks * stats.f_frsize / BYTES_PER_KB;

    Ok(Disk {
        total_kb: to_kb(stats.f_blocks),
        free_kb: to_kb(stats.f_bfree),
        available_kb: to_kb(stats.f_bavail),
    })
}
