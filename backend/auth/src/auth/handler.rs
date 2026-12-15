use axum::{Router, routing::{get, post}};

use crate::auth::service::AuthService;


pub fn routes() -> Router<AuthService> {
    Router::new()
    .route("/auth/login", post(login))
    .route("/auth/register", post(signup))
    .route("/auth/refresh", post(refresh))
    .route("/auth/logout", post(logout))
}

async fn login() {

}

async fn signup() {
    
}

async fn refresh() {

}

async fn logout() {
    
}