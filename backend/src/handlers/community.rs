//! Votes, bookmarks, comments, reviews and reports.
use axum::{extract::State, http::StatusCode, response::Response};
use sqlx::types::Json as Db;
use uuid::Uuid;

use super::{Body, Path, Query, created, done, ok, page, page_no};
use crate::{
    auth::Viewer,
    db::split_total,
    errors::{AppError, ErrorResponse, Result},
    exec, json_opt,
    models::*,
    state::AppState,
    validation::{self, Checker},
};

async fn set_vote(state: AppState, viewer: Viewer, id: Uuid, active: bool) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    exec!(tx, "select app.set_vote($1, $2)", id, active)?;
    let (slug, votes, week_votes): (String, i32, i32) =
        sqlx::query_as("select slug, vote_count, app.week_votes(id) from projects where id = $1").bind(id).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    state.cache.forget_project(&slug).await;
    Ok(ok(VoteResult { voted: active, votes, week_votes }))
}

/// Idempotent. A repeated vote never moves the original timestamp, so it cannot earn new ranking credit.
#[utoipa::path(put, path = "/v1/projects/{id}/vote", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<VoteResult>), (status = 403, body = ErrorResponse), (status = 404, body = ErrorResponse)))]
pub async fn vote(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    set_vote(state, viewer, id, true).await
}

#[utoipa::path(delete, path = "/v1/projects/{id}/vote", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<VoteResult>), (status = 403, body = ErrorResponse)))]
pub async fn unvote(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    set_vote(state, viewer, id, false).await
}

#[utoipa::path(put, path = "/v1/projects/{id}/bookmark", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn bookmark(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let user = viewer.active()?;
    let mut tx = state.db.begin(Some(user)).await?;
    let found: bool = sqlx::query_scalar("select app.is_published($1)").bind(id).fetch_one(&mut *tx).await?;
    if !found {
        return Err(AppError::rule(StatusCode::NOT_FOUND, "project_not_found"));
    }
    exec!(tx, "insert into bookmarks (user_id, project_id) values ($1, $2) on conflict do nothing", user, id)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/projects/{id}/bookmark", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn unbookmark(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let user = viewer.active()?;
    let mut tx = state.db.begin(Some(user)).await?;
    exec!(tx, "delete from bookmarks where user_id = $1 and project_id = $2", user, id)?;
    tx.commit().await?;
    Ok(done())
}

const COMMENT: &str = "jsonb_build_object('id', c.id, 'author', case when c.deleted_at is null then app.person(c.author_id) end, 'body', c.body, 'helpful_count', c.helpful_count,
   'edited', c.edited_at is not null, 'deleted', c.deleted_at is not null, 'created_at', c.created_at, 'mine', c.author_id is not distinct from $2 and $2 is not null,
   'voted', exists (select from comment_votes cv where cv.comment_id = c.id and cv.user_id = $2))";

/// Top-level comments, 15 a page, each with its replies. A removed comment stays as a placeholder only while it has replies.
#[utoipa::path(get, path = "/v1/projects/{id}/comments", tag = "community", params(("id" = Uuid, Path), ListQuery), responses((status = 200, body = Page<Comment>)))]
pub async fn comments(
    State(state): State<AppState>,
    viewer: Option<Viewer>,
    Path(id): Path<Uuid>,
    Query(q): Query<ListQuery>,
) -> Result<Response> {
    let n = page_no(q.page);
    let order = match q.sort.as_deref() {
        Some("oldest") => "c.created_at, c.id",
        Some("helpful") => "c.helpful_count desc, c.created_at desc, c.id",
        _ => "c.created_at desc, c.id",
    };
    let visible = |alias: &str| {
        format!("({alias}.deleted_at is null or exists (select from comments k where k.parent_id = {alias}.id and k.deleted_at is null))")
    };
    let sql = format!(
        "select {COMMENT} || jsonb_build_object('replies', coalesce((select jsonb_agg(r.doc order by r.created_at, r.id) from
             (select {COMMENT} || '{{\"replies\": []}}'::jsonb as doc, c.created_at, c.id from comments c where c.parent_id = top.id and c.deleted_at is null order by c.created_at limit 100) r), '[]')), top.total
         from (select c.*, count(*) over () as total, row_number() over (order by {order}) as n from comments c where c.project_id = $1 and c.parent_id is null and {visible} order by {order} limit 15 offset $3) top
         cross join lateral (select top.id, top.author_id, top.body, top.helpful_count, top.edited_at, top.deleted_at, top.created_at) c order by top.n",
        visible = visible("c")
    );
    let user = viewer.map(|v| v.id);
    let mut tx = state.db.begin(user).await?;
    let rows: Vec<(Db<Comment>, i64)> =
        sqlx::query_as(sqlx::AssertSqlSafe(sql)).bind(id).bind(user).bind((n - 1) * 15).fetch_all(&mut *tx).await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 15))
}

