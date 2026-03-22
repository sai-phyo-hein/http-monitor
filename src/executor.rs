use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::monitorable::Monitorable;
use crate::monitoring_result::MonitoringResult;
use crate::config::Config;

use tokio::task::JoinSet;
use tokio::select;


pub struct Executor {
    monitorables: Vec<Monitorable>,
    cycle_time: Duration,
}

impl Executor {
    pub fn new(config: Config, cycle_time: Duration) -> Self {
        let monitorables = config.monitorables.into_iter().map(|m| m).collect();
        Self { monitorables, cycle_time }
    }

    pub async fn run(&self) -> anyhow::Result<Vec<MonitoringResult>> {
        let mut interval = tokio::time::interval(self.cycle_time);
        loop {
            interval.tick().await;
            let mut task_set = JoinSet::new();

            for m in &self.monitorables {
                task_set.spawn(monitor(Arc::new(m.clone()), self.cycle_time));
            }
            let results = task_set.join_all().await;
            dbg!(results);
        }
    }
}

async fn monitor(
    monitorable: Arc<Monitorable>, 
    timeout: Duration
) -> anyhow::Result<MonitoringResult> {
    let timeout_task = tokio::time::sleep(timeout);
    let request_task = reqwest::get(monitorable.url());

    let now = Instant::now();

    select! {
        _ = timeout_task => {
            println!("Request to {} timed out after {:?}", monitorable.url(), timeout);
            Ok(MonitoringResult {
                success: false,
                monitorable,
                duration: timeout,
            })
        }
        res = request_task => {
            let duration = now.elapsed();
            match res {
                Ok(res) => {
                    let success = monitorable.validate(&res, duration);
                    Ok(MonitoringResult {
                        success,
                        monitorable,
                        duration,
                    })
                }
                Err(e) => {
                    println!("Request to {} failed after {:?} with error: {}", monitorable.url(), duration, e);
                    Ok(MonitoringResult {
                        success: false,
                        monitorable,
                        duration,
                    })
                }
            }
        }
    }
}
