use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use crate::error::AppError;
use crate::handlers::ApiResponse;
use crate::models::UserStatus;
use crate::state::AppState;
use crate::utils::id::IdPrefix;

/// register
#[derive(Deserialize)]
pub(crate) struct RegisterRequest {
    pub(crate) username: String,
    pub(crate) password: String,
    pub(crate) nickname: Option<String>,
    pub(crate) email: Option<String>,
    pub(crate) phone: Option<String>,
    pub(crate) avatar: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct RegisterResponse {
    pub(crate) uid: String,
    pub(crate) created_at: jiff::Timestamp,
}

/// POST /api/v1/auth/register
#[axum::debug_handler]
pub(crate) async fn register_handler(
    State(mut state): State<AppState>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<std::net::SocketAddr>,
    axum::Json(payload): axum::Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let hash_password = crate::utils::argon2::hash_password(payload.password.as_bytes())
        .map_err(|e| AppError::PasswordHashError(e))?;
    let uid = crate::utils::id::generate_uuid_v7_with_prefix(IdPrefix::User);
    let now = jiff::Timestamp::now();
    crate::models::User::create()
        .uid(&uid)
        .username(payload.username)
        .password(hash_password)
        .nickname(payload.nickname)
        .avatar(payload.avatar)
        .email(payload.email)
        .phone(payload.phone)
        .status(UserStatus::Normal)
        .created_at(now)
        .created_by(&uid)
        .updated_at(now)
        .updated_by(&uid)
        .deleted_at(None)
        .deleted_by(None)
        .login_ip(addr.ip().to_string())
        .login_at(now)
        .exec(&mut state.pool)
        .await
        .map_err(|_| AppError::AccountCreateError)?;
    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        RegisterResponse {
            uid,
            created_at: now,
        },
    ))
}