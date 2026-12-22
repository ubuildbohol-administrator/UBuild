//! The blog. Everyone reads it; only administrators write, which the database policies check again.
use axum::{
    extract::{Multipart, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use sqlx::types::Json as Db;
use uuid::Uuid;

use super::{Body, Path, Query, created, done, editor, ok, page, page_no, page_of};
use crate::{
    auth::Viewer,
    db::split_total,
    errors::{AppError, ErrorResponse, Result},
    exec, json_opt,
    models::*,
    services::markdown,
    state::AppState,
    validation::{self, Checker},
};

const PER_PAGE: i64 = 13; // the newest post on top and twelve below it

fn missing() -> AppError {
    AppError::rule(StatusCode::NOT_FOUND, "post_not_found")
}

#[utoipa::path(get, path = "/v1/posts", tag = "blog", params(ListQuery), responses((status = 200, body = Page<PostCard>)))]
pub async fn posts(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let rows = sqlx::query_as(
            "select app.post_card(p), count(*) over () from posts p where published_at is not null order by published_at desc, id limit $1 offset $2",
        )
        .bind(PER_PAGE)
        .bind((n - 1) * PER_PAGE)
        .fetch_all(&mut *tx)
        .await?;
        let (posts, total) = split_total::<PostCard>(rows);
        Ok(page_of(posts, total, n, PER_PAGE))
    };
    state.cache.json(format!("posts:{n}"), &headers, load).await
}

#[utoipa::path(get, path = "/v1/posts/{slug}", tag = "blog", params(("slug" = String, Path)), responses((status = 200, body = Data<Post>), (status = 404, body = ErrorResponse)))]
pub async fn post(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let mut post = json_opt!(
            tx,
            Post,
            "select app.post_card(p) || jsonb_build_object('body_html', p.body_md) from posts p where slug = $1 and published_at is not null",
            &slug
        )?
        .ok_or_else(missing)?;
        post.body_html = markdown::render(&post.body_html);
        Ok(Data { data: post })
    };
    state.cache.json(format!("post:{slug}"), &headers, load).await
}

/// Every post, drafts first.
#[utoipa::path(get, path = "/v1/admin/posts", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<PostCard>), (status = 403, body = ErrorResponse)))]
pub async fn all(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    let rows: Vec<(Db<PostCard>, i64)> = sqlx::query_as(
        "select app.post_card(p), count(*) over () from posts p order by published_at desc nulls first, updated_at desc, id limit 25 offset $1",
    )
    .bind((n - 1) * 25)
    .fetch_all(&mut *tx)
    .await?;
    let (posts, total) = split_total(rows);
    Ok(page(posts, total, n, 25))
}

#[utoipa::path(post, path = "/v1/admin/posts", tag = "admin", security(("bearer" = [])), request_body = NewPost, responses((status = 201, body = Data<Created>), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn create(State(state): State<AppState>, viewer: Viewer, Body(input): Body<NewPost>) -> Result<Response> {
    let admin = viewer.admin()?;
    let title = validation::line(&input.title);
    let mut c = Checker::default();
    c.length(&title, 3, 120, "title");
    c.finish()?;
    let mut tx = state.db.begin(Some(admin)).await?;
    let id = sqlx::query_scalar("insert into posts (title, author_id) values ($1, $2) returning id")
        .bind(title)
        .bind(admin)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(created(Created { id }))
}

#[utoipa::path(get, path = "/v1/admin/posts/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<PostEditor>), (status = 404, body = ErrorResponse)))]
pub async fn edit(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    let post =
        json_opt!(tx, PostEditor, "select app.post_card(p) || jsonb_build_object('body_md', p.body_md) from posts p where id = $1", id)?;
    Ok(ok(post.ok_or_else(missing)?))
}

/// Saves the text. `published` puts the post online or takes it back.
#[utoipa::path(put, path = "/v1/admin/posts/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = PostInput, responses((status = 204), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn save(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, Body(input): Body<PostInput>) -> Result<Response> {
    let admin = viewer.admin()?;
    let (title, excerpt, body) = (validation::line(&input.title), validation::line(&input.excerpt), validation::text(&input.body_md));
    let least = usize::from(input.published); // a draft may still be empty
    let mut c = Checker::default();
    c.length(&title, 3, 120, "title");
    c.length(&excerpt, least, 200, "excerpt");
    c.length(&body, least, 40_000, "body_md");
    c.finish()?;
    let mut tx = state.db.begin(Some(admin)).await?;
    let saved = exec!(
        tx,
        "update posts set title = $2, excerpt = $3, body_md = $4, published_at = case when $5 then coalesce(published_at, now()) end where id = $1",
        id,
        title,
        excerpt,
        body,
        input.published
    )?;
    if saved.rows_affected() == 0 {
        return Err(missing());
    }
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/admin/posts/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn delete(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    if exec!(tx, "delete from posts where id = $1", id)?.rows_affected() == 0 {
        return Err(missing());
    }
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// The replaced file is queued for deletion by a database trigger.
async fn set_cover(state: &AppState, admin: Uuid, id: Uuid, path: Option<&str>) -> Result<()> {
    let mut tx = state.db.begin(Some(admin)).await?;
    if exec!(tx, "update posts set cover_path = $2 where id = $1", id, path)?.rows_affected() == 0 {
        return Err(missing());
    }
    tx.commit().await?;
    state.cache.clear();
    Ok(())
}

#[utoipa::path(put, path = "/v1/admin/posts/{id}/cover", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)),
    request_body(content_type = "multipart/form-data"), responses((status = 200, body = Data<Created>, description = "The cover's new address"), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn put_cover(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, form: Multipart) -> Result<Response> {
    let admin = viewer.admin()?;
    let (path, ..) = editor::store_image(&state, "posts".into(), editor::read_file(form).await?).await?;
    if let Err(error) = set_cover(&state, admin, id, Some(&path)).await {
        editor::discard(&state, &path).await;
        return Err(error);
    }
    Ok(ok(Created { id: editor::stored_id(&path)? }))
}

#[utoipa::path(delete, path = "/v1/admin/posts/{id}/cover", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn delete_cover(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    set_cover(&state, viewer.admin()?, id, None).await?;
    Ok(done())
}
