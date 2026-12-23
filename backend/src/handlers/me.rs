//! Everything a signed-in person can read or change about themself.
use axum::{extract::State, http::StatusCode, response::Response};
use sqlx::types::Json as Db;
use uuid::Uuid;

use super::{Body, Path, Query, account::check_identity, done, ok, page, page_no};
use crate::{
    auth::Viewer,
    db::split_total,
    errors::{AppError, ErrorResponse, Result},
    exec, json_all, json_opt,
    models::*,
    state::AppState,
    validation::{self, Checker},
};

pub const NOTIFICATION_KINDS: [&str; 12] = [
    "project_approved",
    "project_rejected",
    "comment",
    "reply",
    "review",
    "invitation",
    "invitation_accepted",
    "leaderboard",
    "verification",
    "submission",
    "card_request",
    "signup",
];

#[utoipa::path(get, path = "/v1/me", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Me>), (status = 401, body = ErrorResponse)))]
pub async fn me(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let me = json_opt!(
        tx,
        Me,
        "select jsonb_build_object('person', app.person(p.id), 'role', app.role_of(p.id), 'owner', app.is_owner(), 'senator', exists (select from senators where user_id = p.id), 'verification_status', p.verification_status, 'verification_note', d.verification_note,
           'suspended', p.suspended_at is not null, 'two_step', p.two_step, 'unread', (select count(*) from notifications where user_id = p.id and read_at is null),
           'invitations', (select count(*) from project_members where user_id = p.id and status = 'invited'),
           'deletion_requested', exists (select from deletion_requests where user_id = p.id),
           'badge', (select case when accepted_at is not null then 'accepted' when app.on_published_project(p.id) then 'ready' else 'offered' end from badge_offers where user_id = p.id))
         from profiles p join private_user_details d on d.user_id = p.id where p.id = $1",
        viewer.id
    )?;
    Ok(ok(me.ok_or_else(AppError::unauthenticated)?))
}

#[utoipa::path(get, path = "/v1/me/card", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<MemberCard>)))]
pub async fn card(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let card = json_opt!(
        tx,
        MemberCard,
        "select jsonb_build_object('number', p.member_no, 'student_id', d.student_id, 'code', p.card_code, 'joined_at', p.created_at, 'confirmed', p.verification_status = 'verified', 'request', (select state from card_requests where user_id = p.id and state in ('requested', 'ready'))) from profiles p left join private_user_details d on d.user_id = p.id where p.id = $1",
        viewer.id
    )?;
    Ok(ok(card.ok_or_else(AppError::unauthenticated)?))
}

/// Asks for the printed card. Asking twice is still one card.
#[utoipa::path(post, path = "/v1/me/card/request", tag = "me", security(("bearer" = [])), responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn request_card(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    exec!(tx, "select app.request_card()")?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/me/card/request", tag = "me", security(("bearer" = [])), responses((status = 204), (status = 409, body = ErrorResponse)))]
pub async fn cancel_card(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.cancel_card()")?;
    tx.commit().await?;
    Ok(done())
}

/// Claims the badge this person was invited to. Needs one published project.
#[utoipa::path(put, path = "/v1/me/badge", tag = "me", security(("bearer" = [])), responses((status = 204), (status = 404, body = ErrorResponse), (status = 409, body = ErrorResponse)))]
pub async fn accept_badge(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.accept_badge()")?;
    tx.commit().await?;
    state.cache.clear(); // the mark shows wherever the name does
    Ok(done())
}

#[utoipa::path(get, path = "/v1/me/profile", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<MyProfile>)))]
pub async fn get_profile(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let profile = json_opt!(tx, MyProfile, "select to_jsonb(p) from profiles p where id = $1", viewer.id)?;
    Ok(ok(profile.ok_or_else(AppError::unauthenticated)?))
}

