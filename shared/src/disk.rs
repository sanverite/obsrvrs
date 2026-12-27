//! Calculates disk usage.

use serde::{Deserialize, Serialize};

/// Disk space in kilobytes.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Disk {
    pub total_kb: u64,
    pub free_kb: u64,
    pub available_kb: u64,
}

impl Disk {
    /// Returns the space in use, in kilobytes.
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.free_kb)
    }

    /// Returns the space in use as a percentage of what normal users can use.
    pub fn used_percent(&self) -> f64 {
        let used = self.used_kb();
        let usable = used + self.available_kb;
        if usable == 0 {
            return 0.0;
        }

        used as f64 / usable as f64 * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_used_percent() {
        let disk = Disk {
            total_kb: 1000,
            free_kb: 400,
            available_kb: 200,
        };

        assert_eq!(disk.used_percent(), 75.0);
    }

    #[test]
    fn handles_zero_total() {
        let disk = Disk {
            total_kb: 0,
            free_kb: 0,
            available_kb: 0,
        };

        assert_eq!(disk.used_percent(), 0.0);
    }
}
