//! Memory amounts and calculations.

use serde::{Deserialize, Serialize};

/// Memory amounts in kilobytes.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub total_kb: u64,
    pub available_kb: u64,
}

impl Memory {
    /// Returns the memory in use, in kilobytes.
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    // Returns the memory in use as a percentage of the total.
    pub fn used_percent(&self) -> f64 {
        if self.total_kb == 0 {
            return 0.0;
        }

        self.used_kb() as f64 / self.total_kb as f64 * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_used_percentage() {
        let memory = Memory {
            total_kb: 16000,
            available_kb: 12000,
        };

        assert_eq!(memory.used_percent(), 25.0);
    }

    #[test]
    fn handle_zero_total() {
        let memory = Memory {
            total_kb: 0,
            available_kb: 0,
        };

        assert_eq!(memory.used_percent(), 0.0);
    }
}