#[utoipa::path(put, path = "/v1/me/profile", tag = "me", security(("bearer" = [])), request_body = ProfileInput, responses((status = 204), (status = 422, body = ErrorResponse)))]
pub async fn put_profile(State(state): State<AppState>, viewer: Viewer, Body(input): Body<ProfileInput>) -> Result<Response> {
    let id = viewer.active()?;
    let mut tx = state.db.begin(Some(id)).await?;
    let current: String = sqlx::query_scalar("select handle from profiles where id = $1").bind(id).fetch_one(&mut *tx).await?;
    let mut c = Checker::default();
    // Usernames made at sign-up may be longer than people can choose, so an unchanged one is left alone.
    let handle = input.handle.filter(|h| *h != current).and_then(|h| c.parse(validation::username(&h), "handle"));
    let bio = validation::text(&input.bio);
    c.length(&bio, 0, 600, "bio");
    let mut social = |value: Option<String>, hosts: &[&str], before: &str, field| {
        validation::optional(value).and_then(|v| c.parse(validation::social(&v, hosts, before), field))
    };
    let github = social(input.github_url, &["github.com"], "", "github_url");
    let linkedin = social(input.linkedin_url, &["linkedin.com"], "in/", "linkedin_url");
    let facebook = social(input.facebook_url, &["facebook.com", "fb.com"], "", "facebook_url");
    let instagram = social(input.instagram_url, &["instagram.com"], "", "instagram_url");
    let tiktok = social(input.tiktok_url, &["tiktok.com"], "@", "tiktok_url");
    let youtube = social(input.youtube_url, &["youtube.com"], "@", "youtube_url");
    let x = social(input.x_url, &["x.com", "twitter.com"], "", "x_url");
    let portfolio = validation::optional(input.portfolio_url).and_then(|v| c.parse(validation::link(&v), "portfolio_url"));
    c.finish()?;
    exec!(
        tx,
        "update profiles set bio = $2, github_url = $3, linkedin_url = $4, portfolio_url = $5, is_public = $6, show_achievements = $7, handle = coalesce($8, handle),
           facebook_url = $9, instagram_url = $10, tiktok_url = $11, youtube_url = $12, x_url = $13 where id = $1",
        id,
        bio,
        github,
        linkedin,
        portfolio,
        input.is_public,
        input.show_achievements,
        handle,
        facebook,
        instagram,
        tiktok,
        youtube,
        x
    )?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/me/identity", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Identity>)))]
pub async fn get_identity(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let identity = json_opt!(
        tx,
        Identity,
        "select to_jsonb(p) || to_jsonb(d) from profiles p join private_user_details d on d.user_id = p.id where p.id = $1",
        viewer.id
    )?;
    Ok(ok(identity.ok_or_else(AppError::unauthenticated)?))
}

/// Correcting any verified detail returns the account to Pending until an administrator checks it again.
#[utoipa::path(put, path = "/v1/me/identity", tag = "me", security(("bearer" = [])), request_body = IdentityInput,
    responses((status = 200, body = Data<String>, description = "The resulting verification status"), (status = 422, body = ErrorResponse)))]
pub async fn put_identity(State(state): State<AppState>, viewer: Viewer, Body(input): Body<IdentityInput>) -> Result<Response> {
    let id = viewer.active()?;
    let mut c = Checker::default();
    let identity = check_identity(&mut c, input);
    c.finish()?;
    let mut tx = state.db.begin(Some(id)).await?;
    let status: String = sqlx::query_scalar("select app.update_identity($1)").bind(identity).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    state.cache.clear();
    Ok(ok(status))
}

#[utoipa::path(get, path = "/v1/me/projects", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Vec<MyProject>>)))]
pub async fn projects(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let projects = json_all!(
        tx,
        MyProject,
        "select jsonb_build_object('id', p.id, 'slug', p.slug, 'title', v.title, 'state', p.state, 'working_state', case when v.state in ('draft', 'pending', 'rejected') then v.state end,
           'rejection_reason', v.rejection_reason, 'is_owner', p.owner_id = $1, 'can_edit', m.can_edit, 'role_title', m.role_title, 'published_at', p.published_at, 'updated_at', greatest(p.updated_at, v.updated_at),
           'stats', jsonb_build_object('views', p.view_count, 'votes', p.vote_count, 'week_votes', app.week_votes(p.id), 'reviews', p.review_count,
              'rating', case when p.review_count > 0 then round(p.rating_sum::numeric / p.review_count, 1)::float8 end))
         from project_members m join projects p on p.id = m.project_id
         join lateral (select * from project_versions x where x.project_id = p.id order by x.version_no desc limit 1) v on true
         where m.user_id = $1 and m.status = 'accepted' order by greatest(p.updated_at, v.updated_at) desc",
        viewer.id
    )?;
    Ok(ok(projects))
}

