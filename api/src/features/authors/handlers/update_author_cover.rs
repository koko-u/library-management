use std::path;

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
    let mut ext = "bin".to_string();
    if let Some(file_name) = request.file.metadata.file_name {
        let path = path::Path::new(&file_name);
        if let Some(ext1) = path.extension()
            && let Some(ext2) = ext1.to_str()
        {
            ext = ext2.to_string();
        }
    }
    let content_type = request
        .file
        .metadata
        .content_type
        .unwrap_or("application/octet-stream".to_string());

    let author = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let row = query::authors::select_by_id(tx, author_id.into_inner()).await?;
            let author = match row {
                Some(row) => {
                    let key = format!("authors/{}.{}", rslug::slugify!(&row.name), ext);
                    storage
                        .put_public_data(key.clone(), content_type, request.file.contents)
                        .await?;

                    let updated = query::authors::update_image_key(tx, row.id, key.clone()).await?;

                    match updated {
                        Some(updated) => {
                            let image_url = storage.get_public_url(key.clone()).await?;
                            let mut author: models::AuthorModel = updated.into();
                            author.image_url = image_url;

                            Some(author)
                        }
                        None => None,
                    }
                }
                None => None,
            };
            Ok(author)
        })
        .await
        .map_err(errors::ServerError::from)?;

    match author {
        Some(author) => Ok(axum::Json(author.into())),
        None => {
            let error = errors::ClientError::not_found(format!("Author with id={author_id} not found"));
            Err(error.into())
        }
    }
}
