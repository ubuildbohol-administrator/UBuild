//! Moderation and administration. Each handler checks the role, and the database function or policy
//! it calls checks it again.
use axum::{extract::State, http::StatusCode, response::Response};
use sqlx::types::Json as Db;
use uuid::Uuid;

use super::{Body, Path, Query, created, done, ok, page, page_no};
use crate::{
    auth::Viewer,
    db::split_total,
    errors::{AppError, ErrorResponse, Result},
    exec, json_all, json_opt,
    models::*,
    services::supabase,
    state::AppState,
    validation::{self, Checker},
};

#[utoipa::path(get, path = "/v1/admin/overview", tag = "admin", security(("bearer" = [])), responses((status = 200, body = Data<AdminOverview>), (status = 403, body = ErrorResponse)))]
pub async fn overview(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    let overview = json_opt!(
        tx,
        AdminOverview,
        "select jsonb_build_object('pending_users', (select count(*) from profiles where verification_status = 'pending'), 'pending_projects', (select count(*) from project_versions where state = 'pending'),
           'open_reports', (select count(*) from reports where status = 'open'), 'deletion_requests', (select count(*) from deletion_requests), 'users', (select count(*) from profiles),
           'published_projects', (select count(*) from projects where state = 'published'), 'suspended_users', (select count(*) from profiles where suspended_at is not null),
           'card_requests', (select count(*) from card_requests where state = 'requested'))"
    )?;
    Ok(ok(overview.ok_or_else(|| AppError::internal("no overview"))?))
}

/// `status` is pending, verified, rejected, suspended or deletion.
#[utoipa::path(get, path = "/v1/admin/users", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<AdminUser>), (status = 403, body = ErrorResponse)))]
pub async fn users(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    let rows: Vec<(Db<AdminUser>, i64)> = sqlx::query_as(
        "select jsonb_build_object('person', app.person(p.id), 'verification_status', p.verification_status, 'role', app.role_of(p.id), 'suspended', p.suspended_at is not null,
           'deletion_requested', exists (select from deletion_requests d where d.user_id = p.id), 'created_at', p.created_at), count(*) over ()
         from profiles p where ($1::text is null or position(lower($1) in lower(p.full_name)) > 0)
           and case $2 when 'suspended' then p.suspended_at is not null when 'deletion' then exists (select from deletion_requests d where d.user_id = p.id) else $2 is null or p.verification_status = $2 end
         order by case when $2 = 'pending' then p.created_at end, p.created_at desc, p.id limit 25 offset $3",
    )
    .bind(validation::optional(q.q))
    .bind(validation::optional(q.status))
    .bind((n - 1) * 25)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 25))
}

/// Registration details, needed to verify someone. Every view is written to the audit log.
#[utoipa::path(get, path = "/v1/admin/users/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<AdminIdentity>), (status = 403, body = ErrorResponse)))]
pub async fn user(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    exec!(tx, "select app.require_over($1)", id)?;
    let identity = json_opt!(tx, AdminIdentity, "select app.reveal_identity($1)", id)?;
    tx.commit().await?;
    Ok(ok(identity.ok_or_else(|| AppError::rule(StatusCode::NOT_FOUND, "user_not_found"))?))
}

fn note(value: Option<String>) -> Option<String> {
    validation::optional(value).map(|v| v.chars().take(500).collect())
}

#[utoipa::path(post, path = "/v1/admin/users/{id}/verification", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = Verdict, responses((status = 204), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn verify(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, Body(input): Body<Verdict>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    exec!(tx, "select app.verify_user($1, $2, $3, $4)", id, input.approve, note(input.note), input.release_student_id)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(put, path = "/v1/admin/users/{id}/role", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = RoleInput, responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn set_role(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<RoleInput>,
) -> Result<Response> {
    if !matches!(input.role.as_str(), "member" | "moderator" | "administrator") {
        return Err(AppError::field("role", "Choose Member, Moderator or Administrator."));
    }
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.set_role($1, $2)", id, input.role)?;
    tx.commit().await?;
    Ok(done())
}

