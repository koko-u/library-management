use persistence::rows;

use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AuthorModel {
    pub id: models::AuthorId,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    pub image_url: Option<url::Url>,
}

impl From<rows::AuthorRow> for AuthorModel {
    fn from(row: rows::AuthorRow) -> Self {
        Self {
            id: row.id.into(),
            name: row.name,
            birth_date: row.birth_date,
            death_date: row.death_date,
            biography: row.biography,
            website_url: row.website_url,
            image_url: None,
        }
    }
}
