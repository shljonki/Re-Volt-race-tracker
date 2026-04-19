// src/car_ratings.rs

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use tracing::{debug, info, warn, trace};
use crate::error::CarRatingError;

/// Loads car ratings from a CSV-like text file.
/// Expected format: "Car Name",Rating
/// Returns a HashMap mapping car names to their integer ratings.
pub fn load_car_ratings(path: &str) -> Result<HashMap<String, u8>, CarRatingError> {
    debug!("Loading car ratings from: {}", path);
    
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut ratings = HashMap::new();
    let mut line_count = 0;

    for line_result in reader.lines() {
        let line = line_result?;
        line_count += 1;

        // Skip header line if it exists (e.g., "car_name,rating")
        if line_count == 1 && line.contains("rating") {
            debug!("Skipping header line");
            continue;
        }

        // Skip empty lines
        if line.trim().is_empty() {
            continue;
        }

        // Parse CSV format: "Car Name",Rating
        // We expect exactly two parts separated by a comma
        let parts: Vec<&str> = line.splitn(2, ',').collect();
        
        if parts.len() != 2 {
            warn!("Skipping invalid car rating line {}: {}", line_count, line);
            continue;
        }

        let car_name = parts[0].trim().trim_matches('"');
        let rating_str = parts[1].trim();

        let rating: u8 = rating_str.parse().map_err(|_| {
            CarRatingError::ParseError(line_count, format!("Line {}: Invalid rating '{}' for car {}", line_count, rating_str, car_name))
        })?;

        trace!("inserting {}: {}", car_name, rating);
        ratings.insert(car_name.to_string(), rating);
    }

    info!("Loaded {} car ratings from {}", ratings.len(), path);
    Ok(ratings)
}

/// Gets the rating for a specific car.
/// Returns the rating if found, or 0 if the car is not in the list.
pub fn get_car_rating(ratings: &HashMap<String, u8>, car_name: &str) -> u8 {
    ratings.get(car_name).copied().unwrap_or(0)
}