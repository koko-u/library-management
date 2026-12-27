use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UpdateAuthorCommand {
    pub id: models::AuthorId,
    pub name: Option<String>,
    pub birth_date: field_delta::Delta<time::Date>,
    pub death_date: field_delta::Delta<time::Date>,
    pub biography: field_delta::Delta<String>,
    pub website_url: field_delta::Delta<url::Url>,
}