#[utoipa::path(get, path = "/v1/me/bookmarks", tag = "me", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<ProjectCard>)))]
pub async fn bookmarks(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let rows: Vec<(Db<ProjectCard>, i64)> = sqlx::query_as(
        "select app.project_card(b.project_id), count(*) over () from bookmarks b join projects p on p.id = b.project_id and p.state = 'published'
         where b.user_id = $1 order by b.created_at desc limit 24 offset $2",
    )
    .bind(viewer.id)
    .bind((n - 1) * 24)
    .fetch_all(&mut *tx)
    .await?;
    let (cards, total) = split_total(rows);
    Ok(page(cards, total, n, 24))
}

#[utoipa::path(get, path = "/v1/me/invitations", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Vec<Invitation>>)))]
pub async fn invitations(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    Ok(ok(json_all!(tx, Invitation, "select * from app.my_invitations()")?))
}

#[utoipa::path(post, path = "/v1/me/invitations/{id}", tag = "me", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = InvitationReply,
    responses((status = 204), (status = 403, body = ErrorResponse), (status = 404, body = ErrorResponse)))]
pub async fn respond(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<InvitationReply>,
) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.respond_invitation($1, $2)", id, input.accept)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/me/notifications", tag = "me", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<Notification>)))]
pub async fn notifications(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let rows: Vec<(Db<Notification>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', n.id, 'kind', n.kind, 'title', n.data->>'title', 'project_id', n.project_id, 'actor', app.person(n.actor_id), 'rank', (n.data->>'rank')::int,
           'approved', (n.data->>'approved')::boolean, 'note', n.data->>'note', 'read', n.read_at is not null, 'created_at', n.created_at,
           'slug', (select p.slug from projects p where p.id = n.project_id and p.state = 'published'),
           'icon', (select jsonb_build_object('logo', right(v.logo_path, 36), 'department', app.department_json(d),
               'cover', (select jsonb_build_object('id', i.id, 'width', i.width, 'height', i.height) from project_images i where i.version_id = v.id order by i.is_cover desc, i.position limit 1))
             from projects p join project_versions v on v.project_id = p.id and (p.state <> 'published' or v.id = p.published_version_id)
             join departments d on d.id = v.primary_department_id where p.id = n.project_id order by v.created_at desc limit 1)), count(*) over ()
         from notifications n where n.user_id = $1 order by n.created_at desc, n.id limit 20 offset $2",
    )
    .bind(viewer.id)
    .bind((n - 1) * 20)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 20))
}

#[utoipa::path(post, path = "/v1/me/notifications/read", tag = "me", security(("bearer" = [])), request_body = MarkRead, responses((status = 204)))]
pub async fn mark_read(State(state): State<AppState>, viewer: Viewer, Body(input): Body<MarkRead>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(
        tx,
        "update notifications set read_at = now() where user_id = $1 and read_at is null and ($2::uuid is null or id = $2)",
        viewer.id,
        input.id
    )?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(get, path = "/v1/me/notification-mutes", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Vec<String>>, description = "Kinds switched off")))]
pub async fn get_mutes(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let kinds: Vec<String> =
        sqlx::query_scalar("select kind from notification_mutes where user_id = $1").bind(viewer.id).fetch_all(&mut *tx).await?;
    Ok(ok(kinds))
}

