use axum::{Router, routing::get};

use crate::handlers::role_handlers::{
    AppState, create_role, delete_role, get_all_roles, get_role_by_id, update_role,
};

pub fn build_router(state: AppState) -> Router {
    let role_router = Router::new()
        .route("/api/v1/roles", get(get_all_roles).post(create_role))
        .route(
            "/api/v1/roles/:id",
            get(get_role_by_id).put(update_role).delete(delete_role),
        )
        .with_state(state);

    role_router
}
