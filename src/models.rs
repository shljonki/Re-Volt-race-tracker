// ============================================================================
// src/models.rs
// ============================================================================

// Import serde traits for serialization/deserialization (needed for future API responses)
use serde::{Deserialize, Serialize};
// Import logging macros for tracking validation actions
use tracing::*;

// ============================================================================
// PLAYER SCORE STRUCT
// ============================================================================

/// Immutable data structure holding a single player's race performance.
/// All fields are private - enforced encapsulation means data can only be
/// created through the builder (which applies validation) and accessed via getters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerScore {
    name: String,
    car: String,
    total_time: f32,
    best_lap: f32,
    finished: bool,
    cheating: bool,
    points: u16,
    total_points: u16,
    car_rating: u8,
}

// ============================================================================
// PLAYER SCORE BUILDER STRUCT
// ============================================================================

/// Mutable builder struct used to construct PlayerScore instances.
/// Stores temporary field values during the building process.
/// Implements Default trait via derive macro (all fields implement Default).
#[derive(Debug, Clone, Default)]
pub struct PlayerScoreBuilder {
    name: String,
    car: String,
    total_time: f32,
    best_lap: f32,
    finished: bool,
    cheating: bool,
    points: u16,
    total_points: u16,
    car_rating: u8,
}

// ============================================================================
// PLAYER SCORE PUBLIC API
// ============================================================================

impl PlayerScore {
    /// Factory method to start building a new PlayerScore.
    /// Returns a fresh PlayerScoreBuilder with default values.
    pub fn builder() -> PlayerScoreBuilder {
        PlayerScoreBuilder::default()
    }

    // --- Getter Methods ---
    // All fields are private, so these are the only way to access data.
    // String fields return &str references to avoid cloning.
    // Primitive fields (f64, bool) are copied directly.
    pub fn name(&self) -> &str { &self.name }
    pub fn car(&self) -> &str { &self.car }
    pub fn total_time(&self) -> f32 { self.total_time }
    pub fn best_lap(&self) -> f32 { self.best_lap }
    pub fn finished(&self) -> bool { self.finished }
    pub fn points(&self) -> u16 { self.points }
    pub fn cheating(&self) -> bool { self.cheating }
    pub fn total_points(&self) -> u16 { self.total_points }
    pub fn car_rating(&self) -> u8 { self.car_rating }
}

// ============================================================================
// PLAYER SCORE BUILDER IMPLEMENTATION
// ============================================================================

impl PlayerScoreBuilder {
    // --- Builder Methods ---
    // Each method takes `mut self`, modifies one field, and returns `Self`.
    // This enables fluent method chaining: .name().car().total_time().build()
    // Uses `impl Into<String>` to accept both &str and String inputs.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }

    pub fn car(mut self, value: impl Into<String>) -> Self {
        self.car = value.into();
        self
    }

    pub fn total_time(mut self, value: f32) -> Self {
        self.total_time = value;
        self
    }

    pub fn best_lap(mut self, value: f32) -> Self {
        self.best_lap = value;
        self
    }

    pub fn finished(mut self, value: bool) -> Self {
        self.finished = value;
        self
    }

    pub fn cheating(mut self, value: bool) -> Self {
        self.cheating = value;
        self
    }

    pub fn points(mut self, value: u16) -> Self {
        self.points = value;
        self
    }

    pub fn total_points(mut self, value: u16) -> Self {
        self.total_points = value;
        self
    }

    pub fn car_rating(mut self, value: u8) -> Self {
        self.car_rating = value;
        self
    }

