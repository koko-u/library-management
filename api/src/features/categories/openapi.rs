use crate::features::categories::handlers::*;
use crate::features::categories::models;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        get_categories,
        get_category_by_id,
        create_category,
        update_category,
        delete_category
    ),
    components(schemas(models::CategoryId))
)]
pub struct CategoriesApi;
