// ============================================================================
// src/parser.rs
// ============================================================================

use std::collections::{HashMap, HashSet};
// Import PlayerScore and RaceResult from models module for type usage
use crate::models::{PlayerScore, RaceResult};
// Import CSV reader builder for configuring CSV parsing behavior
use csv::ReaderBuilder;
// Import file system operations for opening CSV files
use std::fs::File;
// Import buffered reader for efficient file reading
use std::io::BufReader;
// Import logging macros for structured output
use tracing::*;
use crate::car_ratings;
use crate::error::ParseError;

// ============================================================================
// MAIN PARSING FUNCTION
// ============================================================================

/// Parses a session CSV file and returns all race results.
/// 
/// Parameters:
/// - csv_path: Path to the session CSV file
/// 
/// Returns:
/// - Ok(Vec<RaceResult>): Successfully parsed race results for all tracks
/// - Err(ParseError): Parsing failed with specific error information
/// 
/// Algorithm:
/// 1. Open and read the CSV file
/// 2. Iterate through all records
/// 3. Detect track headers (Results,"Track Name",N)
/// 4. Parse player rows between track headers
/// 5. Build RaceResult for each track using the builder
/// 6. Return all results as a vector
#[tracing::instrument(name = "parse_session", skip(ratings_map))]
pub fn parse_session(csv_path: &str, ratings_map: &HashMap<String, u8>) -> Result<Vec<RaceResult>, ParseError> {
    debug!("Opening CSV file: {}", csv_path);
    let file = File::open(csv_path)?;
    let reader = BufReader::new(file);
    
    let mut csv_reader = ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(reader);

    let mut results = Vec::new();
    let mut current_track: Option<String> = None;
    let mut current_participants: Option<usize> = None;
    let mut current_players: Vec<PlayerScore> = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();

    for (line_idx, result) in csv_reader.records().enumerate() {
        let record = result?;
        let line = record.iter().collect::<Vec<_>>().join(",");
        trace!("Processing line {}: {}", line_idx+1, line);

        if line.starts_with("Results,") {
            trace!("Line starts with Results");
            if let (Some(track), Some(participants)) = (current_track.take(), current_participants.take()) {
                debug!("Completed track: {} with {} players", track, current_players.len());
                
                let race_result = RaceResult::builder()
                    .track(track)
                    .participants(participants)
                    .players(current_players)
                    .build();
                
                results.push(race_result);
                current_players = Vec::new();
                seen_names.clear();
            }

            let parts: Vec<&str> = line.split(',').collect();
            if parts.len() >= 3 {
                current_track = Some(parts[1].trim().trim_matches('"').to_string());
                current_participants = parts[2].trim().parse().ok();
                debug!("Started new track: {} (expected {} participants)", 
                       current_track.as_ref().unwrap(), 
                       current_participants.unwrap_or(0));
            }
            continue;
        }

        if line.contains("Player") || line.trim().is_empty() || line.starts_with('#') {
            trace!("Skipping titles row #,Player,Car,...");
            continue;
        }

        if let Some(mut player) = parse_player_row(&record, ratings_map) {
            let original_name = player.name().to_string();
            trace!("parsed player {:?}", player);
            trace!("seen players {:?}", seen_names);
            
            if seen_names.contains(&original_name) {
                let new_name = format!("{}-fejk", original_name);
                let updated_player = PlayerScore::builder()
                .name(&new_name)
                .car(player.car())
                    .car_rating(player.car_rating())
                    .total_time(player.total_time())
                    .best_lap(player.best_lap())
                    .finished(player.finished())
                    .cheating(player.cheating())
                    .points(player.points())
                    .total_points(0) // Will be calculated later
                    .build();
                warn!("Duplicate name detected: {} -> {}", original_name, new_name);
                player = updated_player;
            }
            trace!("Successfully parsed player: {} (line {})", player.name(), line_idx);
            seen_names.insert(player.name().to_string());
            current_players.push(player);
        } else {
            warn!("Skipping invalid row at line {}: {:?}", line_idx, record.iter().collect::<Vec<_>>());
        }
    }

    if let (Some(track), Some(participants)) = (current_track, current_participants) {
        debug!("Finalizing last track: {} with {} players", track, current_players.len());
        let race_result = RaceResult::builder()
            .track(track)
            .participants(participants)
            .players(current_players)
            .build();
        
        results.push(race_result);
    }

    // ========================================================================
    // CALCULATE TOTAL POINTS ACROSS ALL TRACKS
    // ========================================================================
    
    // Step 1: Accumulate points for each player across all tracks
    let mut player_totals: HashMap<String, u16> = HashMap::new();
    
    for result in &results {
        for player in result.players() {
            let entry = player_totals.entry(player.name().to_string()).or_insert(0);
            *entry = entry.saturating_add(player.points());
        }
    }

    // Step 2: Update each player's total_points field
    for result in &mut results {
        for player in result.players_mut() {
            if let Some(&total) = player_totals.get(player.name()) {
                let updated_player = PlayerScore::builder()
                    .name(player.name())
                    .car_rating(player.car_rating())
                    .car(player.car())
                    .total_time(player.total_time())
                    .best_lap(player.best_lap())
                    .finished(player.finished())
                    .cheating(player.cheating())
                    .points(player.points())
                    .total_points(total)
                    .build();

                // Replace the old player with the updated one
                *player = updated_player;
            }
        }
    }

    info!("Calculated total points for {} unique players", player_totals.len());
    info!("Parsed {} tracks with {} total players", results.len(), 
           results.iter().map(|r| r.players().len()).sum::<usize>());

    Ok(results)
}

