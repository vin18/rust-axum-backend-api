use axum::{Router, routing::get, extract::{Path, Query}}; 
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(handler))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "OK"
}

async fn handler() -> &'static str {
    "Hello, World!"
}

async fn list_tasks(Query(params): Query<HashMap<String, String>>) -> String {
    let filter = params
        .get("done")
        .map(|s| s.as_str())
        .unwrap_or("everything");
    format!("Listing tasks with filter: {}", filter)
}

async fn get_task(Path(id): Path<u32>) -> String {
    format!("Getting task with id: {}", id)
}

async fn create_task() -> &'static str {
    "Creating task"
}
