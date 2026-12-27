//! Turns raw CPU information into numbers.

use obsrvrs_shared::CpuTimes;

const FIELD_COUNT: usize = 8;
const IDLE: usize = 3;
const IOWAIT: usize = 4;

/// Returns `None` if the CPU line is missing or isn't valid.
pub fn parse(text: &str) -> Option<CpuTimes> {
    let line = text.lines().next()?.strip_prefix("cpu ")?;

    let mut values = Vec::new();
    for word in line.split_whitespace().take(FIELD_COUNT) {
        values.push(word.parse::<u64>().ok()?);
    }

    if values.len() < FIELD_COUNT {
        return None;
    }

    Some(CpuTimes {
        idle: values[IDLE] + values[IOWAIT],
        total: values.iter().sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_idle_and_total() {
        let expected = CpuTimes {
            idle: 850,
            total: 1000,
        };

        assert_eq!(parse("cpu  100 0 50 800 50 0 0 0 0 0\n"), Some(expected));
    }

    #[test]
    fn rejects_missing_fields() {
        assert_eq!(parse("cpu  100 0 50\n"), None);
    }

    #[test]
    fn rejects_invalid_number() {
        assert_eq!(parse("cpu  100 0 abc 800 50 0 0 0\n"), None);
    }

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
