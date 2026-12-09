use sqlx::query_as;
use crate::configs::db::DbPool;
use crate::models::role::{RoleRequest, RoleResponse};

pub async fn fetch_all_roles(pool: &DbPool)-> anyhow::Result<Vec<RoleResponse>>{
    let roles = query_as::<_, RoleResponse>(
        r#"
        SELECT r.id, r.name, COUNT(ur.user_Id) as count_user
        FROM public.roles r
        LEFT JOIN public.user_role ur ON r.id = ur.role_id
        GROUP BY r.id, r.name
        ORDER BY r.id DESC
        "#
    )
        .fetch_all(pool)
        .await?;
    Ok(roles)
}

pub async fn fetch_role_by_id(pool: &DbPool, id: i64) -> anyhow::Result<RoleResponse> {
    let role = query_as::<_, RoleResponse>(
        r#"
        SELECT r.id, r.name, COUNT(ur.user_id) as count_user
        FROM public.roles r
        LEFT JOIN public.user_role ur ON r.id = ur.role_id
        WHERE r.id = $1
        GROUP BY r.id, r.name
        ORDER BY r.id DESC
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    if let Some(role) = role {
        Ok(role)
    } else {
        Err(anyhow::anyhow!("Role not found"))
    }
}

pub async fn create_role(pool: &DbPool, role: RoleRequest) -> anyhow::Result<bool> {
    let result = sqlx::query(
        r#"
        INSERT INTO public.roles (name) VALUES ($1)
        "#
    )
    .bind(role.name)
    .execute(pool)
    .await?;

    Ok(true)
}

pub async fn update_role(pool: &DbPool, id: i64, role: RoleRequest) -> anyhow::Result<bool> {
    let result = sqlx::query(
        r#"
        UPDATE public.roles SET name = $1 WHERE id = $2
        "#
    )
    .bind(role.name)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(true)
}

pub async fn delete_role(pool: &DbPool, id: i64) -> anyhow::Result<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM public.roles WHERE id = $1
        "#
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}