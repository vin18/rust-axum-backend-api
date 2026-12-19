use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

pub async fn list_tasks(State(state): State<AppState>) -> Json<Vec<Task>> {
    let tasks = state.tasks.lock().unwrap();
    Json(tasks.clone())
}

pub async fn get_task(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<Json<Task>, StatusCode> {
    let tasks = state.tasks.lock().unwrap();
    tasks
        .iter()
        .find(|task| task.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> (StatusCode, Json<Task>) {
    let mut tasks = state.tasks.lock().unwrap();
    let mut next_id = state.next_id.lock().unwrap();

    let task = Task {
        id: *next_id,
        title: payload.title,
        done: payload.done,
    };

    tasks.push(task.clone());
    *next_id += 1;

    (StatusCode::CREATED, Json(task))
}

pub async fn update_task(
    Path(id): Path<u32>,
    State(state): State<AppState>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();
    let task = tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;

    if let Some(title) = payload.title {
        task.title = title;
    }
    if let Some(done) = payload.done {
        task.done = done;
    }

    Ok(Json(task.clone()))
}

pub async fn delete_task(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();
    let index = tasks
        .iter()
        .position(|task| task.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;

    tasks.remove(index);
    Ok(StatusCode::NO_CONTENT)
}
