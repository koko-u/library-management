use crate::features::authors::openapi::AuthorsApi;
use crate::features::categories::openapi::CategoriesApi;
use crate::routes::__path_health_check;

mod security_addon;

const MODIFIER: security_addon::SecurityAddon = security_addon::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        health_check
    ),
    nest(
        (path = "/api/categories", api = CategoriesApi),
        (path = "/api/authors", api = AuthorsApi),
    ),
    modifiers(
       &MODIFIER
    )
)]
pub struct ApiDoc;
