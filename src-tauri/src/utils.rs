use std::error::Error;
use std::fs::File;
use std::path::{Path, PathBuf};
use serde_json::Value;
use std::io::BufReader;

pub fn load_json_from_file(path: PathBuf) -> Result<Value, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let json = serde_json::from_reader(reader)?;
    Ok(json)
}