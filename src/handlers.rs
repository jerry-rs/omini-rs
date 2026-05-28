use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use std::borrow::Cow;


pub(crate) mod auth;

#[derive(Serialize)]
pub(crate) struct ApiResponse<'a,T>
where
    T: Serialize,
{
    pub(crate) code: u16,
    // 如果为 None，则不在 JSON 中显示该键
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) message: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) data: Option<T>,
}

impl<'a,T: Serialize> ApiResponse<'a,T> {
    /// 成功的响应（默认返回 200 OK）
    pub(crate) fn success<'b:'a>(code: u16, data: T) -> impl IntoResponse {
        (
            StatusCode::OK,
            axum::Json(Self {
                code,
                message: None,
                data: Some(data),
            }),
        )
    }
}

impl<'a> ApiResponse<'a,()> {
    /// 错误的响应（支持自定义 HTTP 状态码）
    pub(crate) fn error<'b:'a>(
        status: StatusCode,
        code: u16,
        message: impl Into<Cow<'b, str>>,
    ) -> impl IntoResponse {
        (
            status,
            axum::Json(Self {
                code,
                message: Some(message.into()),
                data: None,
            }),
        )
    }
}