// ============================================================================
// PLAYER ROW PARSING HELPER
// ============================================================================

/// Parses a single CSV row into a PlayerScore.
/// 
/// Parameters:
/// - record: Single CSV row as csv::StringRecord
/// 
/// Returns:
/// - Some(PlayerScore): Successfully parsed player data
/// - None: Row is invalid or missing required fields
/// 
/// Column Mapping:
/// | Index | Field | Required |
/// |-------|-------|----------|
/// | 0 | # | Skipped |
/// | 1 | Player | Yes |
/// | 2 | Car | Yes |
/// | 3 | Time | Yes |
/// | 4 | BestLap | Yes |
/// | 5 | Finished | Yes |
/// | 6 | Cheating | Yes |
fn parse_player_row(record: &csv::StringRecord, ratings_map: &HashMap<String, u8>) -> Option<PlayerScore> {
    if record.len() < 7 {
        trace!("Row has insufficient columns: {} fields", record.len());
        return None;
    }

    let position_str = record.get(0)?.trim().trim_matches('"');
    let name_raw = record.get(1)?.trim().trim_matches('"');
    let car_name = record.get(2)?.trim().trim_matches('"');
    let time_str = record.get(3)?.trim().trim_matches('"');
    let best_lap_str = record.get(4)?.trim().trim_matches('"');
    let finished = record.get(5)?.trim().trim_matches('"') == "true";
    let cheating = record.get(6)?.trim().trim_matches('"') == "true";
    let total_time = parse_time(time_str)?;
    let best_lap = parse_time(best_lap_str)?;
    let position: u16 = position_str.parse().ok()?;
    let base_points = match position {
        1 => 20,
        2 => 16,
        3 => 14,
        4 => 12,
        5 => 10,
        6 => 8,
        7 => 6,
        8 => 5,
        9 => 4,
        10 => 3,
        11 => 2,
        12 => 1,
        _ => 0, // Positions 13+ or invalid get 0 points
    };
    let points = if cheating || !finished { 0 } else { base_points };
    let car_rating = car_ratings::get_car_rating(ratings_map, car_name);

    let player = PlayerScore::builder()
        .name(name_raw)
        .car(car_name)
        .total_time(total_time)
        .best_lap(best_lap)
        .finished(finished)
        .cheating(cheating)
        .points(points)
        .total_points(0)
        .car_rating(car_rating)
        .build();

    trace!("Parsed player: {} in {} (rating: {})", player.name(), player.car(), player.car_rating());
    Some(player)
}

// ============================================================================
// TIME PARSING HELPER
// ============================================================================

