use axum::extract;
use axum::http;
use persistence::query;
use shared::errors;

use crate::features::categories::models;

#[utoipa::path(
    delete,
    path = "/{id}",
    params(
        ("id" = models::CategoryId, Path, description = "Category Id")
    ),
    description = "Delete Category by it's Id",
    tag = "Categories",
    responses(
        (status = 204, description = "No Content"),
        (status = 404, description = "the Product not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn delete_category(
    extract::Path(id): extract::Path<models::CategoryId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<http::StatusCode, errors::ApiError> {
    let deleted = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            query::categories::delete_by_id(tx, id.into_inner()).await
        })
        .await
        .map_err(errors::ServerError::from)?;

    match deleted {
        Some(_) => Ok(http::StatusCode::NO_CONTENT),
        None => {
            let error = errors::ClientError::not_found(format!("Category with id={id} not found"));
            Err(error.into())
        }
    }
}
