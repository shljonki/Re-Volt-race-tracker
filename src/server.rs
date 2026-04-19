// src/server.rs

use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use actix_files as fs;
use std::sync::Mutex;
use std::net::TcpListener;
use tracing::{self, trace};

use crate::models::RaceResult;
use crate::error::ServerError;

#[derive(Debug)]
pub struct AppState {
    pub results: Mutex<Option<Vec<RaceResult>>>,
    pub csv_path: String,
}

async fn get_json_data(data: web::Data<AppState>) -> impl Responder {
    let results = data.results.lock().unwrap();
    trace!("get_json_data");
    if let Some(ref res) = *results {
        if let Some(last_track) = res.last() {
            return HttpResponse::Ok().json(last_track);
        }
    }

    HttpResponse::NotFound().body("No tracks found")
}

// 2. Dashboard Endpoint 
async fn dashboard() -> actix_web::Result<fs::NamedFile> {
    fs::NamedFile::open_async("static/index.html").await.map_err(|e| {
        actix_web::error::ErrorInternalServerError(format!("Dashboard file not found: {}", e))
    })
}

/// Starts the server using the provided TcpListener.
pub async fn run_server(listener: TcpListener, app_state:  web::Data::<AppState>) -> Result<(), ServerError> {
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/", web::get().to(dashboard))
            .route("/revoltjsondata", web::get().to(get_json_data))
    })
    .listen(listener)
    .map_err(ServerError::BindError)?
    .run()
    .await
    .map_err(ServerError::RuntimeError)?;

    Ok(())
}