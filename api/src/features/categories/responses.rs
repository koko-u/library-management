use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema, struct_mapper::MapFrom)]
#[map_from(models::CategoryModel)]
pub struct CategoryResponse {
    pub id: models::CategoryId,
    pub name: String,
}
