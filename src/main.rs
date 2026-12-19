use axum::{
    Router, 
    routing::get, 
    extract::{Path, Query}, 
    Json,
    http::StatusCode
}; 
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Clone)]
struct Task {
    id: u32,
    title: String,
    done: bool
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
    done: bool
}

fn seed_tasks() -> Vec<Task> {
    vec![
        Task { id: 1, title: "Task 1".to_string(), done: false },
        Task { id: 2, title: "Task 2".to_string(), done: true },
        Task { id: 3, title: "Task 3".to_string(), done: false },
    ]
}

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

async fn list_tasks() -> Json<Vec<Task>> {
    let tasks = seed_tasks();
    Json(tasks)
    
}

async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>, StatusCode> {
    let tasks = seed_tasks();
    tasks
        .into_iter()
        .find(|task| task.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn create_task(Json(payload): Json<CreateTask>) -> (StatusCode, Json<Task>) {
    let task = Task {
        id: 99,
        title: payload.title,
        done: payload.done,
    };
    (StatusCode::CREATED, Json(task))
}
