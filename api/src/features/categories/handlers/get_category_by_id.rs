use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::categories::models;
use crate::features::categories::responses;

#[utoipa::path(
    get,
    path = "/{id}",
    params(
        ("id" = models::CategoryId, Path, description = "Category Id")
    ),
    description = "Get Category by Id",
    tag = "Categories",
    responses(
        (status = 200, description = "Category Data", body = responses::CategoryResponse),
        (status = 404, description = "the Category is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_category_by_id(
    extract::Path(id): extract::Path<models::CategoryId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    let row = query::categories::select_by_id(&db, id.into_inner()).await?;
    match row {
        Some(row) => {
            let category: models::CategoryModel = row.into();
            let response = category.into();
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Category with id={id} not found"));
            Err(error.into())
        }
    }
}
