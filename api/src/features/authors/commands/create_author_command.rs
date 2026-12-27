#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CreateAuthorCommand {
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
}
