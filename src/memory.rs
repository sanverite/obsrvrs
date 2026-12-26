//! Turns raw memory information into numbers.

/// Memory amounts in kilobytes.
#[derive(Debug, PartialEq)]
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

/// Returns `None` if value is missing or isn't a number.
pub fn parse(text: &str) -> Option<Memory> {
    let total_kb = find_value(text, "MemTotal:")?;
    let available_kb = find_value(text, "MemAvailable:")?;

    Some(Memory {
        total_kb,
        available_kb,
    })
}

fn find_value(text: &str, label: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(label) {
            return rest.split_whitespace().next()?.parse().ok();
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_total_and_available() {
        let text = "MemTotal: 16000 kB\nMemAvailable: 12000 kB\n";
        let expected = Memory {
            total_kb: 16000,
            available_kb: 12000,
        };

        assert_eq!(parse(text), Some(expected));
    }

    #[test]
    fn rejects_missing_value() {
        assert_eq!(parse("MemTotal: 16000kB\n"), None);
    }

    #[test]
    fn rejects_invalid_number() {
        let text = "MemTotal: abc kB\nMemAvailable: 12000 kB\n";

        assert_eq!(parse(text), None);
    }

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
