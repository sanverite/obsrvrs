//! The message an agent sends to the server.

use crate::{CpuTimes, Disk, Memory};
use serde::{Deserialize, Serialize};

/// All readings from one machine.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub memory: Memory,
    pub cpu: CpuTimes,
    pub disk: Disk,
}

impl Report {
    /// Converts the report to a single line of JSON.
    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    /// Reads a report from JSON.
    pub fn from_json(text: &str) -> serde_json::Result<Report> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_JSON: &str = r#"{"memory":{"total_kb":16000,"available_kb":12000},"cpu":{"idle":850,"total":1000},"disk":{"total_kb":1000,"free_kb":400,"available_kb":200}}"#;

    fn sample_report() -> Report {
        Report {
            memory: Memory {
                total_kb: 16000,
                available_kb: 12000,
            },
            cpu: CpuTimes {
                idle: 850,
                total: 1000,
            },
            disk: Disk {
                total_kb: 1000,
                free_kb: 400,
                available_kb: 200,
            },
        }
    }

    #[test]
    fn converts_to_json() {
        assert_eq!(sample_report().to_json().unwrap(), SAMPLE_JSON);
    }

    #[test]
    fn reads_from_json() {
        assert_eq!(Report::from_json(SAMPLE_JSON).unwrap(), sample_report());
    }

    #[test]
    fn rejects_incomplete_json() {
        assert!(Report::from_json(r#"{"memory": {}}"#).is_err());
    }
}
