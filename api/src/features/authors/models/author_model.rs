use persistence::rows;

use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq, struct_mapper::MapFrom)]
#[map_from(rows::AuthorRow)]
pub struct AuthorModel {
    #[map(into)]
    pub id: models::AuthorId,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    #[map(skip, default)]
    pub image_url: Option<url::Url>,
}
