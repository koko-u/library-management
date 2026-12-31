use persistence::rows;

use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq, struct_mapper::MapFrom)]
#[map_from(rows::CategoryRow)]
pub struct CategoryModel {
    #[map(into)]
    pub id: models::CategoryId,
    pub name: String,
}
