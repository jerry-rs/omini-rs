use std::borrow::Cow;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use jiff::ToSpan;
use serde::{Deserialize, Serialize};
use crate::error::AppError;
use crate::extractors::auth::{AccessClaims, RefreshClaims};
use crate::handlers::ApiResponse;
use crate::models::UserStatus;
use crate::state::AppState;
use crate::utils::id::IdPrefix;

/// login
#[derive(Deserialize)]
pub(crate) struct LoginRequest {
    pub(crate) username: String,
    pub(crate) password: String,
}

#[derive(Serialize)]
pub(crate) struct LoginResponse<'a> {
    pub(crate) access_token: String,
    pub(crate) refresh_token: String,
    #[serde(borrow)]
    pub(crate) token_type: Cow<'a, str>,
    pub(crate) expires_in: i64,
    pub(crate) uid: String,
    pub(crate) nickname: Option<String>,
}

/// POST /api/v1/auth/login
pub(crate) async fn login_handler(
    State(mut state): State<AppState>,
    axum::Json(payload): axum::Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = crate::models::User::get_by_username(&mut state.pool, &payload.username)
        .await
        .map_err(|_| AppError::AccountNoFoundError)?;

    if user.status != UserStatus::Normal {
        // 验证账户是否可用
        if user.status == UserStatus::Locked {
            // 账户锁定
            return Err(AppError::AccountLockedError);
        }
        return Err(AppError::AccountDisabledError);
    }
    // 验证密码
    if crate::utils::argon2::verify_password(payload.password.as_bytes(), user.password.as_str())
        .is_err()
    {
        return Err(AppError::AccountPasswordError);
    }

    let access_token = AccessClaims::encode(&AccessClaims {
        iss: "omini".to_string(),
        sub: user.uid.clone(),
        exp: jiff::Timestamp::now()
            .checked_add(3.hours())
            .unwrap_or_default()
            .as_second() as usize,
        iat: jiff::Timestamp::now().as_second() as usize,
        jti: crate::utils::id::generate_uuid_v7_with_prefix(IdPrefix::JTI),
        typ: "access".to_string(),
    })
        .map_err(|_| AppError::TokenEncodeError)?;

    let refresh_token = RefreshClaims::encode(&RefreshClaims {
        iss: "omini".to_string(),
        sub: user.uid.to_owned(),
        exp: jiff::Timestamp::now()
            .checked_add(7.days())
            .unwrap_or_default()
            .as_second() as usize,
        iat: jiff::Timestamp::now().as_second() as usize,
        jti: crate::utils::id::generate_uuid_v7_with_prefix(IdPrefix::JTI),
        typ: "refresh".to_string(),
    })
        .map_err(|_| AppError::TokenEncodeError)?;

    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        LoginResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: 3.hours().total(jiff::Unit::Second).unwrap_or_default() as i64,
            uid: user.uid,
            nickname: user.nickname,
        },
    ))
}