// src/main.rs

use clap::Parser;
use std::net::TcpListener;

use race_tracker::config::{get_configuration};
use race_tracker::parser::parse_session;
use race_tracker::car_ratings::load_car_ratings;
use race_tracker::server;
use race_tracker::watcher;
use race_tracker::error::{AppError, ServerError};
use race_tracker::server::AppState;
use race_tracker::telemetry;

use actix_web::web;
use tracing::{info, error};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the session CSV file (overrides config)
    #[arg(short = 'c', long)]
    csv: Option<String>,

    /// Path to car ratings CSV file (overrides config)
    #[arg(short = 'r', long = "car-ratings")]
    car_ratings: Option<String>,

    #[arg(short = 'p', long = "production")]
    production: bool,

    #[arg(short, long, default_value_t = false)]
    json: bool,

    /// Override config port (optional)
    #[arg(long)]
    port: Option<u16>,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    telemetry::init_subscriber();
    info!("starting race tracker app");
    let args = Args::parse();

    // 1. Load Configuration
    let settings = match get_configuration() {
        Ok(mut s) => {
            if args.production{
                s.application.host = "0.0.0.0".to_string();
                s
            }
            else {s}
        }
        Err(e) => {
            error!(error = %e, "Failed to load configuration. Aborting");
            return Err(AppError::Config(e)); 
        }
    };

    // 2. Load Static Data (Car Ratings) ONCE
    let ratings_path = args.car_ratings.unwrap_or(settings.application.ratings_path);
    info!("Loading car ratings from: {}", ratings_path);
    let ratings_map = load_car_ratings(&ratings_path)?;
    info!("Loaded {} car ratings.", ratings_map.len());

    // 3. Prepare Paths
    let csv_path = args.csv.unwrap_or(settings.application.csv_path);
    info!("Watching session CSV: {}", csv_path);

    // 4. Initial Parse
    info!("Parsing initial session data...");
    let initial_results = parse_session(&csv_path, &ratings_map)?;

    // 5. Setup AppState
    let app_state = web::Data::new(AppState {
        results: std::sync::Mutex::new(Some(initial_results)),
        csv_path: csv_path.clone(),
    });

    // 6. Bind Listener
    let addr = format!("{}:{}", settings.application.host, settings.application.port);
    let listener = TcpListener::bind(&addr)?;

    // 7. log Startup
    let actual_addr = listener.local_addr()
        .map_err(ServerError::RuntimeError)?;
    info!("Starting server on {}", actual_addr);

    // 8. Spawn Watcher Task
    let state_clone = app_state.clone();
    let csv_path_clone = csv_path.clone();
    let ratings_map_clone = ratings_map.clone();

    tokio::spawn(async move {
        if let Err(e) = watcher::start_watcher(csv_path_clone, ratings_map_clone, state_clone).await {
            tracing::error!(error = %e, "Watcher task crashed");
        }
    });

    // 9. Start Server
    info!("starting server");
    server::run_server(listener, app_state).await?;

    Ok(())
}