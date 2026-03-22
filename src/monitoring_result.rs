use std::sync::Arc;
use std::time::Duration;

use crate::monitorable::Monitorable;

#[derive(Debug)]
pub struct MonitoringResult {
    pub success: bool,
    pub monitorable: Arc<Monitorable>,
    pub duration: Duration,
}