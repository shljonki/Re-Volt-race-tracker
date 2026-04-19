// src/watcher.rs

use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebouncedEvent, DebouncedEventKind};
use std::path::{Path};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use std::thread;
use std::sync::{Arc, Mutex};
use tracing::{info, error, warn, debug};
use actix_web::web;
use uuid::Uuid;

use crate::parser::parse_session;
use crate::server::AppState;
use crate::error::WatcherError;

#[tracing::instrument(name = "start_watcher",
    skip(
        state,
        ratings_map),
    fields(process = %Uuid::new_v4()))]
pub async fn start_watcher(
    csv_path: String,
    ratings_map: HashMap<String, u8>,
    state: web::Data<AppState>,
) -> Result<(), WatcherError> {
    info!("Initializing file watcher for: {}", csv_path);

    // 1. Resolve the absolute path of the target file.
    let target_path = Path::new(&csv_path)
        .canonicalize()
        .map_err(WatcherError::InitError)?;

    // 2. Get the parent directory as an OWNED PathBuf.
    let parent_dir = target_path.parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| {
            WatcherError::WatchError {
                path: csv_path.clone(), 
                source: notify::Error::new(notify::ErrorKind::Generic("Target path has no parent directory".to_string())),
            }
        })?;

    info!("Watching directory: {:?} for file: {:?}", parent_dir, target_path);

    // 3. Shared state for throttling
    let is_processing = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let last_parse_time = Arc::new(Mutex::new(Instant::now()));
    let cooldown_duration = Duration::from_secs(1);

    let mut debouncer = new_debouncer(
        Duration::from_millis(100), 
        move |res: Result<Vec<DebouncedEvent>, notify::Error>| {
            if let Ok(events) = res {
                for event in events {
                    if let DebouncedEventKind::Any = event.kind {
                        let event_path = event.path.canonicalize()
                            .unwrap_or_else(|_| event.path.clone());

                        // 4. CRITICAL FILTER: Only process if the path matches our target file.
                        if event_path == target_path {
                            // 5. Check Cooldown
                            let now = Instant::now();
                            let last_time = last_parse_time.lock().unwrap();

                            info!("event kind {:?}", event.kind);

                            // cooldown fixes infinite notification loop because when we parse/read session.csv
                            // OS sends more notifications which trigger more parsing and so on.
                            // with cooldown, reading of .csv will send notif within cd time and it will be ignored
                            // giving OS time to close .csv
                            if now.duration_since(*last_time) < cooldown_duration {
                                debug!("Ignoring event: Cooldown active ({:?} remaining)", cooldown_duration - now.duration_since(*last_time));
                                continue; 
                            }

                            drop(last_time); // Release lock

                            // 6. Check if already processing (Double-safety)
                            if is_processing.load(std::sync::atomic::Ordering::SeqCst) {
                                warn!("Refresh already in progress, 
                                    multiple threads are trying to save to a file.
                                    Skipping duplicate event.");
                                continue;
                            }

                            // 7. Mark as processing BEFORE spawning the thread
                            is_processing.store(true, std::sync::atomic::Ordering::SeqCst);

                            let path_str = event.path.display().to_string();
                            info!("Detected change in target file: {}", path_str);

                            let ratings_clone = ratings_map.clone();
                            let csv_path_clone = csv_path.clone();
                            let state_clone = state.clone();
                            
                            let processing_flag = is_processing.clone();
                            let last_parse_clone = last_parse_time.clone();

                            // 8. Spawn the parsing thread
                            thread::spawn(move || {
                                match parse_session(&csv_path_clone, &ratings_clone) {
                                    Ok(new_results) => {
                                        let mut results_guard = state_clone.results.lock().unwrap();
                                        *results_guard = Some(new_results);
                                        debug!("Data refreshed successfully.");
                                        
                                        // Update timestamp ONLY on success
                                        *last_parse_clone.lock().unwrap() = Instant::now();
                                    }
                                    Err(e) => {
                                        error!("Failed to re-parse session '{}': {}", csv_path_clone, e);
                                    }
                                }
                                processing_flag.store(false, std::sync::atomic::Ordering::SeqCst);
                            });
                        }
                    }
                }
            } else if let Err(e) = res {
                error!("Watcher error during event processing: {}", e);
            }
        }
    ).map_err(WatcherError::DebounceError)?; 

    // 10. Start watching
    debouncer.watcher()
        .watch(&parent_dir, RecursiveMode::NonRecursive)
        .map_err(|e| WatcherError::WatchError {
            path: parent_dir.display().to_string(),
            source: e,
        })?;

    info!("Watcher active. Waiting for changes...");

    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}