use crate::error::AppError;
use crate::extractors::auth::{AccessClaims, AuthPayload, RefreshClaims};
use crate::handlers::ApiResponse;
use crate::state::AppState;
use crate::utils::id::IdPrefix;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use jiff::ToSpan;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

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
    let u =  sqlx::query_as::<_,crate::models::User>(
        r#"select
        * from sys_user
        where username=$1
       "#
    )
        .bind(payload.username)
        .fetch_optional(&mut state.pool)
        .await
        .map_err(|_| AppError::AccountNoFoundError)?;

    if user.status != 1 {
        // 验证账户是否可用
        if user.status == -1 {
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
        .uid(uid.clone())
        .username(payload.username)
        .password(hash_password)
        .nickname(payload.nickname)
        .avatar(payload.avatar)
        .email(payload.email)
        .phone(payload.phone)
        .status(1)
        .created_at(now)
        .created_by(uid.clone())
        .updated_at(now)
        .updated_by(uid.clone())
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
        .map_err(|_| AppError::AccountNoFoundError)?
        .iter()
        .map(|r| r.role_code.clone())
        .collect();

    let menus = user
        .user_roles()
        .role_menu()
        .menu()
        .filter_by_parent_id(None)
        .exec(&mut state.pool)
        .await
        .map_err(|_| AppError::AccountPermsError)?;

    let perms = menus.iter().map(|m| m.perms.clone()).collect::<Vec<_>>();

    Ok(ApiResponse::success(
        StatusCode::OK.as_u16(),
        MeResponse {
            uid: user.uid,
            username: user.username,
            nickname: user.nickname,
            avatar: user.avatar,
            email: user.email,
            phone: user.phone,
            roles,
            perms,
            menus,
        },
    ))
}
