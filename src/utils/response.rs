use axum::{http::StatusCode, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: String,
}

#[derive(Serialize)]
pub struct ApiResponseWithPagination<T> {
    pub data: T,
    pub message: String,
    pub pagination: Pagination,
}

#[derive(Serialize)]
pub struct Pagination {
    pub current_page: i64,
    pub total_pages: i64,
    pub total_records: i64,
    pub limit: i64,
    pub has_next: bool,
    pub has_prev: bool,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub data: Option<serde_json::Value>,
    pub message: String,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            data,
            message: "Success".to_string(),
        }
    }

    pub fn success_with_message(data: T, message: String) -> Self {
        Self { data, message }
    }
}

impl ErrorResponse {
    pub fn error(message: String) -> Self {
        Self {
            data: None,
            message,
        }
    }

    pub fn error_with_data(data: serde_json::Value, message: String) -> Self {
        Self {
            data: Some(data),
            message,
        }
    }
}

impl<T> ApiResponseWithPagination<T> {
    pub fn success(data: T, pagination: Pagination) -> Self {
        Self {
            data,
            message: "Success".to_string(),
            pagination,
        }
    }

    pub fn success_with_message(data: T, message: String, pagination: Pagination) -> Self {
        Self {
            data,
            message,
            pagination,
        }
    }
}

pub fn success_response<T: Serialize>(data: T) -> (StatusCode, Json<ApiResponse<T>>) {
    (StatusCode::OK, Json(ApiResponse::success(data)))
}

pub fn success_response_with_message<T: Serialize>(
    data: T,
    message: String,
) -> (StatusCode, Json<ApiResponse<T>>) {
    (StatusCode::OK, Json(ApiResponse::success_with_message(data, message)))
}

pub fn success_response_with_pagination<T: Serialize>(
    data: T,
    pagination: Pagination,
) -> (StatusCode, Json<ApiResponseWithPagination<T>>) {
    (
        StatusCode::OK,
        Json(ApiResponseWithPagination::success(data, pagination)),
    )
}

pub fn error_response(message: String, status: StatusCode) -> (StatusCode, Json<ErrorResponse>) {
    (status, Json(ErrorResponse::error(message)))
}

pub fn error_response_with_data(
    data: serde_json::Value,
    message: String,
    status: StatusCode,
) -> (StatusCode, Json<ErrorResponse>) {
    (status, Json(ErrorResponse::error_with_data(data, message)))
}