use std::time::Duration;
use reqwest::Response;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Monitorable {
    Status(StatusMonitorable),
    Duration(DurationMonitorable),
}

impl Monitorable {
    pub fn url(&self) -> &str {
        match self {
            Monitorable::Status(m) => &m.url,
            Monitorable::Duration(m) => &m.url,
        }
    }
    pub fn validate(&self, res: &Response, duration: Duration) -> bool {
        match self {
            Monitorable::Status(m) => res.status().as_u16() == m.expected_status,
            Monitorable::Duration(m) => duration <= m.max_duration,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusMonitorable {
    url: String,
    expected_status: u16,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurationMonitorable {
    url: String,
    max_duration: Duration,
}