#[utoipa::path(put, path = "/v1/me/notification-mutes", tag = "me", security(("bearer" = [])), request_body = Vec<String>, responses((status = 204), (status = 422, body = ErrorResponse)))]
pub async fn put_mutes(State(state): State<AppState>, viewer: Viewer, Body(mut kinds): Body<Vec<String>>) -> Result<Response> {
    kinds.sort();
    kinds.dedup();
    if kinds.iter().any(|k| !NOTIFICATION_KINDS.contains(&k.as_str())) {
        return Err(AppError::field("kinds", "Unknown notification type."));
    }
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "delete from notification_mutes where user_id = $1", viewer.id)?;
    exec!(tx, "insert into notification_mutes select $1, unnest($2::text[])", viewer.id, kinds)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(get, path = "/v1/me/sessions", tag = "me", security(("bearer" = [])), responses((status = 200, body = Data<Vec<Session>>)))]
pub async fn sessions(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    Ok(ok(json_all!(
        tx,
        Session,
        "select to_jsonb(s) || jsonb_build_object('current', s.id is not distinct from $1) from app.my_sessions() s",
        viewer.session
    )?))
}

/// Signs every other device out.
#[utoipa::path(delete, path = "/v1/me/sessions", tag = "me", security(("bearer" = [])), responses((status = 204)))]
pub async fn end_other_sessions(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "select app.end_sessions(null, $1)", viewer.session)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/me/sessions/{id}", tag = "me", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn end_session(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "select app.end_sessions($1, null)", id)?;
    tx.commit().await?;
    Ok(done())
}

/// Asks for a code by email at every sign-in. Switching it on needs a session opened that way,
/// which proves the emails arrive, and signs out the devices that never gave a code.
#[utoipa::path(put, path = "/v1/me/two-step", tag = "me", security(("bearer" = [])), request_body = TwoStepInput, responses((status = 204), (status = 401, body = ErrorResponse)))]
pub async fn put_two_step(State(state): State<AppState>, viewer: Viewer, Body(input): Body<TwoStepInput>) -> Result<Response> {
    if input.on && !viewer.by_email {
        return Err(AppError::rule(StatusCode::UNAUTHORIZED, "code_required"));
    }
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "update profiles set two_step = $2 where id = $1", viewer.id, input.on)?;
    if input.on {
        exec!(tx, "select app.end_sessions(null, $1)", viewer.session)?;
    }
    tx.commit().await?;
    Ok(done())
}

/// What this person did with the listed projects. Kept apart from public data so that can stay cacheable.
#[utoipa::path(get, path = "/v1/me/project-state", tag = "me", security(("bearer" = [])), params(IdsQuery), responses((status = 200, body = Data<Vec<ViewerProjectState>>)))]
pub async fn project_state(State(state): State<AppState>, viewer: Viewer, Query(q): Query<IdsQuery>) -> Result<Response> {
    let ids: Vec<Uuid> = q.ids.split(',').filter_map(|s| s.parse().ok()).take(60).collect();
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let states = json_all!(
        tx,
        ViewerProjectState,
        "select jsonb_build_object('id', p.id, 'voted', exists (select from votes where project_id = p.id and user_id = $1 and active), 'bookmarked', exists (select from bookmarks where project_id = p.id and user_id = $1),
           'member', app.is_member(p.id, $1), 'votes', p.vote_count, 'week_votes', app.week_votes(p.id)) from projects p where p.id = any($2) and p.state = 'published'",
        viewer.id,
        ids
    )?;
    Ok(ok(states))
}

#[utoipa::path(post, path = "/v1/me/deletion-request", tag = "me", security(("bearer" = [])), request_body = DeletionInput, responses((status = 204)))]
pub async fn request_deletion(State(state): State<AppState>, viewer: Viewer, Body(input): Body<DeletionInput>) -> Result<Response> {
    let reason = validation::optional(input.reason).map(|r| r.chars().take(500).collect::<String>());
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "select app.request_deletion($1)", reason)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/me/deletion-request", tag = "me", security(("bearer" = [])), responses((status = 204)))]
pub async fn cancel_deletion(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    exec!(tx, "delete from deletion_requests where user_id = $1", viewer.id)?;
    tx.commit().await?;
    Ok(done())
}
