use std::time::{Duration};
use std::fs::File;

mod monitoring_result;
mod monitorable;
mod executor;
mod config;

use monitorable::{Monitorable, StatusMonitorable, DurationMonitorable};
use executor::Executor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    // Read monitorables from a JSON file
    let file = File::open("monitorables.json").context("Reading monitorables from file")?;
    let monitorables: Vec<Monitorable> = serde_json::from_reader(file).context("Parsing monitorables from file")?;

    let config = config::Config { monitorables };   
    let cycle_time = Duration::from_secs(5);

    // Create and run the executor
    let executor = Executor::new(config, cycle_time);
    executor.run().await?;
    
    Ok(())
}




