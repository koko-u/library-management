use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::categories::commands;
use crate::features::categories::models;
use crate::features::categories::requests;
use crate::features::categories::responses;

#[utoipa::path(
    put,
    path = "/{id}",
    params(
        ("id" = models::CategoryId, Path, description = "Category Id")
    ),
    description = "Update Category by it's Id",
    request_body = requests::UpdateCategoryRequest,
    tag = "Categories",
    responses(
        (status = 200, description = "the Updated Category", body = responses::CategoryResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 404, description = "the Category not Found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_category(
    extract::Path(id): extract::Path<models::CategoryId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::UpdateCategoryRequest>,
) -> Result<axum::Json<responses::CategoryResponse>, errors::ApiError> {
    let commands::UpdateCategoryCommand { id, name } = request.validate_into(&db, id).await?;

    let updated = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            query::categories::update_by_id(tx, id.into_inner(), name).await
        })
        .await
        .map_err(errors::ServerError::from)?;

    match updated {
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
