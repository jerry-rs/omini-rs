use std::borrow::Cow;
use crate::error::AppError;
use crate::extractors::auth::Claims;
use crate::handlers::ApiResponse;
use crate::models::user::User;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use jiff::ToSpan;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(crate) struct LoginRequest {
    pub(crate) username: String,
    pub(crate) password: String,
}

#[derive(Serialize)]
pub(crate) struct LoginResponse<'a> {
    pub(crate) access_token: String,
    pub(crate) refresh_token: String,
    pub(crate) expires_in: i64,
    #[serde(borrow)]
    pub(crate) token_type: Cow<'a, str>,
}

pub(crate) async fn login_handler(
    State(mut state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let username = payload.username;
    let password = payload.password;
    let user = User::get_by_username(&mut state.pool, &username)
        .await
        .map_err(AppError::UserGetError)?;
    if !crate::utils::argon2::verify_password(&password.as_bytes(),user.password.as_str())
        .map_err(|_| AppError::PasswordVerifiedError)?
    {
        return Err(AppError::PasswordVerifiedError);
    }

    let access_token = crate::utils::token::encode(&Claims {
        sub: user.uid.to_string(),
        exp: jiff::Timestamp::now()
            .checked_add(3.hours())
            .ok()
            .and_then(|t| Some(t.as_second() as usize))
            .unwrap_or_default(),
    })
    .map_err(|_| AppError::TokenGenerateError)?;

    let refresh_token = crate::utils::token::encode(&Claims {
        sub: user.uid.to_string(),
        exp: jiff::Timestamp::now()
            .checked_add(7.days())
            .ok()
            .and_then(|t| Some(t.as_second() as usize))
            .unwrap_or_default(),
    })
    .map_err(|_| AppError::TokenGenerateError)?;


    let expires_in = 3.hours().total(jiff::Unit::Second).unwrap_or_default() as i64;

    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        LoginResponse {
            access_token,
            refresh_token,
            expires_in ,
            token_type: "Bearer".into(),
        },
    ))
}