/// The only badge that is given by hand, by the main administrator, who may take it too.
#[utoipa::path(put, path = "/v1/admin/users/{id}/founder", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = FounderInput, responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn set_founder(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<FounderInput>,
) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.set_founder($1, $2)", id, input.founder)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(put, path = "/v1/admin/users/{id}/suspension", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = SuspensionInput, responses((status = 204), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn suspend(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<SuspensionInput>,
) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    exec!(tx, "select app.set_suspended($1, $2, $3)", id, input.suspended, note(input.reason))?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// Carries out a deletion the person asked for. Team projects are handed over first; the rest goes with the account.
#[utoipa::path(delete, path = "/v1/admin/users/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 409, body = ErrorResponse)))]
pub async fn delete_user(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.prepare_deletion($1)", id)?;
    tx.commit().await?;
    supabase::delete_user(&state, id).await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/admin/queue", tag = "admin", security(("bearer" = [])), responses((status = 200, body = Data<Vec<QueueItem>>), (status = 403, body = ErrorResponse)))]
pub async fn queue(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    let items = json_all!(
        tx,
        QueueItem,
        "select jsonb_build_object('project_id', p.id, 'title', v.title, 'short_description', v.short_description, 'version_no', v.version_no, 'is_update', p.published_version_id is not null,
           'owner', app.person(p.owner_id), 'submitted_at', v.submitted_at) from project_versions v join projects p on p.id = v.project_id where v.state = 'pending' order by v.submitted_at limit 100"
    )?;
    Ok(ok(items))
}

#[utoipa::path(post, path = "/v1/admin/projects/{id}/verdict", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = Verdict, responses((status = 204), (status = 409, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn review_project(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<Verdict>,
) -> Result<Response> {
    let reason = input.note.map(|n| validation::text(&n).chars().take(1000).collect::<String>());
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    exec!(tx, "select app.review_project($1, $2, $3)", id, input.approve, reason)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/admin/projects", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<AdminProject>), (status = 403, body = ErrorResponse)))]
pub async fn projects(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    let rows: Vec<(Db<AdminProject>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', p.id, 'slug', p.slug, 'title', v.title, 'state', p.state, 'owner', app.person(p.owner_id), 'votes', p.vote_count,
           'updated_at', p.updated_at), count(*) over ()
         from projects p join project_versions v on v.id = p.published_version_id
         where ($1::text is null or position(lower($1) in lower(v.title)) > 0) and ($2::text is null or p.state = $2) order by p.published_at desc, p.id limit 25 offset $3",
    )
    .bind(validation::optional(q.q))
    .bind(validation::optional(q.status))
    .bind((n - 1) * 25)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 25))
}

/// Gives a verified member one of the ten seats that choose the Spotlight, or takes it back.
#[utoipa::path(put, path = "/v1/admin/senators/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = SenatorInput, responses((status = 204), (status = 403, body = ErrorResponse), (status = 409, body = ErrorResponse)))]
pub async fn set_senator(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<SenatorInput>,
) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.set_senator($1, $2)", id, input.seated)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// Newest written reviews.
#[utoipa::path(get, path = "/v1/admin/content", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<ContentItem>), (status = 403, body = ErrorResponse)))]
pub async fn content(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    let rows: Vec<(Db<ContentItem>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', c.id, 'kind', c.kind, 'body', c.body, 'rating', c.rating, 'author', app.person(c.author_id), 'project_title', v.title, 'project_slug', p.slug, 'created_at', c.created_at), count(*) over ()
         from (select id, 'review' as kind, body, rating, reviewer_id as author_id, project_id, created_at from reviews where hidden_at is null and body <> '') c
         join projects p on p.id = c.project_id join project_versions v on v.id = p.published_version_id
         order by c.created_at desc, c.id limit 25 offset $1",
    )
    .bind((n - 1) * 25)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 25))
}