/// Converts time string "MM:SS:mmm" into total seconds as f64.
/// 
/// Parameters:
/// - time_str: Time string in format MM:SS:mmm (e.g., "03:46:170")
/// 
/// Returns:
/// - Some(f64): Total time in seconds
/// - None: Invalid format (less than 3 parts or non-numeric values)
/// 
/// Conversion Formula:
/// total_seconds = minutes * 60.0 + seconds + milliseconds / 1000.0
fn parse_time(time_str: &str) -> Option<f32> {
    let parts: Vec<&str> = time_str.split(':').collect();
    if parts.len() != 3 {
        trace!("Invalid time format: {}", time_str);
        return None;
    }

    let minutes: f32 = parts[0].parse().ok()?;
    let seconds: f32 = parts[1].parse().ok()?;
    
    // Extract milliseconds value first, then divide to avoid operator precedence issues
    let ms_value: f32 = parts[2].parse().ok()?;
    let milliseconds = ms_value / 1000.0;
    let total = minutes.abs() * 60.0 + seconds.abs() + milliseconds.abs();
    Some(total)
}

pub fn display_time(time: f32) -> String {
    let minutes = time as u32 / 60;
    let seconds = (time % 60.0) as u8;
    let milliseconds = ((time.fract() * 1000.0).round()) as u32;

    let min_display = if minutes < 10 {
        format!("{:02}", minutes)
    } else {
        minutes.to_string()
    };
    
    format!("{}:{:02}:{:03}", min_display, seconds, milliseconds)
}

