// src/telemetry.rs

use tracing::{error, subscriber::set_global_default};
use tracing_subscriber::{layer::SubscriberExt, EnvFilter};
use tracing_log::LogTracer;

/// Initializes the global tracing subscriber.
/// 
/// This function sets up the logging infrastructure for the application.
/// It configures:
///
/// 1. Bridge: Connect legacy log to tracing.
/// 2. Filter: Define what to log (severity and module).
/// 3. Format: Define how it looks (pretty text vs. JSON).
/// 4. Init: Wire it all together and make it global.
/// 
/// 
/// # Panics
/// This function will panic if the subscriber is already initialized or if
/// the environment filter fails to parse (though we handle the parse error gracefully).
pub fn init_subscriber() {
    // 1. Bridge legacy 'log' crate to 'tracing'
    // This ensures that any external crates using 'log::info!' are captured.
    if let Err(e) = LogTracer::init() {
        error!("LogTracer init failed: {}", e);
    }


    // 2. Build the EnvFilter
    // Defaults to 'info' if RUST_LOG is not set.
    // # Example: Verbose parser, quiet server, normal watcher
    // RUST_LOG=race_tracker::parser=debug,race_tracker::server=error,race_tracker::watcher=info cargo run
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "race_tracker=info,actix_web=info,hyper=info".into());

    // 3. Build the fmt layer
    // We use .pretty() for development (colorful, detailed) or .json() for production.
    // For now, let's stick to the default (human-readable) but with file/line info.
    let fmt_layer = tracing_subscriber::fmt::layer()
        .pretty()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    // 4. Initialize the global subscriber
    // This MUST be called exactly once, typically at the very start of main().
    let subscriber = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer);

        if let Err(e) = set_global_default(subscriber) {
            error!("Tracing subscriber already initialized: {:?}", e)
        };
}