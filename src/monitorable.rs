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

impl StatusMonitorable {
    pub fn new(url: impl Into<String>, expected_status: u16) -> Self {
        Self { 
            url: url.into(), 
            expected_status 
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurationMonitorable {
    url: String,
    max_duration: Duration,
}

impl DurationMonitorable {
    pub fn new(url: impl Into<String>, max_duration: Duration) -> Self {
        Self { 
            url: url.into(), 
            max_duration 
        }
    }
}