use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema, struct_mapper::MapFrom)]
#[map_from(models::AuthorModel)]
pub struct AuthorResponse {
    pub id: models::AuthorId,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    pub image_url: Option<url::Url>,
}
