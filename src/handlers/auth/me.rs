use crate::error::AppError;
use crate::extractors::auth::AuthPayload;
use crate::handlers::ApiResponse;
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{ Serialize};

/// me


#[derive(Debug, Serialize)]
pub(crate) struct MeResponse {
    pub(crate) uid: String,
    pub(crate) username: String,
    pub(crate) nickname: Option<String>,
    pub(crate) avatar: Option<String>,
    pub(crate) email: Option<String>,
    pub(crate) phone: Option<String>,
    pub(crate) roles: Vec<String>,
    pub(crate) perms: Vec<Option<String>>,
    pub(crate) menus: Vec<crate::models::Menu>,
}

pub(crate) async fn me_handler(
    State(mut state): State<AppState>,
    payload: AuthPayload,
) -> Result<impl IntoResponse, AppError> {
    let user = crate::models::User::filter_by_uid(&payload.uid)
        .include(crate::models::User::fields().role())
        .include(crate::models::User::fields().menu())
        .first()
        .exec(&mut state.pool)
        .await
        .map_err(|_| AppError::AccountNoFoundError)?
        .unwrap();

    let role_code = user
        .role
        .into_inner()
        .into_iter()
        .map(|r| r.role_code)
        .collect();
    let menus = user
        .menu
        .into_inner()
        .into_iter()
        .filter(|m| m.parent_id.is_none())
        .collect::<Vec<_>>();

    let perms = menus.iter().map(|m| m.perms.clone()).collect();
    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        MeResponse {
            uid: user.uid,
            username: user.username,
            nickname: user.nickname,
            avatar: user.avatar,
            email: user.email,
            phone: user.phone,
            roles: role_code,
            perms,
            menus,
        },
    ))
}
