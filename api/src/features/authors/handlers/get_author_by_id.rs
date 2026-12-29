use axum::extract;
use persistence::query;
use shared::errors;

use crate::features::authors::models;
use crate::features::authors::responses;

#[utoipa::path(
    get,
    path = "/{id}",
    params(
        ("id" = models::AuthorId, Path, description = "Author Id")
    ),
    description = "Get Author by Id",
    tag = "Authors",
    responses(
        (status = 200, description = "Author Data", body = responses::AuthorResponse),
        (status = 404, description = "the Author is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_author_by_id(
    extract::Path(author_id): extract::Path<models::AuthorId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(storage): extract::State<storage::AwsStorage>,
) -> Result<axum::Json<responses::AuthorResponse>, errors::ApiError> {
    let row = query::authors::select_by_id(&db, author_id.into_inner()).await?;
    match row {
        Some(row) => {
            let image_url = match &row.image_key {
                Some(image_key) => storage.get_public_url(image_key).await?,
                None => None,
            };

            let mut author: models::AuthorModel = row.into();
            author.image_url = image_url;

            let response = author.into();
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Author with id={author_id} not found"));
            Err(error.into())
        }
    }
}
