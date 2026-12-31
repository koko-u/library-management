use crate::entity::categories;

#[derive(Debug, Clone, Eq, PartialEq, struct_mapper::MapFrom)]
#[map_from(categories::Model)]
pub struct CategoryRow {
    pub id: uuid::Uuid,
    pub name: String,
}
