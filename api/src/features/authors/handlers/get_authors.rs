use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::authors::models;
use crate::features::authors::responses;

#[utoipa::path(
    get,
    path = "",
    description = "Get All Authors",
    tag = "Authors",
    responses(
        (status = 200, description = "List of Authors", body = Vec<responses::AuthorResponse>),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_authors(
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<Vec<responses::AuthorResponse>>, errors::ApiError> {
    let rows = query::authors::select_all(&db).await?;
    let authors: Vec<models::AuthorModel> = rows.into_iter().map(|row| row.into()).collect();
    let response = authors.into_iter().map(|cat| cat.into()).collect();

    Ok(axum::Json(response))
}
