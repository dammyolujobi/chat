use axum::{Router, routing::{get}};
use tokio::{net::TcpListener};
use crate::database::db;
mod schemas;
mod database;
mod utils;
mod routers;


#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    
    let pool = db::create_pool().await;

    let app:Router<> = Router::new().route("/", get(root))
    .route("/users",get(list_users).post(create_user)).with_state(pool);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Listening on port 3000");
    axum::serve(listener,app).await.unwrap();

}   

async fn root() {

}

async fn list_users() {

}
async fn create_user() {

}