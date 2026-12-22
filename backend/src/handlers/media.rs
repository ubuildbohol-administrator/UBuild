//! Images. The storage bucket is private, so every read is authorised here first.
use axum::{
    body::Bytes,
    extract::{Multipart, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use super::{Path, done, editor};
use crate::{
    auth::Viewer,
    errors::{AppError, ErrorResponse, Result},
    exec,
    services::{images::VARIANTS, supabase},
    state::AppState,
};

async fn serve(state: &AppState, path: String, variant: &str, public: bool) -> Result<Response> {
    let key = format!("{path}/{variant}.webp");
    let bytes: Bytes = match state.cache.media.get(&key).await {
        Some(bytes) => bytes,
        None => {
            let bytes = supabase::download(state, &key).await?;
            state.cache.media.insert(key, bytes.clone()).await;
            bytes
        }
    };
    // A day, not forever: an archived project's pictures must disappear from shared caches too.
    let policy = if public { "public, max-age=86400, stale-while-revalidate=86400" } else { "private, max-age=300" };
    Ok(([(header::CONTENT_TYPE, "image/webp"), (header::CACHE_CONTROL, policy), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], bytes)
        .into_response())
}

fn missing() -> AppError {
    AppError::not_found("That image is not available.")
}

/// Published images are public. Draft images are visible only to the team and to reviewers.
#[utoipa::path(get, path = "/v1/media/images/{id}/{variant}", tag = "media", params(("id" = Uuid, Path), ("variant" = String, Path, description = "full, card or thumb")),
    responses((status = 200, content_type = "image/webp"), (status = 404, body = ErrorResponse)))]
pub async fn image(State(state): State<AppState>, viewer: Option<Viewer>, Path((id, variant)): Path<(Uuid, String)>) -> Result<Response> {
    if !VARIANTS.iter().any(|(name, ..)| *name == variant) {
        return Err(missing());
    }
    let mut tx = state.db.begin(viewer.map(|v| v.id)).await?;
    let row: Option<(String, bool)> = sqlx::query_as(
        "select i.storage_path, exists (select from projects p where p.published_version_id = i.version_id and p.state = 'published') from project_images i where i.id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    drop(tx);
    let (path, public) = row.ok_or_else(missing)?;
    serve(&state, path, &variant, public).await
}

/// Logos follow the same rule as images: public once published, before that for the team and reviewers.
#[utoipa::path(get, path = "/v1/media/logos/{id}", tag = "media", params(("id" = Uuid, Path)), responses((status = 200, content_type = "image/webp"), (status = 404, body = ErrorResponse)))]
pub async fn logo(State(state): State<AppState>, viewer: Option<Viewer>, Path(id): Path<Uuid>) -> Result<Response> {
    let path = format!("logos/{id}");
    let mut tx = state.db.begin(viewer.map(|v| v.id)).await?;
    // RLS hides versions this person may not see, so no row means no picture.
    let public: Option<bool> = sqlx::query_scalar(
        "select bool_or(exists (select from projects p where p.published_version_id = v.id and p.state = 'published')) from project_versions v where v.logo_path = $1",
    )
    .bind(&path)
    .fetch_one(&mut *tx)
    .await?;
    drop(tx);
    serve(&state, path, "thumb", public.ok_or_else(missing)?).await
}

#[utoipa::path(get, path = "/v1/media/posts/{id}/{variant}", tag = "media", params(("id" = Uuid, Path), ("variant" = String, Path, description = "full, card or thumb")),
    responses((status = 200, content_type = "image/webp"), (status = 404, body = ErrorResponse)))]
pub async fn post_cover(
    State(state): State<AppState>,
    viewer: Option<Viewer>,
    Path((id, variant)): Path<(Uuid, String)>,
) -> Result<Response> {
    if !VARIANTS.iter().any(|(name, ..)| *name == variant) {
        return Err(missing());
    }
    let path = format!("posts/{id}");
    let mut tx = state.db.begin(viewer.map(|v| v.id)).await?;
    let public: Option<bool> =
        sqlx::query_scalar("select published_at is not null from posts where cover_path = $1").bind(&path).fetch_optional(&mut *tx).await?;
    drop(tx);
    serve(&state, path, &variant, public.ok_or_else(missing)?).await
}

#[utoipa::path(get, path = "/v1/media/avatars/{id}", tag = "media", params(("id" = Uuid, Path)), responses((status = 200, content_type = "image/webp"), (status = 404, body = ErrorResponse)))]
pub async fn avatar(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(None).await?;
    let path: Option<String> = sqlx::query_scalar("select avatar_path from profiles where id = $1 and avatar_path is not null")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    drop(tx);
    serve(&state, path.ok_or_else(missing)?, "thumb", true).await
}

#[utoipa::path(put, path = "/v1/me/avatar", tag = "media", security(("bearer" = [])), request_body(content_type = "multipart/form-data"), responses((status = 204), (status = 422, body = ErrorResponse)))]
pub async fn put_avatar(State(state): State<AppState>, viewer: Viewer, form: Multipart) -> Result<Response> {
    let id = viewer.active()?;
    let (path, ..) = editor::store_image(&state, format!("avatars/{id}"), editor::read_file(form).await?).await?;
    set_avatar(&state, id, Some(path)).await
}

#[utoipa::path(delete, path = "/v1/me/avatar", tag = "media", security(("bearer" = [])), responses((status = 204)))]
pub async fn delete_avatar(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let id = viewer.active()?;
    set_avatar(&state, id, None).await
}

/// The replaced file is queued for deletion by a database trigger.
async fn set_avatar(state: &AppState, id: Uuid, path: Option<String>) -> Result<Response> {
    let mut tx = state.db.begin(Some(id)).await?;
    if exec!(tx, "update profiles set avatar_path = $2 where id = $1", id, path)?.rows_affected() == 0 {
        return Err(AppError::rule(StatusCode::FORBIDDEN, "forbidden"));
    }
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}
