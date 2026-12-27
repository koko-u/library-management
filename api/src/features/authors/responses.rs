use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct AuthorResponse {
    pub id: models::AuthorId,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    pub image_url: Option<url::Url>,
}

impl From<models::AuthorModel> for AuthorResponse {
    fn from(model: models::AuthorModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
            birth_date: model.birth_date,
            death_date: model.death_date,
            biography: model.biography,
            website_url: model.website_url,
            image_url: model.image_url,
        }
    }
}
