use crate::handlers::ApiResponse;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use thiserror::Error;

#[derive(Error, Debug)]
pub(crate) enum AppError {
    #[error("Account Perms Error")]
    AccountPermsError,
    #[error("Account No Found Error")]
    AccountNoFoundError,
    #[error("Account Create Error")]
    AccountCreateError,
    #[error("Account Password Error")]
    AccountPasswordError,
    #[error("Account Disabled Error")]
    AccountDisabledError,
    #[error("Account Locked Error")]
    AccountLockedError,
    #[error("Token Encode Error")]
    TokenEncodeError,
    #[error("Token Decode Error")]
    TokenDecodeError,
    #[error("Token Invalid Error")]
    TokenInvalidError,
    #[error("Password Hash Error")]
    PasswordHashError(#[from] argon2::password_hash::Error),
}
impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::AccountPermsError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "账户权限不存在",
            )
            .into_response(),
            AppError::AccountNoFoundError => ApiResponse::error(
                StatusCode::NOT_FOUND,
                StatusCode::NOT_FOUND.as_u16(),
                "账户不存在",
            )
            .into_response(),
            AppError::AccountCreateError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "账户创建失败",
            )
            .into_response(),
            AppError::AccountPasswordError => ApiResponse::error(
                StatusCode::UNAUTHORIZED,
                StatusCode::UNAUTHORIZED.as_u16(),
                "密码错误",
            )
            .into_response(),
            AppError::AccountDisabledError => ApiResponse::error(
                StatusCode::FORBIDDEN,
                StatusCode::FORBIDDEN.as_u16(),
                "账户已被禁用",
            )
            .into_response(),
            AppError::AccountLockedError => ApiResponse::error(
                StatusCode::LOCKED,
                StatusCode::LOCKED.as_u16(),
                "账号被锁定",
            )
            .into_response(),
            AppError::TokenEncodeError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Token编码失败",
            )
            .into_response(),
            AppError::TokenDecodeError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Token解码失败",
            )
            .into_response(),
            AppError::TokenInvalidError => ApiResponse::error(
                StatusCode::BAD_REQUEST,
                StatusCode::BAD_REQUEST.as_u16(),
                "Token无效",
            )
            .into_response(),
            AppError::PasswordHashError(_) => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Hash密码失败",
            )
            .into_response(),
        }
    }
}
