use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::authors::commands;
use crate::features::authors::models;
use crate::features::authors::requests;
use crate::features::authors::responses;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreateAuthorRequest,
    tag = "Authors",
    responses(
        (status = 201, description = "Created new Category", body = responses::AuthorResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_author(
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::CreateAuthorRequest>,
) -> Result<shared::responses::Created<responses::AuthorResponse>, errors::ApiError> {
    let commands::CreateAuthorCommand {
        name,
        birth_date,
        death_date,
        biography,
        website_url,
    } = request.validate_into().await?;

    let created: models::AuthorModel = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let created =
                query::authors::insert(tx, name, birth_date, death_date, biography, website_url).await?;
            Ok(created.into())
        })
        .await
        .map_err(errors::ServerError::from)?;

    let location = format!("/api/authors/{id}", id = created.id);
    let response = shared::responses::created(location, created.into());
    Ok(response)
}
