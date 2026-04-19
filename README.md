# Race Tracker

A real-time, cloud-native race score tracking dashboard built with Rust. It monitors a CSV file for changes, parses race results, calculates points, and serves a live-updating web dashboard with zero manual intervention.

Designed for racing communities (e.g., RVGL) to instantly visualize leaderboards as race sessions are exported.

# 🚀 Key Features

- Live File Watching: Automatically detects changes to the race results CSV file and updates the dashboard instantly.
- Real-Time Dashboard: A responsive web UI with dark/light mode toggle, showing live rankings, times, and car ratings.
- Smart Parsing: Handles duplicate player names, validates data, and calculates total points across multiple tracks.
- Production-Ready: Built with observability in mind (structured logging, tracing spans) and cloud-native configuration patterns.
- Zero Downtime: No restarts required; the application runs continuously and adapts to file changes on the fly.

# 🛠 Technology Stack

- Language: Rust (Memory safe, high performance)
- Web Framework: Actix-web (Fast, asynchronous HTTP server)
- File System: notify & notify-debouncer-mini (Robust file watching with cooldown protection)
- Data Parsing: csv crate (Efficient CSV processing)
- Configuration: config crate (Supports YAML files and Environment Variables)
- Observability: tracing ecosystem (Structured logging, spans, and dynamic log levels)
- CLI: clap (Command-line argument parsing)
- Frontend: Vanilla HTML/CSS/JS (No build step required, lightweight)

# 📂 Project Structure & File Setup

Directory Layout

Place your files in the following structure:

```
race-tracker/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config.rs
│   ├── parser.rs
│   ├── car_ratings.rs
│   ├── server.rs
│   ├── watcher.rs
│   ├── telemetry.rs
│   └── error.rs
├── configuration/
│   ├── base.yaml          # Default settings
│   ├── local.yaml         # Local overrides (optional)
│   └── production.yaml    # Production overrides (optional)
├── static/
│   └── index.html         # The web dashboard
├── session.csv            # ⚠️ INPUT: Place your race results here
└── car_ratings.csv        # ⚠️ INPUT: Car performance ratings
```

## 1. Configuration (configuration/)

The app uses a hierarchical configuration system.

- base.yaml: Default settings (always loaded).
- local.yaml: Overrides for local development (loaded if APP_ENV=local).
- production.yaml: Overrides for production (loaded if APP_ENV=production).

Example base.yaml:

    application:
      host: "127.0.0.1"
      port: 8000
      require_ssl: false
      csv_path: "session.csv"
      ratings_path: "car_ratings.csv"

Environment Variables (12-Factor App): Instead of command-line flags, use environment variables to control behavior:

- APP_ENV: Set to local (default) or production.
  - local: Binds to 127.0.0.1.
  - production: Binds to 0.0.0.0.
- RUST_LOG: Controls log verbosity (e.g., race_tracker=debug).

## 2. Input Files
session.csv (Race Results)

This file must follow a specific format. The app watches this file for changes.

**Format Requirements**:

- **Track Header**: Starts with Results,"Track Name",N where N is the participant count.
- **Column Header**: #,Player,Car,Time,BestLap,Finished,Cheating
- **Data Rows**: Comma-separated values.
- **Time Format**: MM:SS:mmm (e.g., 03:46:170).

**Example**:

    Results,"Airport 1",3
    #,Player,Car,Time,BestLap,Finished,Cheating
    1,SHLJONKI,Panga TC,03:46:170,00:50:202,true,false
    2,SUZUKI,High-Rod,04:18:957,00:58:273,true,false
    3,MUNJA,Mystery,1147:00:896,05:00:000,false,true

Note: The app automatically handles duplicate names by appending -fejk.
car_ratings.csv (Car Ratings)

A simple CSV mapping car names to integer ratings (0-10).

**Format**:

    car_name,rating
    Panga TC,2
    High-Rod,0
    Toyeca,4

# 🏃 How to Run
Prerequisites

- Rust installed (rustup)
- cargo

## 1. Build and Run (Development)

Navigate to the project root and run:
```
# Standard run (Local mode, logs at INFO level)
cargo run

# Run with detailed debugging logs
RUST_LOG=race_tracker=debug cargo run

# Run in Production mode (Binds to 0.0.0.0)
APP_ENV=production cargo run
```
## 2. Access the Dashboard

Once the server starts, open your browser:

- **Local**: http://127.0.0.1:8000
- **Production**: http://<YOUR_IP>:8000

**Features:**

- **Live Updates**: The page polls the API every 1 second. No refresh needed.
- **Theme Toggle**: Click the icon in the top-right to switch between Dark and Light modes.
- **Status Bar**: Shows connection status and last update time.

# 🔍 Observability & Logging

The app uses the tracing ecosystem for structured, high-performance logging.
Log Levels

Control verbosity via the RUST_LOG environment variable:

`cargo run` | INFO: Shows startup, errors, and major events.

`RUST_LOG=race_tracker=debug` | DEBUG: Shows file watcher events, parsing steps, and API requests.

`RUST_LOG=race_tracker=trace` | TRACE: Extremely verbose (every line of CSV processed).

## Understanding the Logs

The logs include Spans (context) to help you trace execution:

    INFO  race_tracker::parser: parse_session: path="session.csv"
    DEBUG race_tracker::parser: parse_session: Opening CSV file
    DEBUG race_tracker::parser: parse_session: Completed track: Airport 1 with 3 players
    INFO  race_tracker::parser: parse_session: Finished in 12.5ms

- parse_session: The span name.
- path="session.csv": Custom field added to the span.
- Finished in 12.5ms: Automatic duration calculation.

## Troubleshooting

- No updates on dashboard? Check logs for Watcher errors or Parse errors.
- App crashes on startup? Check APP_ENV and ensure configuration/*.yaml files exist.
- Wrong data? Verify session.csv format matches the example exactly.

# 🛡 Security & Production Notes

- Input Validation: All CSV data is validated; invalid rows are skipped with warnings.
- Graceful Shutdown: The app handles SIGINT (Ctrl+C) to stop the watcher and server cleanly.
- No SSL in Binary: For production, run behind a reverse proxy (Nginx/Caddy) to handle HTTPS.
- File Permissions: Ensure the app has read permissions for the CSV files.
