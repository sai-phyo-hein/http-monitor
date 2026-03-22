use std::time::{Duration};
use std::fs::File;

use anyhow::Context;

mod monitoring_result;
mod monitorable;
mod executor;
mod config;

use monitorable::Monitorable;
use executor::Executor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    // Read monitorables from a JSON file
    let file = File::open("monitorables.json").context("Reading monitorables from file")?;
    let monitorables: Vec<Monitorable> = serde_json::from_reader(file).context("Parsing monitorables from file")?;

    let cycle_time = Duration::from_secs(5);
    let config = config::Config { monitorables, cycle_time };   
    

    // Create and run the executor
    let executor = Executor::new(config);
    executor.run().await?;
    
    Ok(())
}




