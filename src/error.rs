use rocket::{
    http::{ContentType, Status},
    request::Request,
    response::{self, Responder, Response},
    serde::json::serde_json,
};
use std::io::Cursor;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("database error")]
    Database(#[from] sqlx::Error),
}

// Rocket's Responder trait — turns AppError directly into an HTTP response.
// The two lifetime parameters are Rocket-specific:
//   'r = lifetime of the Request
//   'o = lifetime of the Response body (must outlive 'r, or be 'static)
impl<'r> Responder<'r, 'static> for AppError {
    fn respond_to(self, _: &'r Request<'_>) -> response::Result<'static> {
        let (status, message) = match &self {
            AppError::NotFound => (Status::NotFound, self.to_string()),
            AppError::BadRequest(msg) => (Status::BadRequest, msg.clone()),
            AppError::Database(e) => {
                tracing::error!("database error: {e}");
                (Status::InternalServerError, "database error".to_string())
            }
        };

        let body = serde_json::json!({ "error": message }).to_string();

        Response::build()
            .status(status)
            .header(ContentType::JSON)
            .sized_body(body.len(), Cursor::new(body))
            .ok()
    }
}