#[utoipa::path(post, path = "/v1/admin/content/{kind}/{id}/removal", tag = "admin", security(("bearer" = [])), params(("kind" = String, Path), ("id" = Uuid, Path)), request_body = RemovalInput, responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn remove_content(
    State(state): State<AppState>,
    viewer: Viewer,
    Path((kind, id)): Path<(String, Uuid)>,
    Body(input): Body<RemovalInput>,
) -> Result<Response> {
    if !matches!(kind.as_str(), "comment" | "review") {
        return Err(AppError::rule(StatusCode::NOT_FOUND, "target_not_found"));
    }
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    exec!(tx, "select app.moderate_content($1, $2, $3)", kind, id, note(input.reason))?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/admin/reports", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<Report>), (status = 403, body = ErrorResponse)))]
pub async fn reports(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    let rows: Vec<(Db<Report>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', r.id, 'target_type', r.target_type, 'target_id', r.target_id, 'project_title', v.title, 'project_slug', case when p.state = 'published' then p.slug end,
           'excerpt', left(case r.target_type when 'comment' then c.body when 'review' then w.body else v.short_description end, 400),
           'author', app.person(case r.target_type when 'comment' then c.author_id when 'review' then w.reviewer_id else p.owner_id end),
           'reason', r.reason, 'details', r.details, 'reporter', app.person(r.reporter_id), 'status', r.status, 'created_at', r.created_at), count(*) over ()
         from reports r left join projects p on p.id = r.project_id left join project_versions v on v.id = p.published_version_id
         left join comments c on r.target_type = 'comment' and c.id = r.target_id left join reviews w on r.target_type = 'review' and w.id = r.target_id
         where r.status = $1 order by r.created_at, r.id limit 25 offset $2",
    )
    .bind(validation::optional(q.status).unwrap_or_else(|| "open".into()))
    .bind((n - 1) * 25)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 25))
}

#[utoipa::path(post, path = "/v1/admin/reports/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = ReportDecision, responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn resolve_report(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<ReportDecision>,
) -> Result<Response> {
    if !matches!(input.status.as_str(), "resolved" | "dismissed") {
        return Err(AppError::field("status", "Resolve or dismiss the report."));
    }
    let mut tx = state.db.begin(Some(viewer.staff()?)).await?;
    exec!(tx, "select app.resolve_report($1, $2, $3)", id, input.status, note(input.note))?;
    tx.commit().await?;
    Ok(done())
}

/// People who asked for a printed card, with what the card shows. `status` is requested, ready, handed_over or cancelled.
#[utoipa::path(get, path = "/v1/admin/cards", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<CardRequest>), (status = 403, body = ErrorResponse)))]
pub async fn cards(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    let rows: Vec<(Db<CardRequest>, i64)> = sqlx::query_as(
        "select jsonb_build_object('id', r.id, 'person', app.person(r.user_id), 'state', r.state, 'created_at', r.created_at,
           'card', jsonb_build_object('number', r.member_no, 'student_id', app.reveal_identity(r.user_id) ->> 'student_id', 'code', r.card_code, 'joined_at', r.joined_at,
             'confirmed', r.confirmed, 'request', r.state)), r.total
         from (select c.*, p.member_no, p.card_code, p.created_at as joined_at, p.verification_status = 'verified' as confirmed, count(*) over () as total
           from card_requests c join profiles p on p.id = c.user_id where c.state = $1 order by c.created_at, c.id limit 10 offset $2) r",
    )
    .bind(validation::optional(q.status).unwrap_or_else(|| "requested".into()))
    .bind((n - 1) * 10)
    .fetch_all(&mut *tx)
    .await?;
    // Keeps the record that these student IDs were seen.
    tx.commit().await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 10))
}

