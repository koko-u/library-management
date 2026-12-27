use garde_report_macro::merge;
use shared::errors;
use shared::validators;

use crate::features::authors::commands;
use crate::features::authors::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct UpdateAuthorRequest {
    /// author name: omit to leave unchanged, null clears the stored value.
    #[serde(default)]
    #[garde(custom(validators::length_delta(0, 255, "chars")))]
    #[schema(value_type = Option<String>, max_length = 255)]
    pub name: field_delta::Delta<String>,

    /// birth date: omit to leave unchanged, null clears the stored value.
    #[serde(default)]
    #[garde(custom(validators::is_date_delta))]
    #[schema(value_type = Option<time::Date>)]
    pub birth_date: field_delta::Delta<String>,

    /// death date: omit to leave unchanged, null clears the stored value.
    #[serde(default)]
    #[garde(custom(validators::is_date_delta))]
    #[schema(value_type = Option<time::Date>)]
    pub death_date: field_delta::Delta<String>,

    /// biography: omit to leave unchanged, null clears the stored value.
    #[serde(default)]
    #[garde(custom(validators::length_delta(0, 4000, "chars")))]
    #[schema(value_type = Option<String>, max_length = 4000)]
    pub biography: field_delta::Delta<String>,

    /// website url: omit to leave unchanged, null clears the stored value.
    #[serde(default)]
    #[garde(custom(validators::is_url_delta))]
    #[schema(value_type = Option<url::Url>)]
    pub website_url: field_delta::Delta<String>,
}

impl UpdateAuthorRequest {
    pub async fn validate_into(
        self,
        author_id: models::AuthorId,
    ) -> Result<commands::UpdateAuthorCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // name should not be null
        let name_result = if self.name.is_clear() {
            let mut report = garde::Report::new();
            report.append(
                garde::Path::new("name"),
                garde::Error::new("name should not be set null"),
            );
            Err(report)
        } else {
            Ok(())
        };

        match (garde_result, name_result) {
            (Ok(_), Ok(_)) => {
                let birth_date = self.birth_date.map(|date| {
                    time::Date::parse(&date, &validators::DATE_FORMAT)
                        .expect("birth_date should be yyyy-mm-dd format")
                });
                let death_date = self.death_date.map(|date| {
                    time::Date::parse(&date, &validators::DATE_FORMAT)
                        .expect("death_date should be yyyy-mm-dd format")
                });
                let website_url = self
                    .website_url
                    .map(|url| url::Url::parse(&url).expect("website_url should be a valid URL"));

                Ok(commands::UpdateAuthorCommand {
                    id: author_id,
                    name: self.name.into_value(),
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
