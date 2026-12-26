use persistence::rows;

use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CategoryModel {
    pub id: models::CategoryId,
    pub name: String,
}

impl From<rows::CategoryRow> for CategoryModel {
    fn from(row: rows::CategoryRow) -> Self {
        Self {
            id: row.id.into(),
            name: row.name,
        }
    }
}
