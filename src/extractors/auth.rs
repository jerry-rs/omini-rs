use axum::extract::FromRequestParts;
use axum::RequestPartsExt;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use axum_extra::TypedHeader;
use serde::{Deserialize, Serialize};
use tracing::info;
use crate::error::AppError;
use crate::utils;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Claims {
    pub(crate) sub: String,
    pub(crate) exp: usize,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AuthPayload{
    pub(crate) uid: i64,
}

impl<S> FromRequestParts<S> for AuthPayload
where
    S: Send + Sync,

{
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut axum::http::request::Parts, _state: &S) -> Result<Self, Self::Rejection>{
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::InvalidToken)?;
        info!("0ne");
        let token_data = utils::token::decode(bearer.token())
            .map_err(|_| AppError::InvalidToken)?;
        info!("1ne");
        let uid =  token_data.claims.sub.parse()
            .map_err(|_|AppError::InvalidToken)?;
        info!("2ne");
        Ok(
            Self{
                uid,
            }
        )
    }
}



