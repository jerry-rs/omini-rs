use crate::error::AppError;
use crate::utils;
use axum::RequestPartsExt;
use axum::extract::FromRequestParts;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use serde::{Deserialize, Serialize};
use tracing::info;

const JWT_ACCESS_SECRET_KEY: &[u8] = b"JWT_ACCESS_SECRET_KEY";
const JWT_REFRESH_SECRET_KEY: &[u8] = b"JWT_REFRESH_SECRET_KEY";

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct AccessClaims {
    // ---------- 标准注册声明 ----------
    /// 签发者 (Issuer)，建议填写系统标识，如 "admin-system"
    pub(crate)  iss: String,
    /// 主题 (Subject)，存放用户唯一 ID（通常是 UUID 或数字 ID 的字符串形式）
    pub(crate)  sub: String,
    /// 过期时间 (Expiration Time)，UNIX 时间戳
    pub(crate)  exp: usize,
    /// 签发时间 (Issued At)
    pub(crate)  iat: usize,
    /// JWT 唯一 ID，可用于防重放或日志关联
    pub(crate)  jti: String,

    // ---------- 自定义声明 ----------
    /// token 类型，固定 "access"
    pub(crate)  typ: String,
}

impl AccessClaims {
    pub(crate) fn encode(claims:&AccessClaims) -> jsonwebtoken::errors::Result<String>{
        jsonwebtoken::encode(
            &jsonwebtoken::Header::default(),
            claims,
            &jsonwebtoken::EncodingKey::from_secret(JWT_ACCESS_SECRET_KEY),
        )
    }
    pub(crate) fn decode(token: &str) -> jsonwebtoken::errors::Result<jsonwebtoken::TokenData<AccessClaims>> {
        jsonwebtoken::decode::<Self>(
            token,
            &jsonwebtoken::DecodingKey::from_secret(JWT_ACCESS_SECRET_KEY),
            &jsonwebtoken::Validation::default(),
        )
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct RefreshClaims {
    // ---------- 标准注册声明 ----------
    /// 签发者 (Issuer)，建议填写系统标识，如 "admin-system"
    pub iss: String,

    /// 主题 (Subject)，存放用户唯一 ID（通常是 UUID 或数字 ID 的字符串形式）
    pub sub: String,

    /// 过期时间 (Expiration Time)，UNIX 时间戳
    pub exp: usize,

    /// 签发时间 (Issued At)
    pub iat: usize,

    /// JWT 唯一 ID，可用于防重放或日志关联
    pub jti: String,
    // ---------- 自定义声明 ----------
    /// 固定 "refresh"
    pub typ: String,
}

impl RefreshClaims{
    pub(crate) fn encode(claims:&RefreshClaims) -> jsonwebtoken::errors::Result<String>{
        jsonwebtoken::encode(
            &jsonwebtoken::Header::default(),
            claims,
            &jsonwebtoken::EncodingKey::from_secret(JWT_REFRESH_SECRET_KEY),
        )
    }
    pub(crate) fn decode(token: &str) -> jsonwebtoken::errors::Result<jsonwebtoken::TokenData<RefreshClaims>> {
        jsonwebtoken::decode::<Self>(
            token,
            &jsonwebtoken::DecodingKey::from_secret(JWT_REFRESH_SECRET_KEY),
            &jsonwebtoken::Validation::default(),
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AuthPayload {
    /// 用户UID
    pub(crate) uid: String,
}

impl<S> FromRequestParts<S> for AuthPayload
where
    S: Send + Sync,
{
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut axum::http::request::Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract the token from the authorization header
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::TokenInvalidError)?;
        // Decode the user data
        let claims = AccessClaims::decode(bearer.token())
            .map_err(|_| AppError::TokenInvalidError)?
            .claims;

        Ok(
            Self{
                uid: claims.sub,
            }
        )
    }
}



