use garde_report_macro::merge;
use persistence::query;
use shared::errors;

use crate::features::categories::commands;
use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct UpdateCategoryRequest {
    #[garde(required, length(chars, max = 255))]
    #[schema(required, max_length = 255)]
    pub name: Option<String>,
}

impl UpdateCategoryRequest {
    pub async fn validate_into(
        self,
        db: &impl sea_orm::ConnectionTrait,
        category_id: models::CategoryId,
    ) -> Result<commands::UpdateCategoryCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        let name_result = match &self.name {
            Some(name) => {
                let found = query::categories::select_by_name(db, name).await?;
                match found {
                    Some(row) if row.id != category_id.into_inner() => {
                        // 変更しようとしているカテゴリ名が既に存在している
                        let mut report = garde::Report::new();
                        report.append(
                            garde::Path::new("name"),
                            garde::Error::new(format!("name={name} is already taken")),
                        );
                        Err(report)
                    }
                    _ => {
                        // name が登録されていないまたは指定した name が元と変更ない場合は ok
                        Ok(())
                    }
                }
            }
            None => {
                // name が入力されていない場合はバリデーションはスキップ
                Ok(())
            }
        };

        match (name_result, garde_result) {
            (Ok(_), Ok(_)) => Ok(commands::UpdateCategoryCommand {
                id: category_id,
                name: self.name.expect("name should be required."),
            }),
            (report1, report2) => {
                let report = merge!(report1, report2);
                let error = errors::ClientError::from(report);
                Err(error.into())
            }
        }
    }
}
