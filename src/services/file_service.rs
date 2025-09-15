// File I/O service
// Handles saving and loading data to/from JSON files

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub struct FileService;

impl FileService {
    /// Save any serializable data structure to a JSON file
    pub fn save_to_json<T: Serialize>(data: &T, file_path: &str) -> Result<()> {
        // Create the directory if it doesn't exist
        if let Some(parent) = Path::new(file_path).parent() {
            fs::create_dir_all(parent)
                .context("Failed to create data directory")?;
        }

        // Serialize to pretty-printed JSON
        let json = serde_json::to_string_pretty(data)
            .context("Failed to serialize data to JSON")?;

        // Write to file
        fs::write(file_path, json)
            .context(format!("Failed to write to file: {}", file_path))?;

        println!("Data saved to {}", file_path);
        Ok(())
    }

    /// Load data from a JSON file, returning default if file doesn't exist
    pub fn load_from_json<T: for<'de> Deserialize<'de> + Default>(file_path: &str) -> Result<T> {
        // If file doesn't exist, return default value
        if !Path::new(file_path).exists() {
            println!("File {} not found, using default data", file_path);
            return Ok(T::default());
        }

        // Read file contents
        let contents = fs::read_to_string(file_path)
            .context(format!("Failed to read file: {}", file_path))?;

        // Parse JSON
        let data: T = serde_json::from_str(&contents)
            .context("Failed to parse JSON data")?;

        Ok(data)
    }
}