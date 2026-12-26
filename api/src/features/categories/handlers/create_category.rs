use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::categories::commands;
use crate::features::categories::models;
use crate::features::categories::requests;
use crate::features::categories::responses;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreateCategoryRequest,
    tag = "Categories",
    responses(
        (status = 201, description = "Created new Category", body = responses::CategoryResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_category(
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::CreateCategoryRequest>,
) -> Result<shared::responses::Created<responses::CategoryResponse>, errors::ApiError> {
    let commands::CreateCategoryCommand { name } = request.validate_into(&db).await?;

    let created: models::CategoryModel = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let created = query::categories::insert(tx, name).await?;
            Ok(created.into())
        })
        .await
        .map_err(errors::ServerError::from)?;

    let location = format!("/api/category/{id}", id = created.id);
    let response = shared::responses::created(location, created.into());
    Ok(response)
}
