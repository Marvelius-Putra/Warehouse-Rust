use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(sqlx::FromRow, Debug, Serialize)]
pub struct Role{
    pub id: i64,
    pub name: String,
    pub created_at: Option<chrono:: DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono:: DateTime<chrono::Utc>>,
}

#[derive(sqlx::FromRow, Debug, Deserialize, Validate)]
pub struct RoleRequest{
    #[validate(length(min = 3))]
    pub name: String
}

#[derive(sqlx::FromRow, Debug, Serialize)]
pub struct RoleResponse{
    pub id: i64,
    pub name: String,
    pub count_user: i64
}

impl From<(Role, i64)> for RoleResponse {
   fn from((role, count_user): (Role, i64)) -> Self {
       Self {id: role.id, name: role.name, count_user}
   }
}