//! Formats readings for the terminal.

use crate::cpu::CpuTimes;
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
pub fn format_cpu_time(cpu: &CpuTimes) -> String {
    format!("CPU time: {} idle of {} total", cpu.idle, cpu.total)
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
    fn formats_cpu_time() {
        let cpu = CpuTimes {
            idle: 10000,
            total: 100_000,
        };

        assert_eq!(
            format_cpu_time(&cpu),
            "CPU time: 10000 idle of 100000 total"
        )
    }
}