fn check_comment(body: &str) -> Result<String> {
    let body = validation::text(body);
    let mut c = Checker::default();
    c.length(&body, 1, 2000, "body");
    c.check(body.matches("http").count() <= 3, "body", "Use at most three links in a comment.");
    c.finish().map(|()| body)
}

async fn slug_of(tx: &mut crate::db::Tx, project: Uuid) -> Result<String> {
    Ok(sqlx::query_scalar("select slug from projects where id = $1").bind(project).fetch_one(&mut **tx).await?)
}

#[utoipa::path(post, path = "/v1/projects/{id}/comments", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = NewComment,
    responses((status = 201, body = Data<Comment>), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse), (status = 429, body = ErrorResponse)))]
pub async fn add_comment(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<NewComment>,
) -> Result<Response> {
    let user = viewer.participant()?;
    let body = check_comment(&input.body)?;
    let mut tx = state.db.begin(Some(user)).await?;
    let comment: Uuid =
        sqlx::query_scalar("insert into comments (project_id, author_id, parent_id, body) values ($1, $2, $3, $4) returning id")
            .bind(id)
            .bind(user)
            .bind(input.parent_id)
            .bind(body)
            .fetch_one(&mut *tx)
            .await?;
    let sql = format!("select {COMMENT} || '{{\"replies\": []}}'::jsonb from comments c where c.id = $1");
    let doc = json_opt!(tx, Comment, sqlx::AssertSqlSafe(sql), comment, user)?;
    let slug = slug_of(&mut tx, id).await?;
    tx.commit().await?;
    state.cache.forget_project(&slug).await;
    Ok(created(doc.ok_or_else(|| AppError::internal("comment vanished"))?))
}

#[utoipa::path(put, path = "/v1/comments/{id}", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = CommentInput, responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn edit_comment(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<CommentInput>,
) -> Result<Response> {
    let body = check_comment(&input.body)?;
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    let changed = exec!(
        tx,
        "update comments set body = $2, edited_at = now() where id = $1 and author_id = $3 and deleted_at is null",
        id,
        body,
        viewer.id
    )?;
    if changed.rows_affected() == 0 {
        return Err(AppError::rule(StatusCode::NOT_FOUND, "comment_not_found"));
    }
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/comments/{id}", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn delete_comment(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    let project: Option<Uuid> = sqlx::query_scalar(
        "update comments set body = '', deleted_at = now() where id = $1 and author_id = $2 and deleted_at is null returning project_id",
    )
    .bind(id)
    .bind(viewer.id)
    .fetch_optional(&mut *tx)
    .await?;
    let slug = slug_of(&mut tx, project.ok_or_else(|| AppError::rule(StatusCode::NOT_FOUND, "comment_not_found"))?).await?;
    tx.commit().await?;
    state.cache.forget_project(&slug).await;
    Ok(done())
}

