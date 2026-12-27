use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::authors::commands;
use crate::features::authors::models;
use crate::features::authors::requests;
use crate::features::authors::responses;

#[utoipa::path(
    patch,
    path = "/{id}",
    params(
        ("id" = models::AuthorId, Path, description = "Author Id")
    ),
    description = "Update Author by it's Id",
    request_body = requests::UpdateAuthorRequest,
    tag = "Authors",
    responses(
        (status = 200, description = "the Updated Author", body = responses::AuthorResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 404, description = "the Category not Found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn patch_author(
    extract::Path(author_id): extract::Path<models::AuthorId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::Json(request): extract::Json<requests::UpdateAuthorRequest>,
) -> Result<axum::Json<responses::AuthorResponse>, errors::ApiError> {
    let commands::UpdateAuthorCommand {
        id,
        name,
        birth_date,
        death_date,
        biography,
        website_url,
    } = request.validate_into(author_id).await?;

    let updated = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            query::authors::update_by_id(
                tx,
                id.into_inner(),
                name,
                birth_date,
                death_date,
                biography,
                website_url,
            )
            .await
        })
        .await
        .map_err(errors::ServerError::from)?;

    match updated {
        Some(row) => {
            let author: models::AuthorModel = row.into();
            let response = author.into();
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Author with id={id} not found"));
            Err(error.into())
        }
    }
}
