use axum::extract;
use axum::http;
use persistence::query;
use shared::errors;

use crate::features::authors::models;

#[utoipa::path(
    delete,
    path = "/{id}",
    params(
        ("id" = models::AuthorId, Path, description = "Author Id")
    ),
    description = "Delete Author by it's Id",
    tag = "Authors",
    responses(
        (status = 204, description = "No Content"),
        (status = 404, description = "the Product not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn delete_author(
    extract::Path(author_id): extract::Path<models::AuthorId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(storage): extract::State<storage::AwsStorage>,
) -> Result<http::StatusCode, errors::ApiError> {
    let deleted = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let deleted = query::authors::delete_by_id(tx, author_id.into_inner()).await?;
            if let Some(row) = &deleted
                && let Some(ref image_key) = row.image_key
            {
                storage.delete_public_data(image_key.clone()).await?;
            }

            Ok(deleted)
        })
        .await
        .map_err(errors::ServerError::from)?;

    match deleted {
        Some(_) => Ok(http::StatusCode::NO_CONTENT),
        None => {
            let error = errors::ClientError::not_found(format!("Author with id={author_id} not found"));
            Err(error.into())
        }
    }
}