    // --- Build Method ---
    // The ONLY way to create a PlayerScore.
    // Applies validation rules before returning the final struct:
    // 1. Truncates name/car to max 10 Unicode characters
    // 2. Sets name to "SET YOUR NAME" if empty after truncation
    pub fn build(self) -> PlayerScore {
        // Validation 1: Truncate name to max 15 Unicode characters
        let mut name = self.name.trim().chars().take(15).collect::<String>();
        
        // Log if truncation occurred
        if name.len() < self.name.len() {
            debug!("Truncated player name from {} to {} chars: '{}' → '{}'", 
                   self.name.len(), name.len(), self.name, name);
        }

        // Validation 2: If name is empty after truncation, set default value
        if name.is_empty() {
            warn!("Empty player name detected, setting default: 'SET YOUR NAME'");
            name = "SET YOUR NAME".to_string();
        }
        
        // Validation 3: Truncate car to max 15 Unicode characters
        // Explicitly type the local variable to help the compiler
        let car: String = self.car.chars().take(15).collect();
        
        // Log if car truncation occurred
        if car.len() < self.car.len() {
            debug!("Truncated car name from {} to {} chars: '{}' → '{}'", 
                   self.car.len(), car.len(), self.car, car);
        }

        // INFO log for every PlayerScore created
        trace!("Created PlayerScore: {} | Car: {} | Time: {:.3}s | Finished: {} | Cheating: {} | Total_points: {}", 
              name, car, self.total_time, self.finished, self.cheating, self.total_points);

        PlayerScore {
            name,
            car,
            total_time: self.total_time,
            best_lap: self.best_lap,
            finished: self.finished,
            cheating: self.cheating,
            points: self.points,
            total_points: self.total_points,
            car_rating: self.car_rating,
        }
    }
}

// ============================================================================
// RACE RESULT STRUCT
// ============================================================================

/// Immutable data structure holding results for a single track session.
/// Contains track metadata and a vector of all player scores.
/// All fields are private - enforced encapsulation.
#[derive(Debug, Clone)]
#[derive(serde::Serialize)]
pub struct RaceResult {
    track: String,
    players: Vec<PlayerScore>,
}

// ============================================================================
// RACE RESULT BUILDER STRUCT
// ============================================================================

/// Mutable builder struct used to construct RaceResult instances.
/// Stores temporary field values during the building process.
/// Implements Default trait via derive macro (all fields implement Default).
#[derive(Debug, Clone, Default)]
pub struct RaceResultBuilder {
    track: String,
    participants: usize,
    players: Vec<PlayerScore>,
}

// ============================================================================
// RACE RESULT PUBLIC API
// ============================================================================

impl RaceResult {
    /// Factory method to start building a new RaceResult.
    /// Returns a fresh RaceResultBuilder with default values.
    pub fn builder() -> RaceResultBuilder {
        RaceResultBuilder::default()
    }

    // --- Getter Methods ---
    // String fields return &str references.
    // usize is copied directly.
    // players() returns a slice (&[]) for immutable iteration.
    // players_mut() returns a mutable reference for modification.
    pub fn track(&self) -> &str { &self.track }
    pub fn players(&self) -> &[PlayerScore] { &self.players }
    pub fn players_mut(&mut self) -> &mut Vec<PlayerScore> { &mut self.players }
}

// ============================================================================
// RACE RESULT BUILDER IMPLEMENTATION
// ============================================================================

impl RaceResultBuilder {
    // --- Builder Methods ---
    // Same pattern as PlayerScoreBuilder: take `mut self`, modify field, return `Self`.
    pub fn track(mut self, value: impl Into<String>) -> Self {
        self.track = value.into();
        self
    }

    pub fn participants(mut self, value: usize) -> Self {
        self.participants = value;
        self
    }

    pub fn players(mut self, value: Vec<PlayerScore>) -> Self {
        self.players = value;
        self
    }

    // Convenience method to add a single player incrementally.
    pub fn add_player(mut self, player: PlayerScore) -> Self {
        self.players.push(player);
        self
    }

    // Convenience method to add multiple players from an iterator.
    pub fn extend_players(mut self, players: impl IntoIterator<Item = PlayerScore>) -> Self {
        self.players.extend(players);
        self
    }

    // --- Build Method ---
    // The ONLY way to create a RaceResult.
    // Transfers ownership of builder fields to the final struct.
    pub fn build(self) -> RaceResult {
        debug!("Building RaceResult for track '{}' with {} players", 
               self.track, self.players.len());
        
        // INFO log for every RaceResult created
        info!("Created RaceResult: Track '{}' | Participants: {} | Players: {}", 
              self.track, self.participants, self.players.len());
        
        RaceResult {
            track: self.track,
            players: self.players,
        }
    }
}

