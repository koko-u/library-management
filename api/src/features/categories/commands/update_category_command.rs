use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UpdateCategoryCommand {
    pub id: models::CategoryId,
    pub name: String,
}
