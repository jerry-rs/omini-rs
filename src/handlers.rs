pub(crate) mod auth;

use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Serialize)]
pub(crate) struct ApiResponse<'a, T = ()>
where
    T: serde::Serialize,
{
    #[serde(skip_serializing)]
    pub(crate) status_code: StatusCode,
    pub(crate) code: u16,
    #[serde(borrow)]
    pub(crate) message: Option<Cow<'a, str>>,
    pub(crate) data: Option<T>,
}

impl<'a, T> ApiResponse<'a, T>
where
    T: serde::Serialize,
{
    pub(crate) fn success(code: u16, data: T) -> Self {
        Self {
            status_code: StatusCode::OK,
            code,
            message: None,
            data: Some(data),
        }
    }
}

impl<'a> ApiResponse<'a, ()> {
    /// 错误响应
    pub(crate) fn error(
        status_code: StatusCode,
        code: u16,
        message: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            status_code,
            code,
            message: Some(message.into()), // 3. 运行传入 &str, String 或 Cow
            data: None,
        }
    }
}
impl<'a, T> IntoResponse for ApiResponse<'a, T>
where
    T: Serialize,
{
    fn into_response(self) -> axum::response::Response {
        // 4. 直接利用 Axum 的 Json 包装，保持简洁
        (self.status_code, axum::Json(self)).into_response()
    }
}
