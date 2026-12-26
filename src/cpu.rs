//! Turns raw CPU information into numbers.

const FIELD_COUNT: usize = 8;
const IDLE: usize = 3;
const IOWAIT: usize = 4;

/// CPU time counted since the machine started.
#[derive(Debug, PartialEq)]
pub struct CpuTimes {
    pub idle: u64,
    pub total: u64,
}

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
}
