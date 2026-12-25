#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UserRow {
    pub id: uuid::Uuid,
    pub display_name: Option<String>,
    pub is_active: bool,
}

impl From<crate::entity::users::Model> for UserRow {
    fn from(model: crate::entity::users::Model) -> Self {
        Self {
            id: model.id,
            display_name: model.display_name,
            is_active: model.is_active,
        }
    }
}
