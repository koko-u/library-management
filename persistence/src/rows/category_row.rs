use crate::entity::categories;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CategoryRow {
    pub id: uuid::Uuid,
    pub name: String,
}

impl From<categories::Model> for CategoryRow {
    fn from(model: categories::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}
