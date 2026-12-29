use axum::extract::DefaultBodyLimit;
use axum::routing;

use crate::features::authors::handlers;
use crate::state;

pub fn router() -> axum::Router<state::AppState> {
    axum::Router::new()
        .route(
            "/",
            routing::MethodRouter::new()
                .get(handlers::get_authors)
                .post(handlers::create_author),
        )
        .route(
            "/{id}",
            routing::MethodRouter::new()
                .get(handlers::get_author_by_id)
                .patch(handlers::patch_author)
                .delete(handlers::delete_author),
        )
        .nest(
            "/{id}",
            axum::Router::new()
                .route("/cover", routing::put(handlers::update_author_cover))
                .layer(DefaultBodyLimit::max(6 * 1024 * 1024)),
        )
}

//
