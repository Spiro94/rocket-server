use rocket::{State, delete, get, http::Status, post, put, serde::json::Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{CreateNote, Note, UpdateNote},
};

// GET /health
#[get("/health")]
pub async fn health() -> &'static str {
    "ok"
}

// GET /notes
#[get("/notes")]
pub async fn list_notes(
    pool: &State<PgPool>, // &State<T> is Rocket's request guard for managed state
) -> Result<Json<Vec<Note>>, AppError> {
    let notes = sqlx::query_as!(
        Note,
        "SELECT id, title, body, created_at, updated_at
         FROM notes ORDER BY created_at DESC"
    )
    .fetch_all(pool.inner()) // .inner() unwraps &State<T> → &T
    .await?;

    Ok(Json(notes))
}

// POST /notes
#[post("/notes", data = "<body>")] // data = "<body>" binds the request body to `body`
pub async fn create_note(
    pool: &State<PgPool>,
    body: Json<CreateNote>, // Json<T> is a request guard that deserializes the body
) -> Result<(Status, Json<Note>), AppError> {
    if body.title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".into()));
    }

    let note = sqlx::query_as!(
        Note,
        "INSERT INTO notes (title, body)
         VALUES ($1, $2)
         RETURNING id, title, body, created_at, updated_at",
        body.title,
        body.body,
    )
    .fetch_one(pool.inner())
    .await?;

    Ok((Status::Created, Json(note)))
}

// GET /notes/<id>
#[get("/notes/<id>")] // <id> in the path is captured automatically
pub async fn get_note(
    pool: &State<PgPool>,
    id: &str, // path param comes in as &str
) -> Result<Json<Note>, AppError> {
    let id = Uuid::parse_str(id).map_err(|_| AppError::BadRequest("invalid UUID".into()))?;

    let note = sqlx::query_as!(
        Note,
        "SELECT id, title, body, created_at, updated_at
         FROM notes WHERE id = $1",
        id
    )
    .fetch_optional(pool.inner())
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(note))
}

// PUT /notes/<id>
#[put("/notes/<id>", data = "<body>")]
pub async fn update_note(
    pool: &State<PgPool>,
    id: &str,
    body: Json<UpdateNote>,
) -> Result<Json<Note>, AppError> {
    let id = Uuid::parse_str(id).map_err(|_| AppError::BadRequest("invalid UUID".into()))?;

    let existing = sqlx::query_as!(
        Note,
        "SELECT id, title, body, created_at, updated_at
         FROM notes WHERE id = $1",
        id
    )
    .fetch_optional(pool.inner())
    .await?
    .ok_or(AppError::NotFound)?;

    let new_title = body.title.clone().unwrap_or(existing.title);
    let new_body = body.body.clone().unwrap_or(existing.body);

    let note = sqlx::query_as!(
        Note,
        "UPDATE notes
         SET title = $1, body = $2, updated_at = NOW()
         WHERE id = $3
         RETURNING id, title, body, created_at, updated_at",
        new_title,
        new_body,
        id,
    )
    .fetch_one(pool.inner())
    .await?;

    Ok(Json(note))
}

// DELETE /notes/<id>
#[delete("/notes/<id>")]
pub async fn delete_note(pool: &State<PgPool>, id: &str) -> Result<Status, AppError> {
    let id = Uuid::parse_str(id).map_err(|_| AppError::BadRequest("invalid UUID".into()))?;

    let result = sqlx::query!("DELETE FROM notes WHERE id = $1", id)
        .execute(pool.inner())
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(Status::NoContent)
}
