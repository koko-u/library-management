use crate::features::authors;
use crate::features::categories;
use crate::state;

pub fn public_routes() -> axum::Router<state::AppState> {
    axum::Router::new().route("/health-check", axum::routing::get(health_check))
}

#[utoipa::path(get, path = "/health-check", security(()))]
pub async fn health_check() -> &'static str {
    "Healthy!"
}

pub fn protected_routes() -> axum::Router<state::AppState> {
    axum::Router::new().nest(
        "/api",
        axum::Router::new()
            .nest("/categories", categories::router())
            .nest("/authors", authors::router()),
    )
}
