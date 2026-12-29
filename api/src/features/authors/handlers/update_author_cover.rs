use axum::extract;
use axum_typed_multipart;
use persistence::query;
use shared::errors;

use crate::features::authors::models;
use crate::features::authors::requests;
use crate::features::authors::responses;

#[utoipa::path(
    put,
    path = "/{id}/cover",
    description = "create or update the author's cover image",
    params(
        ("id" = models::AuthorId, Path, description = "Author Id")
    ),
    request_body(
        content = requests::UpdateAuthorCoverRequest,
        content_type = "multipart/form-data",
    ),
    tag = "Authors",
    responses(
        (status = 200, description = "Updated Authors data", body = responses::AuthorResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_author_cover(
    extract::Path(author_id): extract::Path<models::AuthorId>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(storage): extract::State<storage::AwsStorage>,
    axum_typed_multipart::TypedMultipart(request): axum_typed_multipart::TypedMultipart<
        requests::UpdateAuthorCoverRequest,
    >,
) -> Result<axum::Json<responses::AuthorResponse>, errors::ApiError> {
    // tracing::debug!(name = ?request.file.metadata.name);
    // tracing::debug!(file_name = ?request.file.metadata.file_name);
    // tracing::debug!(content_type = ?);

    let row = query::authors::select_by_id(&db, author_id.into_inner()).await?;
    let Some(author) = row else {
        let error = errors::ClientError::not_found(format!("Author with id={author_id} not found"));
        return Err(error.into());
    };

    let key = format!("authors/{}", rslug::slugify!(&author.name));
    let content_type = request
        .file
        .metadata
        .content_type
        .unwrap_or("application/octet-stream".to_string());
    storage
        .put_public_data(key.clone(), content_type, request.file.contents)
        .await?;

    let image_url = storage.get_public_url(key.clone()).await?;

    let mut model: models::AuthorModel = author.into();
    model.image_url = image_url;
    Ok(axum::Json(model.into()))
}
