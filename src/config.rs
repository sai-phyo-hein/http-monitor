use crate::monitorable::Monitorable;
use std::time::Duration;

pub struct Config {
    pub monitorables: Vec<Monitorable>,
    pub cycle_time: Duration,
}