#[utoipa::path(put, path = "/v1/admin/cards/{id}", tag = "admin", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = CardDecision, responses((status = 204), (status = 409, body = ErrorResponse)))]
pub async fn set_card(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<CardDecision>,
) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.admin()?)).await?;
    exec!(tx, "select app.set_card($1, $2)", id, input.state)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(put, path = "/v1/admin/site", tag = "admin", security(("bearer" = [])), request_body = ThemeInput, responses((status = 204), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn set_theme(State(state): State<AppState>, viewer: Viewer, Body(input): Body<ThemeInput>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.set_theme($1)", input.theme)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// Closes the site to visitors, or opens it again. Staff keep their access either way.
#[utoipa::path(put, path = "/v1/admin/maintenance", tag = "admin", security(("bearer" = [])), request_body = MaintenanceInput, responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn set_maintenance(State(state): State<AppState>, viewer: Viewer, Body(input): Body<MaintenanceInput>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    exec!(tx, "select app.set_maintenance($1)", input.on)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(get, path = "/v1/admin/audit", tag = "admin", security(("bearer" = [])), params(ListQuery), responses((status = 200, body = Page<AuditEntry>), (status = 403, body = ErrorResponse)))]
pub async fn audit(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    let rows: Vec<(Db<AuditEntry>, i64)> = sqlx::query_as(
        "select to_jsonb(a) || jsonb_build_object('actor', app.person(a.actor_id)), count(*) over () from audit_logs a where $1::text is null or a.action like $1 || '%' order by a.id desc limit 50 offset $2",
    )
    .bind(validation::optional(q.kind))
    .bind((n - 1) * 50)
    .fetch_all(&mut *tx)
    .await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 50))
}

/// Archives any finished week the scheduled job has not reached yet. Safe to repeat.
#[utoipa::path(post, path = "/v1/admin/leaderboard/archive", tag = "admin", security(("bearer" = [])), responses((status = 200, body = Data<i32>, description = "Weeks archived just now")))]
pub async fn archive_weeks(State(state): State<AppState>, viewer: Viewer) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    let weeks: i32 = sqlx::query_scalar("select app.archive_weeks()").fetch_one(&mut *tx).await?;
    tx.commit().await?;
    state.cache.clear();
    Ok(ok(weeks))
}

/// The three taxonomies share one shape. Names come from this enum, never from the request.
#[derive(Clone, Copy)]
enum Kind {
    Departments,
    Categories,
    Tags,
}

impl Kind {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "departments" => Ok(Self::Departments),
            "categories" => Ok(Self::Categories),
            "tags" => Ok(Self::Tags),
            _ => Err(AppError::not_found("There is nothing at this address.")),
        }
    }
}

#[utoipa::path(get, path = "/v1/admin/taxonomy/{kind}", tag = "admin", security(("bearer" = [])), params(("kind" = String, Path, description = "departments, categories or tags"), ListQuery), responses((status = 200, body = Page<TaxonomyItem>), (status = 403, body = ErrorResponse)))]
pub async fn taxonomy(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(kind): Path<String>,
    Query(q): Query<ListQuery>,
) -> Result<Response> {
    let sql = match Kind::parse(&kind)? {
        Kind::Departments => "select to_jsonb(t) || jsonb_build_object('uses', (select count(*) from project_departments x where x.department_id = t.id)), count(*) over () from departments t
              where $1::text is null or position(lower($1) in lower(t.name)) > 0 order by t.sort_order, t.name limit 50 offset $2",
        Kind::Categories => "select to_jsonb(t) || jsonb_build_object('uses', (select count(*) from project_versions x where x.category_id = t.id and x.state = 'approved')), count(*) over () from categories t
              where $1::text is null or position(lower($1) in lower(t.name)) > 0 order by t.sort_order, t.name limit 50 offset $2",
        Kind::Tags => "select to_jsonb(t) || jsonb_build_object('sort_order', 0, 'uses', (select count(*) from project_tags x where x.tag_id = t.id)), count(*) over () from tags t
              where $1::text is null or position(lower($1) in lower(t.name)) > 0 order by lower(t.name) limit 50 offset $2",
    };
    let n = page_no(q.page);
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    let rows: Vec<(Db<TaxonomyItem>, i64)> =
        sqlx::query_as(sql).bind(validation::optional(q.q)).bind((n - 1) * 50).fetch_all(&mut *tx).await?;
    let (items, total) = split_total(rows);
    Ok(page(items, total, n, 50))
}

