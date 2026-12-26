//! Turns raw memory information into numbers.

/// Memory amounts in kilobytes.
#[derive(Debug, PartialEq)]
pub struct Memory {
    pub total_kb: u64,
    pub available_kb: u64,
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
}
