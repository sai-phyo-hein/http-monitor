use std::time::{Duration};

mod monitoring_result;
mod monitorable;
mod executor;
mod config;

use monitorable::{Monitorable, StatusMonitorable, DurationMonitorable};
use executor::Executor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    let monitorables = vec![
        Monitorable::Status(StatusMonitorable::new("https://docs.rs", 200)),
        Monitorable::Status(StatusMonitorable::new("https://google.com", 200)),
        Monitorable::Duration(DurationMonitorable::new("https://google.de", Duration::from_millis(100))),
    ];

    let config = config::Config { monitorables };   

    let cycle_time = Duration::from_secs(5);

    let executor = Executor::new(config, cycle_time);
    executor.run().await?;
    
    Ok(())
}




