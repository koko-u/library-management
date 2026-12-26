use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct CategoryResponse {
    pub id: uuid::Uuid,
    pub name: String,
}

impl From<models::CategoryModel> for CategoryResponse {
    fn from(model: models::CategoryModel) -> Self {
        Self {
            id: model.id.into_inner(),
            name: model.name,
        }
    }
}