#[utoipa::path(put, path = "/v1/comments/{id}/vote", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn helpful(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    exec!(tx, "insert into comment_votes (comment_id, user_id) values ($1, $2) on conflict do nothing", id, viewer.id)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/comments/{id}/vote", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn unhelpful(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "delete from comment_votes where comment_id = $1 and user_id = $2", id, viewer.id)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(get, path = "/v1/projects/{id}/reviews", tag = "community", params(("id" = Uuid, Path), ListQuery), responses((status = 200, body = Page<Review>)))]
pub async fn reviews(
    State(state): State<AppState>,
    viewer: Option<Viewer>,
    Path(id): Path<Uuid>,
    Query(q): Query<ListQuery>,
) -> Result<Response> {
    let n = page_no(q.page);
    let user = viewer.map(|v| v.id);
    let mut tx = state.db.begin(user).await?;
    let rows: Vec<(Db<Review>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', r.id, 'reviewer', app.person(r.reviewer_id), 'rating', r.rating, 'body', r.body, 'created_at', r.created_at, 'edited', r.updated_at > r.created_at + interval '1 minute',
           'mine', r.reviewer_id is not distinct from $2), count(*) over ()
         from reviews r where r.project_id = $1 and r.hidden_at is null and not r.suspended and r.body <> '' order by r.created_at desc, r.id limit 10 offset $3",
    )
    .bind(id)
    .bind(user)
    .bind((n - 1) * 10)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 10))
}

#[utoipa::path(get, path = "/v1/projects/{id}/review", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<Option<MyReview>>)))]
pub async fn my_review(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    Ok(ok(json_opt!(
        tx,
        MyReview,
        "select to_jsonb(r) from reviews r where project_id = $1 and reviewer_id = $2 and hidden_at is null",
        id,
        viewer.id
    )?))
}

/// Creates this person's one review, or changes it.
#[utoipa::path(put, path = "/v1/projects/{id}/review", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = ReviewInput,
    responses((status = 204), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn review(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<ReviewInput>,
) -> Result<Response> {
    let user = viewer.participant()?;
    let body = validation::text(&input.body);
    let mut c = Checker::default();
    c.check((1..=5).contains(&input.rating), "rating", "Choose one to five stars.");
    // Stars alone are enough. Whoever writes something writes a sentence.
    if !body.is_empty() {
        c.length(&body, 10, 3000, "body");
    }
    c.finish()?;
    let mut tx = state.db.begin(Some(user)).await?;
    exec!(
        tx,
        "insert into reviews (project_id, reviewer_id, rating, body) values ($1, $2, $3, $4) on conflict (project_id, reviewer_id) do update set rating = excluded.rating, body = excluded.body",
        id,
        user,
        input.rating,
        body
    )?;
    let slug = slug_of(&mut tx, id).await?;
    tx.commit().await?;
    state.cache.forget_project(&slug).await;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/projects/{id}/review", tag = "community", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn delete_review(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "delete from reviews where project_id = $1 and reviewer_id = $2", id, viewer.id)?;
    let slug = slug_of(&mut tx, id).await?;
    tx.commit().await?;
    state.cache.forget_project(&slug).await;
    Ok(done())
}

#[utoipa::path(post, path = "/v1/reports", tag = "community", security(("bearer" = [])), request_body = ReportInput, responses((status = 204), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn report(State(state): State<AppState>, viewer: Viewer, Body(input): Body<ReportInput>) -> Result<Response> {
    let details = validation::optional(input.details);
    let mut c = Checker::default();
    c.check(matches!(input.target_type.as_str(), "project" | "comment" | "review"), "target_type", "This cannot be reported.");
    c.check(
        matches!(input.reason.as_str(), "spam" | "harassment" | "inappropriate" | "plagiarism" | "privacy" | "other"),
        "reason",
        "Choose a reason.",
    );
    c.length(details.as_deref().unwrap_or_default(), 0, 1000, "details");
    c.finish()?;
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.create_report($1, $2, $3, $4)", input.target_type, input.target_id, input.reason, details)?;
    tx.commit().await?;
    Ok(done())
}
