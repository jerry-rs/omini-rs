use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use crate::error::AppError;
use crate::extractors::auth::AuthPayload;
use crate::handlers::ApiResponse;
use crate::state::AppState;

/// me

#[derive(Serialize)]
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
    let user = crate::models::User::get_by_uid(&mut state.pool, &payload.uid)
        .await
        .map_err(|_| AppError::AccountNoFoundError)?;

    let roles = crate::models::User::filter_by_uid(&payload.uid)
        .user_roles()
        .role()
        .exec(&mut state.pool)
        .await
        .map_err(|_|AppError::AccountNoFoundError)?
        .iter()
        .map(|r|r.role_code.clone())
        .collect();

    let menus = user.user_roles()
        .role_menu()
        .menu()
        .filter_by_parent_id(None)
        .exec(&mut state.pool)
        .await
        .map_err(|_|AppError::AccountPermsError)?;


    let perms = menus
        .iter()
        .map(|m|m.perms.clone())
        .collect::<Vec<_>>();


    Ok(ApiResponse::success(StatusCode::OK.as_u16(), MeResponse {
        uid: user.uid,
        username: user.username,
        nickname: user.nickname,
        avatar: user.avatar,
        email: user.email,
        phone: user.phone,
        roles,
        perms,
        menus
    }))
}
