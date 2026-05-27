use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use crate::error::AppError;
use crate::extractors::auth::AuthPayload;
use crate::handlers::ApiResponse;
use crate::models::user::User;
use crate::state::AppState;

#[derive(Serialize)]
pub(crate) struct MeResponse{
    pub(crate) uid: String,
    pub(crate) username: String,
    pub(crate) nickname: Option<String>,
}

pub(crate) async fn me_handler(
    State(mut state):State<AppState>,
    auth_payload:AuthPayload
) ->Result<impl IntoResponse,AppError>{
    let uid = auth_payload.uid;
    let user = User::get_by_uid(&mut state.pool,uid)
        .await
        .map_err(AppError::UserGetError)?;
    Ok(
        ApiResponse::success(
            StatusCode::OK.as_u16(),
            MeResponse{
                uid: user.uid.to_string(),
                username: user.username,
                nickname: user.nickname,
            }
        )
    )
}