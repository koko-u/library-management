use crate::entity::authors;

#[derive(Debug, Clone, Eq, PartialEq, struct_mapper::MapFrom)]
#[map_from(authors::Model)]
pub struct AuthorRow {
    pub id: uuid::Uuid,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    #[map(with = "into_url")]
    pub website_url: Option<url::Url>,
    pub image_key: Option<String>,
}

fn into_url(website_url: Option<String>) -> Option<url::Url> {
    website_url.and_then(|url| url::Url::parse(&url).ok())
}
