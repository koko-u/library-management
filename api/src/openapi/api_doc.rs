use crate::routes::__path_health_check;

mod security_addon;

const MODIFIER: security_addon::SecurityAddon = security_addon::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        health_check
    ),
    nest(
    ),
    modifiers(
       &MODIFIER
    )
)]
pub struct ApiDoc;
