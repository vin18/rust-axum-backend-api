mod handlers;
mod models;
mod routes;
mod state;

use crate::state::AppState;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
