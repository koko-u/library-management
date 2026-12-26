use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::categories::models;
use crate::features::categories::responses;

#[utoipa::path(
    get,
    path = "",
    description = "Get All Categories",
    tag = "Categories",
    responses(
        (status = 200, description = "List of Categories", body = Vec<responses::CategoryResponse>),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_categories(
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<Vec<responses::CategoryResponse>>, errors::ApiError> {
    let rows = query::categories::select_all(&db).await?;
    let categories: Vec<models::CategoryModel> = rows.into_iter().map(|row| row.into()).collect();
    let response = categories.into_iter().map(|cat| cat.into()).collect();

    Ok(axum::Json(response))
}
