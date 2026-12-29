use crate::entity::authors;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AuthorRow {
    pub id: uuid::Uuid,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    pub image_key: Option<String>,
}

impl From<authors::Model> for AuthorRow {
    fn from(model: authors::Model) -> Self {
        let website_url = model.website_url.and_then(|url| url::Url::parse(&url).ok());
        Self {
            id: model.id,
            name: model.name,
            birth_date: model.birth_date,
            death_date: model.death_date,
            biography: model.biography,
            website_url,
            image_key: model.image_key,
        }
    }
}
