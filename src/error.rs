use crate::handlers::ApiResponse;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use thiserror::Error;

#[derive(Error, Debug)]
pub(crate) enum AppError {
    #[error("Wrong Credentials")]
    WrongCredentials,
    #[error("Missing Credentials")]
    MissingCredentials,
    #[error("Token Creation")]
    TokenCreation,
    #[error("Invalid Token")]
    InvalidToken,
    #[error("Token Generate Error")]
    TokenGenerateError,
    #[error("Hash Password Error")]
    PasswordHashError,
    #[error("Verified Password Error")]
    PasswordVerifiedError,
    #[error("Snowflake Error")]
    IdgeneratorError(#[from] idgenerator::OptionError),
    #[error("Create User Error")]
    UserCreateError,
    #[error("Get User Error")]
    UserGetError(#[from] toasty::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::WrongCredentials => ApiResponse::error(
                StatusCode::UNAUTHORIZED,
                StatusCode::UNAUTHORIZED.as_u16(),
                "Wrong credentials",
            )
            .into_response(),
            AppError::MissingCredentials => ApiResponse::error(
                StatusCode::BAD_REQUEST,
                StatusCode::BAD_REQUEST.as_u16(),
                "Missing credentials",
            )
            .into_response(),
            AppError::TokenCreation => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Token creation error",
            )
            .into_response(),
            AppError::InvalidToken => ApiResponse::error(
                StatusCode::BAD_REQUEST,
                StatusCode::BAD_REQUEST.as_u16(),
                "Invalid token",
            )
            .into_response(),
            AppError::TokenGenerateError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "ooken generate error",
            )
            .into_response(),
            AppError::PasswordHashError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "hash password error",
            )
            .into_response(),
            AppError::PasswordVerifiedError => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Verified password error",
            )
            .into_response(),
            AppError::IdgeneratorError(e) => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                format!("hash password error: {e}"),
            )
            .into_response(),
            AppError::UserCreateError => ApiResponse::error(
                StatusCode::CONFLICT,
                StatusCode::CONFLICT.as_u16(),
                "Create User Error",
            )
            .into_response(),
            AppError::UserGetError(_) => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                "Get User Error",
            )
            .into_response(),
        }
    }
}