fn check_taxonomy(kind: Kind, i: TaxonomyInput) -> Result<TaxonomyInput> {
    let mut c = Checker::default();
    let name = validation::line(&i.name);
    c.length(&name, 1, if matches!(kind, Kind::Tags) { 40 } else { 60 }, "name");
    let (abbr, color, icon) = (validation::optional(i.abbr), validation::optional(i.color), validation::optional(i.icon));
    if matches!(kind, Kind::Departments) {
        c.check(
            abbr.as_deref().is_some_and(|a| (2..=6).contains(&a.len()) && a.bytes().all(|b| b.is_ascii_uppercase())),
            "abbr",
            "Use 2 to 6 capital letters.",
        );
        c.check(
            color
                .as_deref()
                .is_some_and(|v| v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))),
            "color",
            "Choose a color.",
        );
        c.check(
            icon.as_deref()
                .is_some_and(|v| (2..=40).contains(&v.len()) && v.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))),
            "icon",
            "Choose an icon.",
        );
    }
    c.finish()?;
    Ok(TaxonomyInput { name, abbr, color, icon, ..i })
}

#[utoipa::path(post, path = "/v1/admin/taxonomy/{kind}", tag = "admin", security(("bearer" = [])), params(("kind" = String, Path)), request_body = TaxonomyInput, responses((status = 201, body = Data<Created>), (status = 409, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn add_taxonomy(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(kind): Path<String>,
    Body(input): Body<TaxonomyInput>,
) -> Result<Response> {
    let kind = Kind::parse(&kind)?;
    let i = check_taxonomy(kind, input)?;
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    let id: Uuid = match kind {
        Kind::Departments => {
            sqlx::query_scalar("insert into departments (name, slug, abbr, color, icon, is_active, sort_order) values ($1, app.slugify($1), $2, $3, $4, $5, $6) returning id")
                .bind(i.name)
                .bind(i.abbr)
                .bind(i.color)
                .bind(i.icon)
                .bind(i.is_active)
                .bind(i.sort_order.unwrap_or(100))
        }
        Kind::Categories => sqlx::query_scalar("insert into categories (name, slug, is_active, sort_order) values ($1, app.slugify($1), $2, $3) returning id")
            .bind(i.name)
            .bind(i.is_active)
            .bind(i.sort_order.unwrap_or(100)),
        Kind::Tags => sqlx::query_scalar("insert into tags (name, slug, is_active) values ($1, app.slugify(replace(replace($1, '+', ' plus '), '#', ' sharp ')), $2) returning id")
            .bind(i.name)
            .bind(i.is_active),
    }
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    state.cache.clear();
    Ok(created(Created { id }))
}

/// Renames or deactivates. Slugs never change, so shared links keep working.
#[utoipa::path(put, path = "/v1/admin/taxonomy/{kind}/{id}", tag = "admin", security(("bearer" = [])), params(("kind" = String, Path), ("id" = Uuid, Path)), request_body = TaxonomyInput, responses((status = 204), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn edit_taxonomy(
    State(state): State<AppState>,
    viewer: Viewer,
    Path((kind, id)): Path<(String, Uuid)>,
    Body(input): Body<TaxonomyInput>,
) -> Result<Response> {
    let kind = Kind::parse(&kind)?;
    let i = check_taxonomy(kind, input)?;
    let mut tx = state.db.begin(Some(viewer.owner()?)).await?;
    let changed = match kind {
        Kind::Departments => exec!(
            tx,
            "update departments set name = $2, abbr = $3, color = $4, icon = $5, is_active = $6, sort_order = coalesce($7, sort_order) where id = $1",
            id,
            i.name,
            i.abbr,
            i.color,
            i.icon,
            i.is_active,
            i.sort_order
        )?,
        Kind::Categories => exec!(
            tx,
            "update categories set name = $2, is_active = $3, sort_order = coalesce($4, sort_order) where id = $1",
            id,
            i.name,
            i.is_active,
            i.sort_order
        )?,
        Kind::Tags => exec!(tx, "update tags set name = $2, is_active = $3 where id = $1", id, i.name, i.is_active)?,
    };
    if changed.rows_affected() == 0 {
        return Err(AppError::not_found("That entry does not exist."));
    }
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}
