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
                            Ok(DatePair::Pair {
                                birth_date,
                                death_date,
                            })
                        }
                    }
                    (e1, e2) => {
                        let mut report = garde::Report::new();
                        if e1.is_err() {
                            report.append(
                                garde::Path::new("birth_date"),
                                garde::Error::new(format!("date parse error: {:?}", self.birth_date)),
                            );
                        }
                        if e2.is_err() {
                            report.append(
                                garde::Path::new("death_date"),
                                garde::Error::new(format!("date parse error: {:?}", self.death_date)),
                            )
                        }

                        Err(report)
                    }
                }
            }
            (Some(birth_date), None) => {
                let birth_date = time::Date::parse(birth_date, &validators::DATE_FORMAT);
                match birth_date {
                    Ok(birth_date) => Ok(DatePair::BirthDate(birth_date)),
                    Err(_) => {
                        let mut report = garde::Report::new();
                        report.append(
                            garde::Path::new("birth_date"),
                            garde::Error::new(format!("date parse error: {:?}", self.birth_date)),
                        );

                        Err(report)
                    }
                }
            }
            (None, Some(death_date)) => {
                let death_date = time::Date::parse(death_date, &validators::DATE_FORMAT);
                match death_date {
                    Ok(death_date) => Ok(DatePair::DeathDate(death_date)),
                    Err(_) => {
                        let mut report = garde::Report::new();
                        report.append(
                            garde::Path::new("death_date"),
                            garde::Error::new(format!("date parse error: {:?}", self.birth_date)),
                        );

                        Err(report)
                    }
                }
            }
            (None, None) => Ok(DatePair::Empty),
        };

        match (garde_result, date_result) {
            (Ok(_), Ok(dates)) => {
                let name = self.name.expect("name is required");
                let birth_date = dates.birth_date().cloned();
                let death_date = dates.death_date().cloned();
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

enum DatePair {
    Pair {
        birth_date: time::Date,
        death_date: time::Date,
    },
    BirthDate(time::Date),
    DeathDate(time::Date),
    Empty,
}

impl DatePair {
    pub fn birth_date(&self) -> Option<&time::Date> {
        match self {
            DatePair::Pair { birth_date, .. } => Some(birth_date),
            DatePair::BirthDate(birth_date) => Some(birth_date),
            DatePair::DeathDate(_) => None,
            DatePair::Empty => None,
        }
    }
    pub fn death_date(&self) -> Option<&time::Date> {
        match self {
            DatePair::Pair { death_date, .. } => Some(death_date),
            DatePair::BirthDate(_) => None,
            DatePair::DeathDate(death_date) => Some(death_date),
            DatePair::Empty => None,
        }
    }
}