// ============================================================================
// UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // PLAYER SCORE BUILDER TESTS
    // ========================================================================

    #[test]
    fn test_player_score_builder_normal_values() {
        let player = PlayerScore::builder()
            .name("SHLJONKI")
            .car("Panga TC")
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        assert_eq!(player.name(), "SHLJONKI");
        assert_eq!(player.car(), "Panga TC");
        assert_eq!(player.total_time(), 226.170);
        assert_eq!(player.best_lap(), 50.202);
        assert!(player.finished());
        assert!(!player.cheating());
    }

    #[test]
    fn test_player_score_name_truncation_15_chars() {
        // Name longer than 15 chars should be truncated
        let player = PlayerScore::builder()
            .name("THISISWAYTOOLONG") // 16 chars
            .car("Panga TC")
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        assert_eq!(player.name().len(), 15);
        assert_eq!(player.name(), "THISISWAYTOOLON");
    }

    #[test]
    fn test_player_score_name_empty_default() {
        // Empty name should become "SET YOUR NAME"
        let player = PlayerScore::builder()
            .name("")
            .car("Panga TC")
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        assert_eq!(player.name(), "SET YOUR NAME");
    }

    #[test]
    fn test_player_score_name_whitespace_only_default() {
        // Whitespace-only name should be treated as "SET YOUR NAME"
        let player = PlayerScore::builder()
            .name("   ")
            .car("Panga TC")
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        // Note: whitespace counts as characters, so this won't trigger default
        // If you want whitespace to trigger default, add .trim() in build()
        assert_eq!(player.name(), "SET YOUR NAME"); // 3 spaces, truncated to 3
    }

    #[test]
    fn test_player_score_car_truncation_15_chars() {
        // Car longer than 15 chars should be truncated
        let player = PlayerScore::builder()
            .name("SHLJONKI")
            .car("SUPERLONGCARNAME") // 18 chars
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        assert_eq!(player.car().len(), 15);
        assert_eq!(player.car(), "SUPERLONGCARNAM");
    }

    #[test]
    fn test_player_score_default_values() {
        let builder = PlayerScoreBuilder::default();
        assert_eq!(builder.name, "");
        assert_eq!(builder.car, "");
        assert_eq!(builder.total_time, 0.0);
        assert_eq!(builder.best_lap, 0.0);
        assert!(!builder.finished);
        assert!(!builder.cheating);
    }

    // ========================================================================
    // RACE RESULT BUILDER TESTS
    // ========================================================================

    #[test]
    fn test_race_result_builder_normal_values() {
        let player = PlayerScore::builder()
            .name("SHLJONKI")
            .car("Panga TC")
            .total_time(226.170)
            .best_lap(50.202)
            .finished(true)
            .cheating(false)
            .build();

        let result = RaceResult::builder()
            .track("Airport 1")
            .participants(11)
            .add_player(player)
            .build();

        assert_eq!(result.track(), "Airport 1");
        assert_eq!(result.players().len(), 1);
    }

    #[test]
    fn test_race_result_builder_extend_players() {
        let player1 = PlayerScore::builder()
            .name("PLAYER1")
            .car("Car1")
            .total_time(100.0)
            .best_lap(30.0)
            .finished(true)
            .cheating(false)
            .build();

        let player2 = PlayerScore::builder()
            .name("PLAYER2")
            .car("Car2")
            .total_time(110.0)
            .best_lap(32.0)
            .finished(true)
            .cheating(false)
            .build();

        let result = RaceResult::builder()
            .track("Test Track")
            .participants(2)
            .extend_players(vec![player1, player2])
            .build();

        assert_eq!(result.players().len(), 2);
    }

    #[test]
    fn test_race_result_default_values() {
        let builder = RaceResultBuilder::default();
        assert_eq!(builder.track, "");
        assert_eq!(builder.participants, 0);
        assert_eq!(builder.players.len(), 0);
    }
}