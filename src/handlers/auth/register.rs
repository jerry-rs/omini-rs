use crate::error::AppError;
use crate::handlers::ApiResponse;
use crate::models::user::User;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use tracing::error;

#[derive(Deserialize)]
pub(crate) struct RegisterRequest {
    pub(crate) username: String,
    pub(crate) password: String,
}

#[derive(Serialize)]
pub(crate) struct RegisterResponse {
    pub(crate) uid: String,
    pub(crate) username: String,
    pub(crate) create_at: jiff::Timestamp,
}

pub(crate) async fn register_handler(
    State(mut state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let username = payload.username;
    let hash_password = crate::utils::argon2::hash_password(payload.password.as_bytes())
        .map_err(|_|AppError::PasswordHashError)?;
    let uid = crate::utils::snowflake::next_id().map_err(AppError::IdgeneratorError)?;

    if let Err(e) = User::create()
        .uid(uid)
        .username(&username)
        .password(&hash_password)
        .status(1)
        .created_at(Some(jiff::Timestamp::now()))
        .updated_at(Some(jiff::Timestamp::now()))
        .exec(&mut state.pool)
        .await
    {
        error!("create user {} error: {}", username, e);
        return Err(AppError::UserCreateError);
    }

    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        RegisterResponse {
            uid:uid.to_string(),
            username,
            create_at: jiff::Timestamp::now(),
        },
    )
    .into_response())
}
