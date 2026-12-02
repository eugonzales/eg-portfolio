use std::fmt;

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::contact::ContactValidationErrors;

/// Unified application error type converted into HTTP responses via [`IntoResponse`].
#[derive(Debug)]
pub enum AppError {
    HtmlNotFound,
    ApiNotFound(String),
    TemplateRender(askama::Error),
    ContactValidation(ContactValidationErrors),
    RateLimited { retry_after_secs: u64 },
}

#[derive(Serialize)]
struct ApiErrorBody<'a> {
    error: &'a str,
}

#[derive(Serialize)]
struct ContactValidationBody<'a> {
    error: &'a str,
    fields: &'a ContactValidationErrors,
}

#[derive(Serialize)]
struct RateLimitedBody {
    error: String,
    retry_after_secs: u64,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HtmlNotFound => write!(f, "page not found"),
            Self::ApiNotFound(message) => write!(f, "API resource not found: {message}"),
            Self::TemplateRender(err) => write!(f, "failed to render template: {err}"),
            Self::ContactValidation(_) => write!(f, "contact submission validation failed"),
            Self::RateLimited { retry_after_secs } => {
                write!(f, "rate limit exceeded; retry after {retry_after_secs}s")
            }
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::TemplateRender(err) => Some(err),
            Self::HtmlNotFound
            | Self::ApiNotFound(_)
            | Self::ContactValidation(_)
            | Self::RateLimited { .. } => None,
        }
    }
}

impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        Self::TemplateRender(err)
    }
}

impl From<ContactValidationErrors> for AppError {
    fn from(errors: ContactValidationErrors) -> Self {
        Self::ContactValidation(errors)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::HtmlNotFound => (StatusCode::NOT_FOUND, "Not found").into_response(),
            Self::ApiNotFound(message) => (
                StatusCode::NOT_FOUND,
                Json(ApiErrorBody { error: &message }),
            )
                .into_response(),
            Self::TemplateRender(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {err}"),
            )
                .into_response(),
            Self::ContactValidation(fields) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(ContactValidationBody {
                    error: "Please fix the highlighted fields and try again.",
                    fields: &fields,
                }),
            )
                .into_response(),
            Self::RateLimited { retry_after_secs } => {
                let mut response = (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(RateLimitedBody {
                        error: format!(
                            "Too many messages sent. Please wait {retry_after_secs} seconds before trying again."
                        ),
                        retry_after_secs,
                    }),
                )
                    .into_response();

                if let Ok(value) = HeaderValue::from_str(&retry_after_secs.to_string()) {
                    response.headers_mut().insert(header::RETRY_AFTER, value);
                }
                response
            }
        }
    }
}