// ============================================================================
// UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    // Helper function to create mock car ratings
    fn create_mock_car_ratings() -> HashMap<String, u8> {
        let mut ratings = HashMap::new();
        ratings.insert("Panga TC".to_string(), 2);
        ratings.insert("High-Rod".to_string(), 0);
        ratings.insert("Toyeca".to_string(), 4);
        ratings.insert("Grimlock".to_string(), 2);
        ratings.insert("Le Pastel".to_string(), 2);
        ratings.insert("Ultima".to_string(), 1);
        ratings.insert("Wild Ride".to_string(), 1);
        ratings.insert("Fierro".to_string(), 3);
        ratings.insert("Mystery".to_string(), 1);
        ratings.insert("El Rapido".to_string(), 0);
        ratings
    }

    // ========================================================================
    // TIME PARSING TESTS
    // ========================================================================

    #[test]
    fn test_parse_time_valid_formats() {
        // Standard format
        assert_eq!(parse_time("03:46:170"), Some(226.170));
        
        // Zero values
        assert_eq!(parse_time("00:00:000"), Some(0.0));
        
        // Large values (from your CSV)
        assert_eq!(parse_time("1147:00:896"), Some(68_820.9));
        
        // Single digit minutes
        assert_eq!(parse_time("01:30:500"), Some(90.5));
    }

    #[test]
    fn test_parse_time_invalid_formats() {
        // Too few parts
        assert_eq!(parse_time("03:46"), None);
        assert_eq!(parse_time("03"), None);
        assert_eq!(parse_time(""), None);
        
        // Non-numeric values
        assert_eq!(parse_time("abc:def:ghi"), None);
        assert_eq!(parse_time("03:46:abc"), None);
        
        // Negative values
        assert_eq!(parse_time("-03:46:170"), Some(226.170));
        assert_eq!(parse_time("-00:00:500"), Some(0.5));
    }

    #[test]
    fn test_parse_time_edge_cases() {
        // Very large milliseconds
        assert_eq!(parse_time("00:00:999"), Some(0.999));
        
        // Leading zeros
        assert_eq!(parse_time("00:00:001"), Some(0.001));
        
        // Mixed precision
        assert_eq!(parse_time("10:05:050"), Some(605.050));
    }

    // ========================================================================
    // PLAYER ROW PARSING TESTS
    // ========================================================================

    #[test]
    fn test_parse_player_row_valid() {
        let record = csv::StringRecord::from(vec![
            "01", "SHLJONKI", "Panga TC", "03:46:170", "00:50:202", "true", "false"
        ]);

        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLePastel,2\nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();
        let player = parse_player_row(&record, &ratings_map).unwrap();

        assert_eq!(player.name(), "SHLJONKI");
        assert_eq!(player.car(), "Panga TC");
        assert_eq!(player.car_rating(), 2); // From mock data
        assert!((player.total_time() - 226.170).abs() < 0.001);
        assert!((player.best_lap() - 50.202).abs() < 0.001);
        assert!(player.finished());
        assert!(!player.cheating());
    }

    #[test]
    fn test_parse_player_row_truncation() {
        // Name longer than 15 chars (should truncate to 15)
        let record = csv::StringRecord::from(vec![
            "01", "THISISWAYTOOLONGNAME", "Panga TC", "03:46:170", "00:50:202", "true", "false"
        ]);

        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLe
            Pastel,2\nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();
        let player = parse_player_row(&record, &ratings_map).unwrap();
        assert_eq!(player.name(), "THISISWAYTOOLON"); // First 15 chars
        assert_eq!(player.name().len(), 15);
    }

    #[test]
    fn test_parse_player_row_empty_name_default() {
        // Empty name (should become "SET YOUR NAME")
        let record = csv::StringRecord::from(vec![
            "01", "", "Panga TC", "03:46:170", "00:50:202", "true", "false"
        ]);

        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLe
            Pastel,2\nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();

        let player = parse_player_row(&record, &ratings_map).unwrap();
        assert_eq!(player.name(), "SET YOUR NAME");
    }

    #[test]
    fn test_parse_player_row_insufficient_columns() {
        // Only 6 columns (missing cheating)
        let record = csv::StringRecord::from(vec![
            "01", "SHLJONKI", "Panga TC", "03:46:170", "00:50:202", "true"
        ]);
        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLe
            Pastel,2\nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();

        assert!(parse_player_row(&record, &ratings_map).is_none());
    }


    #[test]
    fn test_parse_player_row_invalid_time() {
        // Invalid time format
        let record = csv::StringRecord::from(vec![
            "01", "SHLJONKI", "Panga TC", "invalid", "00:50:202", "true", "false"
        ]);

        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLe Pastel,2
            \nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();

        assert!(parse_player_row(&record, &ratings_map).is_none());
    }

    #[test]
    fn test_parse_player_row_cheating_true() {
        let record = csv::StringRecord::from(vec![
            "01", "MUNJA", "Mystery", "1147:00:896", "05:00:000", "false", "true"
        ]);

        let car_ratings_content = "car_name,rating\nPanga TC,2\nHigh-Rod,0\nToyeca,4\nGrimlock,2\nLe Pastel,2
            \nUltima,1\nWild Ride,1\nFierro,3\nMystery,1\nEl Rapido,0";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();

        let player = parse_player_row(&record, &ratings_map).unwrap();
        assert!(player.cheating());
        assert!(!player.finished());
        assert_eq!(player.car_rating(), 1); // From mock data
    }

    // ========================================================================
    // SESSION PARSING TESTS
    // ========================================================================

    #[test]
    fn test_parse_session_single_track() {
        let csv_content = r#"Results,"Test Track",2
#,Player,Car,Time,BestLap,Finished,Cheating
01,"PLAYER1","Car A","01:00:000","00:30:000","true","false"
02,"PLAYER2","Car B","01:05:000","00:32:000","true","false"
"#;

        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();
        
        let car_ratings_path = "car_ratings.csv";
        let ratings_map = match car_ratings::load_car_ratings(car_ratings_path) {
            Ok(map) => map,
            Err(e) => {
                error!("Failed to load car ratings: {}", e);
                std::process::exit(1);
            }
        };
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].track(), "Test Track");
        assert_eq!(results[0].players().len(), 2);
    }

    #[test]
    fn test_parse_session_multiple_tracks() {
        let csv_content = r#"Results,"Track 1",2
#,Player,Car,Time,BestLap,Finished,Cheating
01,"PLAYER1","Car A","01:00:000","00:30:000","true","false"
Results,"Track 2",1
#,Player,Car,Time,BestLap,Finished,Cheating
01,"PLAYER2","Car B","02:00:000","01:00:000","true","false"
"#;

        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();

        let car_ratings_path = "car_ratings.csv";
        let ratings_map = match car_ratings::load_car_ratings(car_ratings_path) {
            Ok(map) => map,
            Err(e) => {
                error!("Failed to load car ratings: {}", e);
                std::process::exit(1);
            }
        };
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].track(), "Track 1");
        assert_eq!(results[1].track(), "Track 2");
    }

    #[test]
    fn test_parse_session_skips_header_rows() {
        let csv_content = r#"Results,"Test Track",1
#,Player,Car,Time,BestLap,Finished,Cheating
01,"PLAYER1","Car A","01:00:000","00:30:000","true","false"
"#;

        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();

        let car_ratings_path = "car_ratings.csv";
        let ratings_map = match car_ratings::load_car_ratings(car_ratings_path) {
            Ok(map) => map,
            Err(e) => {
                error!("Failed to load car ratings: {}", e);
                std::process::exit(1);
            }
        };
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        // Should only have 1 player, not 2 (header row skipped)
        assert_eq!(results[0].players().len(), 1);
    }

    #[test]
    fn test_parse_session_handles_empty_lines() {
        let csv_content = r#"Results,"Test Track",1

#,Player,Car,Time,BestLap,Finished,Cheating

01,"PLAYER1","Car A","01:00:000","00:30:000","true","false"

"#;
        
        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();
        
        let car_ratings_path = "car_ratings.csv";
        let ratings_map = match car_ratings::load_car_ratings(car_ratings_path) {
            Ok(map) => map,
            Err(e) => {
                error!("Failed to load car ratings: {}", e);
                std::process::exit(1);
            }
        };
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        assert_eq!(results[0].players().len(), 1);
    }

    // ========================================================================
    // INTEGRATION TESTS
    // ========================================================================

    #[test]
    fn test_full_csv_parsing() {
        // Simulate a realistic CSV snippet
        let csv_content = r#"Results,"Airport 1",3
#,Player,Car,Time,BestLap,Finished,Cheating
01,"SHLJONKI","Panga TC","03:46:170","00:50:202","true","false"
02,"SUZUKI","High-Rod","04:18:957","00:58:273","true","false"
03,"MUNJA","Mystery","1147:00:896","05:00:000","false","true"
Results,"Aspenside",2
#,Player,Car,Time,BestLap,Finished,Cheating
01,"CICI","Le Pastel","02:01:919","00:27:268","true","false"
02,"VIX_MASTERS","Ultima","02:10:351","00:30:118","true","false"
"#;
        
        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();
        
        // ONLY change this part - use mock data instead of file loading
        let ratings_map = create_mock_car_ratings();
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        assert_eq!(results.len(), 2);
        
        // First track
        assert_eq!(results[0].track(), "Airport 1");
        assert_eq!(results[0].players().len(), 3);
        assert_eq!(results[0].players()[0].name(), "SHLJONKI");
        assert!(results[0].players()[2].cheating()); // MUNJA cheated
        
        // Second track
        assert_eq!(results[1].track(), "Aspenside");
        assert_eq!(results[1].players().len(), 2);
    }

    #[test]
    fn test_validation_preserved_in_parsing() {
        // Test that truncation and default values work through full parse
        let csv_content = r#"Results,"Test",2
#,Player,Car,Time,BestLap,Finished,Cheating
01,"VERYLONGNAMETHATSHOULDTRUNCATE","VERYLONGCARNAMEHERE","01:00:000","00:30:000","true","false"
02,"","SHORTCAR","01:05:000","00:32:000","true","false"
"#;
        
        let temp_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp_file.path(), csv_content).unwrap();

        let car_ratings_content = "car_name,rating\nVERYLONGCARNAMEHERE,3\nSHORTCAR,1";
        let car_ratings_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(car_ratings_file.path(), car_ratings_content).unwrap();
        let ratings_map = car_ratings::load_car_ratings(car_ratings_file.path().to_str().unwrap()).unwrap();

        
        let results = parse_session(temp_file.path().to_str().unwrap(), &ratings_map).unwrap();
        
        // First player: name and car should be truncated to 15 chars
        assert_eq!(results[0].players()[0].name(), "VERYLONGNAMETHA");
        assert_eq!(results[0].players()[0].car(), "VERYLONGCARNAME");
        
        // Second player: empty name should become default
        assert_eq!(results[0].players()[1].name(), "SET YOUR NAME");
    }
}

