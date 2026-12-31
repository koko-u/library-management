use crate::entity::users;

#[derive(Debug, Clone, Eq, PartialEq, struct_mapper::MapFrom)]
#[map_from(users::Model)]
pub struct UserRow {
    pub id: uuid::Uuid,
    pub display_name: Option<String>,
    pub is_active: bool,
}
