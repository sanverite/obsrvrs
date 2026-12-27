//! CPU times and calculations.

use serde::{Deserialize, Serialize};

/// CPU time counted since the machine started.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct CpuTimes {
    pub idle: u64,
    pub total: u64,
}

impl CpuTimes {
    /// Returns CPU usage since an earlier reading, as a percentage.
    pub fn used_percentage_since(&self, earlier: &CpuTimes) -> f64 {
        let total = self.total.saturating_sub(earlier.total);
        if total == 0 {
            return 0.0;
        }

        let idle = self.idle.saturating_sub(earlier.idle);
        let used = total.saturating_sub(idle);
        used as f64 / total as f64 * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_usage_between_readings() {
        let earlier = CpuTimes {
            idle: 800,
            total: 1000,
        };
        let later = CpuTimes {
            idle: 950,
            total: 1200,
        };

        assert_eq!(later.used_percentage_since(&earlier), 25.0);
    }

    #[test]
    fn handles_no_time_passing() {
        let reading = CpuTimes {
            idle: 800,
            total: 1000,
        };

        assert_eq!(reading.used_percentage_since(&reading), 0.0);
    }
}
