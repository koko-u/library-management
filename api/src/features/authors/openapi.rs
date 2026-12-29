use crate::features::authors::handlers::*;
use crate::features::authors::models;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        get_authors,
        get_author_by_id,
        create_author,
        patch_author,
        delete_author,
        update_author_cover
    ),
    components(schemas(models::AuthorId))
)]
pub struct AuthorsApi;
