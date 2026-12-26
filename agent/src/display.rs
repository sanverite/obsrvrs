//! Formats readings for the terminal.

use crate::disk::Disk;
use crate::memory::Memory;

const KB_PER_GIB: f64 = 1024.0 * 1024.0;

/// Describes memory usage in one line.
pub fn format_memory(memory: &Memory) -> String {
    let used = to_gib(memory.used_kb());
    let total = to_gib(memory.total_kb);
    let percent = memory.used_percent();

    format!("Memory: {used:.1} GiB of {total:.1} GiB used ({percent:.1}%)")
}

fn to_gib(kb: u64) -> f64 {
    kb as f64 / KB_PER_GIB
}

/// Describes cpu time in one line.
pub fn format_cpu(percent: f64) -> String {
    format!("CPU: {percent:.1}% used")
}

/// Describes disk usage in one line.
pub fn format_disk(disk: &Disk) -> String {
    let used = to_gib(disk.used_kb());
    let total = to_gib(disk.total_kb);
    let percent = disk.used_percent();

    format!("Disk (/): {used:.1} GiB of {total:.1} GiB used ({percent:.1}%)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_memory() {
        let memory = Memory {
            total_kb: 16_777_216,
            available_kb: 12_582_912,
        };

        assert_eq!(
            format_memory(&memory),
            "Memory: 4.0 GiB of 16.0 GiB used (25.0%)"
        );
    }

    #[test]
    fn formats_cpu() {
        assert_eq!(format_cpu(25.0), "CPU: 25.0% used")
    }

    #[test]
    fn formats_disk() {
        let disk = Disk {
            total_kb: 104_857_600,
            free_kb: 62_914_560,
            available_kb: 41_943_040,
        };

        assert_eq!(
            format_disk(&disk),
            "Disk (/): 40.0 GiB of 100.0 GiB used (50.0%)"
        );
    }
}
