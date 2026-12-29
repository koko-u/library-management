use axum_typed_multipart::FieldData;
use axum_typed_multipart::TryFromMultipart;

#[derive(Debug, TryFromMultipart, utoipa::ToSchema)]
pub struct UpdateAuthorCoverRequest {
    /// author's cover image (upto 5MiB)
    #[form_data(limit = "5MiB")]
    #[schema(value_type = String, format = Binary)]
    pub file: FieldData<bytes::Bytes>,
}
