#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    galaga::run(galaga::RunConfig { debug_mode: false })?;
    Ok(())
}
