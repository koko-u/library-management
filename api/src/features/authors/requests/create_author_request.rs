use garde_report_macro::merge;
use shared::errors;
use shared::validators;

use crate::features::authors::commands;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct CreateAuthorRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub name: Option<String>,
    #[garde(custom(validators::is_date_opt))]
    pub birth_date: Option<String>,
    #[garde(custom(validators::is_date_opt))]
    pub death_date: Option<String>,
    #[garde(length(max = 4000))]
    pub biography: Option<String>,
    #[garde(url)]
    pub website_url: Option<String>,
}

impl CreateAuthorRequest {
    pub async fn validate_into(self) -> Result<commands::CreateAuthorCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        let date_result = match (&self.birth_date, &self.death_date) {
            (Some(birth_date), Some(death_date)) => {
                let birth_date = time::Date::parse(birth_date, &validators::DATE_FORMAT);
                let death_date = time::Date::parse(death_date, &validators::DATE_FORMAT);
                match (birth_date, death_date) {
                    (Ok(birth_date), Ok(death_date)) => {
                        if birth_date > death_date {
                            let mut report = garde::Report::new();
                            let path_birth = garde::Path::new("birth_date");
                            let path_death = garde::Path::new("death_date");
                            let error = garde::Error::new(format!(
                                "birth date and death date are reversed. {birth_date}, {death_date}"
                            ));
                            report.append(path_birth, error.clone());
                            report.append(path_death, error.clone());
                            Err(report)
                        } else {
                            Ok(Some((birth_date, death_date)))
                        }
                    }
                    _ => Ok(None),
                }
            }
            _ => Ok(None),
        };

        match (garde_result, date_result) {
            (Ok(_), Ok(dates)) => {
                let name = self.name.expect("name is required");
                let birth_date = dates.map(|a| a.0);
                let death_date = dates.map(|a| a.1);
                let website_url = self.website_url.and_then(|url| url.parse::<url::Url>().ok());
                Ok(commands::CreateAuthorCommand {
                    name,
                    birth_date,
                    death_date,
                    biography: self.biography,
                    website_url,
                })
            }
            (report1, report2) => {
                let report = merge!(report1, report2);
                let error = errors::ClientError::from(report);
                Err(error.into())
            }
        }
    }
}
