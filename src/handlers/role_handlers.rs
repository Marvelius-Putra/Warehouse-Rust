use axum::{extract::{State, Path}, http::StatusCode, Json};
use validator::Validate;
use crate::{utils::response::{error_response, success_response}, models::role::{RoleResponse, RoleRequest}, repositories::role_repository};
use crate::configs::db::DbPool;
use crate::utils::response::{ApiResponse, ErrorResponse};
use crate::utils::validation::validation_errors_to_message;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
}

pub async fn get_all_roles(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<ApiResponse<Vec<RoleResponse>>>), (StatusCode, Json<ErrorResponse>)> {
    let roles = role_repository::fetch_all_roles(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error saat mengambil roles: {:?}", e);
            error_response(
                "Database error saat mengambil roles".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })?;

    Ok(success_response(roles))
}

pub async fn create_role(
    State(state): State<AppState>,
    Json(role): Json<RoleRequest>,
) -> Result<(StatusCode, Json<ApiResponse<bool>>), (StatusCode, Json<ErrorResponse>)> {
    if let Err(e) = role.validate() {
        let message = validation_errors_to_message(&e);
        return Err(error_response(message, StatusCode::BAD_REQUEST));
    }

    let created = role_repository::create_role(&state.pool, role)
        .await
        .map_err(|e| {
            tracing::error!("Database error saat membuat role: {:?}", e);
            error_response(
                "Database error saat membuat role".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })?;

    Ok(success_response(created))
}

pub async fn update_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(role): Json<RoleRequest>,
) -> Result<(StatusCode, Json<ApiResponse<bool>>), (StatusCode, Json<ErrorResponse>)> {
    if let Err(e) = role.validate() {
        let message = validation_errors_to_message(&e);
        return Err(error_response(message, StatusCode::BAD_REQUEST));
    }

    let updated = role_repository::update_role(&state.pool, id, role)
        .await
        .map_err(|e| {
            tracing::error!("Database error saat mengubah role: {:?}", e);
            error_response(
                "Database error saat mengubah role".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })?;

    Ok(success_response(updated))
}

pub async fn get_role_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<ApiResponse<RoleResponse>>), (StatusCode, Json<ErrorResponse>)> {
    let role = role_repository::fetch_role_by_id(&state.pool, id)
        .await
        .map_err(|e| {
            tracing::error!("Database error saat mengambil role: {:?}", e);
            if e.to_string().contains("not found") {
                error_response("Role tidak ditemukan".to_string(), StatusCode::NOT_FOUND)
            } else {
                error_response(
                    "Database error saat mengambil role".to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                )
            }
        })?;

    Ok(success_response(role))
}

pub async fn delete_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<ApiResponse<bool>>), (StatusCode, Json<ErrorResponse>)> {
    let deleted = role_repository::delete_role(&state.pool, id)
        .await
        .map_err(|e| {
            tracing::error!("Database error saat menghapus role: {:?}", e);
            error_response(
                "Database error saat menghapus role".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })?;

    Ok(success_response(deleted))
}