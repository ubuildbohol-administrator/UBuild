use axum::{
    extract::{Extension, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use sha2::Sha256;
use sqlx::types::Json as Db;
use uuid::Uuid;

use super::{Path, Query, done, ok, page_no, page_of};
use crate::{
    auth::Viewer,
    cache::project_key,
    db::{Tx, ping, split_total},
    errors::{AppError, ErrorResponse, Result},
    exec, json_all, json_opt,
    middleware::rate_limit::ClientIp,
    models::*,
    services::markdown,
    state::AppState,
};

const PER_PAGE: i64 = 24;
const DEPARTMENTS: &str = "select app.department_json(d) || jsonb_build_object('projects', (select count(*) from project_departments pd
     join projects p on p.id = pd.project_id and p.state = 'published' where pd.department_id = d.id)) from departments d where d.is_active order by d.sort_order, d.name";

#[utoipa::path(get, path = "/health/live", tag = "health", responses((status = 200, description = "The process is running")))]
pub async fn live() -> &'static str {
    "ok"
}

#[utoipa::path(get, path = "/health/ready", tag = "health", responses((status = 200, description = "The database is reachable"), (status = 503)))]
pub async fn ready(State(state): State<AppState>) -> StatusCode {
    let check = async { ping(&mut *state.db.pool.acquire().await?).await };
    if check.await.is_ok() { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE }
}

#[utoipa::path(get, path = "/v1/meta", tag = "discover", responses((status = 200, body = Data<Meta>)))]
pub async fn meta(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let departments = json_all!(tx, DepartmentCount, DEPARTMENTS)?;
        let categories = json_all!(
            tx,
            CategoryOption,
            "select jsonb_build_object('id', id, 'name', name, 'slug', slug) from categories where is_active order by sort_order, name"
        )?;
        Ok(Data { data: Meta { departments, categories } })
    };
    state.cache.json("meta".into(), &headers, load).await
}

async fn ranked(tx: &mut Tx, q: &LeaderboardQuery, limit: i32, offset: i32) -> Result<(Vec<RankedProject>, i64)> {
    let rows: Vec<(Db<RankedProject>, i64)> = sqlx::query_as(
        "select jsonb_build_object('rank', rank, 'period_votes', votes, 'project', app.project_card(project_id)), total
         from app.leaderboard($1, $2, $3, $4, $5, $6) order by rank",
    )
    .bind(q.period.as_deref().unwrap_or("week"))
    .bind(&q.department)
    .bind(&q.category)
    .bind(&q.status)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut **tx)
    .await?;
    Ok(split_total(rows))
}

#[utoipa::path(get, path = "/v1/home", tag = "discover", responses((status = 200, body = Data<Home>)))]
pub async fn home(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let stats = json_opt!(tx, Stats, "select to_jsonb(s) from platform_stats s")?.ok_or_else(|| AppError::internal("no stats"))?;
        let featured = json_opt!(tx, ProjectCard, "select app.project_card(project_id) from app.spotlight()")?;
        let week = LeaderboardQuery { period: None, department: None, category: None, status: None, page: None };
        let (weekly, _) = ranked(&mut tx, &week, 5, 0).await?;
        let recent = json_all!(
            tx,
            ProjectCard,
            "select app.project_card(id) from (select id, published_at from projects where state = 'published' order by published_at desc, id limit 6) p order by published_at desc, id"
        )?;
        let departments = json_all!(tx, DepartmentCount, DEPARTMENTS)?;
        Ok(Data { data: Home { stats, featured, weekly, recent, departments } })
    };
    state.cache.json("home".into(), &headers, load).await
}

/// The project the senators chose last week, and who they are.
#[utoipa::path(get, path = "/v1/spotlight", tag = "discover", responses((status = 200, body = Data<Spotlight>)))]
pub async fn spotlight(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let data = json_opt!(
            tx,
            Spotlight,
            "select jsonb_build_object('project', app.project_card(s.project_id), 'since', s.since, 'votes', coalesce(s.votes, 0),
               'senators', coalesce((select jsonb_agg(app.person(user_id) order by created_at, user_id) from senators), '[]'),
               'next_at', app.period_start('week', app.period_start('week') + interval '8 days'))
             from (select) one left join app.spotlight() s on true"
        )?
        .ok_or_else(|| AppError::internal("no spotlight"))?;
        Ok(Data { data })
    };
    state.cache.json("spotlight".into(), &headers, load).await
}

#[utoipa::path(get, path = "/v1/projects", tag = "discover", params(DiscoverQuery), responses((status = 200, body = Page<ProjectCard>)))]
pub async fn discover(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<DiscoverQuery>) -> Result<Response> {
    let page = page_no(q.page);
    let search = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(|s| s.chars().take(100).collect::<String>().to_lowercase());
    let mut tags: Vec<String> = q.tags.iter().flat_map(|t| t.split(',')).filter(|t| !t.is_empty()).take(8).map(str::to_owned).collect();
    tags.sort();
    tags.dedup();
    let sort = q.sort.as_deref().unwrap_or(if search.is_some() { "relevance" } else { "recent" });
    let key = format!("discover:{:?}", (&search, &q.department, &q.category, &q.status, &q.project_type, &tags, sort, page));
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let rows: Vec<(Db<ProjectCard>, i64)> = sqlx::query_as(
            "select app.project_card(d.project_id), d.total from app.discover($1, $2, $3, $4, $5, $6, $7, $8, $9)
             with ordinality d (project_id, total, n) order by d.n",
        )
        .bind(&search)
        .bind(&q.department)
        .bind(&q.category)
        .bind(&q.status)
        .bind(&q.project_type)
        .bind(&tags)
        .bind(sort)
        .bind(PER_PAGE as i32)
        .bind(((page - 1) * PER_PAGE) as i32)
        .fetch_all(&mut *tx)
        .await?;
        let (cards, total) = split_total(rows);
        Ok(page_of(cards, total, page, PER_PAGE))
    };
    state.cache.json(key, &headers, load).await
}

#[utoipa::path(get, path = "/v1/projects/{id}", tag = "discover", params(("id" = String, Path, description = "Project slug")),
    responses((status = 200, body = Data<ProjectDetail>), (status = 404, body = ErrorResponse)))]
pub async fn project(State(state): State<AppState>, headers: HeaderMap, Path(slug): Path<String>) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let mut detail = json_opt!(
            tx,
            ProjectDetail,
            "select app.project_card(p.id) || jsonb_build_object('description_html', v.description_md, 'academic_year', v.academic_year, 'started_on', v.started_on,
               'completed_on', v.completed_on, 'updated_at', coalesce(v.reviewed_at, p.updated_at), 'week_votes', app.week_votes(p.id),
               'links', jsonb_build_object('website_url', v.website_url, 'github_url', v.github_url, 'docs_url', v.docs_url, 'download_url', v.download_url,
                  'other_url', v.other_url, 'youtube_id', v.youtube_id),
               'additional_departments', coalesce((select jsonb_agg(app.department_json(d) order by d.sort_order) from project_departments pd
                  join departments d on d.id = pd.department_id where pd.project_id = p.id and not pd.is_primary), '[]'),
               'tags', coalesce((select jsonb_agg(jsonb_build_object('name', t.name, 'slug', t.slug) order by t.name) from project_tags pt
                  join tags t on t.id = pt.tag_id where pt.version_id = v.id), '[]'),
               'images', coalesce((select jsonb_agg(to_jsonb(i) order by i.position) from project_images i where i.version_id = v.id), '[]'),
               'team', coalesce((select jsonb_agg(jsonb_build_object('person', app.person(m.user_id), 'role_title', m.role_title)
                  order by m.user_id = p.owner_id desc, m.responded_at) from project_members m where m.project_id = p.id and m.status = 'accepted'), '[]'),
               'rating_distribution', (select jsonb_agg((select count(*) from reviews r where r.project_id = p.id and r.hidden_at is null and not r.suspended and r.rating = n) order by n) from generate_series(1, 5) n),
               'related', '[]'::jsonb)
             from projects p join project_versions v on v.id = p.published_version_id where p.slug = $1 and p.state = 'published'",
            &slug
        )?
        .ok_or_else(|| AppError::rule(StatusCode::NOT_FOUND, "project_not_found"))?;
        detail.description_html = markdown::render(&detail.description_html);
        detail.related = json_all!(
            tx,
            ProjectCard,
            "select app.project_card(r.id) from app.related($1, 3) with ordinality r (id, n) order by r.n",
            detail.card.id
        )?;
        Ok(Data { data: detail })
    };
    state.cache.json(project_key(&slug), &headers, load).await
}

#[utoipa::path(get, path = "/v1/leaderboard", tag = "leaderboard", params(LeaderboardQuery), responses((status = 200, body = Data<Leaderboard>)))]
pub async fn leaderboard(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<LeaderboardQuery>) -> Result<Response> {
    let period = q.period.as_deref().unwrap_or("week").to_owned();
    if !matches!(period.as_str(), "week" | "month" | "all" | "rated") {
        return Err(AppError::new(StatusCode::BAD_REQUEST, "invalid_query", "Choose week, month, all or rated."));
    }
    let page = page_no(q.page);
    let key = format!("leaderboard:{:?}", (&period, &q.department, &q.category, &q.status, page));
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let (entries, total) = ranked(&mut tx, &q, 25, ((page - 1) * 25) as i32).await?;
        let (starts_at, ends_at) = sqlx::query_as(
            "select case when $1 in ('week', 'month') then app.period_start($1) end,
               case $1 when 'week' then app.period_start('week', app.period_start('week') + interval '8 days')
                 when 'month' then app.period_start('month', app.period_start('month') + interval '32 days') end",
        )
        .bind(&period)
        .fetch_one(&mut *tx)
        .await?;
        Ok(Data { data: Leaderboard { period, starts_at, ends_at, entries, total } })
    };
    state.cache.json(key, &headers, load).await
}

const RESULT: &str = "jsonb_build_object('rank', r.rank, 'title', r.project_title, 'slug', (select p.slug from projects p where p.id = r.project_id and p.state = 'published'),
   'creator_name', r.creator_name, 'department', (select app.department_json(d) from departments d where d.id = r.department_id),
   'category', (select jsonb_build_object('name', c.name, 'slug', c.slug) from categories c where c.id = r.category_id), 'votes', r.votes, 'total_votes', r.total_votes)";

#[utoipa::path(get, path = "/v1/leaderboard/archive", tag = "leaderboard", params(ListQuery), responses((status = 200, body = Page<ArchivedWeek>)))]
pub async fn archive(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<ListQuery>) -> Result<Response> {
    let page = page_no(q.page);
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let sql = format!(
            "select to_jsonb(w) || jsonb_build_object('projects', (select count(*) from weekly_leaderboard_results r where r.week_start = w.week_start),
               'winner', (select {RESULT} from weekly_leaderboard_results r where r.week_start = w.week_start and r.rank = 1)), count(*) over ()
             from weekly_leaderboards w order by w.week_start desc limit 20 offset $1"
        );
        let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql)).bind((page - 1) * 20).fetch_all(&mut *tx).await?;
        let (weeks, total) = split_total::<ArchivedWeek>(rows);
        Ok(page_of(weeks, total, page, 20))
    };
    state.cache.json(format!("archive:{page}"), &headers, load).await
}

#[utoipa::path(get, path = "/v1/leaderboard/archive/{week}", tag = "leaderboard", params(("week" = chrono::NaiveDate, Path)),
    responses((status = 200, body = Data<WeekResults>), (status = 404, body = ErrorResponse)))]
pub async fn archived_week(State(state): State<AppState>, headers: HeaderMap, Path(week): Path<chrono::NaiveDate>) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let sql = format!(
            "select to_jsonb(w) || jsonb_build_object('results', coalesce((select jsonb_agg({RESULT} order by r.rank)
               from weekly_leaderboard_results r where r.week_start = w.week_start), '[]')) from weekly_leaderboards w where w.week_start = $1"
        );
        let results = json_opt!(tx, WeekResults, sqlx::AssertSqlSafe(sql), week)?;
        Ok(Data { data: results.ok_or_else(|| AppError::not_found("There is no archived leaderboard for that week."))? })
    };
    state.cache.json(format!("archive:{week}"), &headers, load).await
}

#[utoipa::path(get, path = "/v1/tags", tag = "discover", params(ListQuery), responses((status = 200, body = Data<Vec<Tag>>)))]
pub async fn tags(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<ListQuery>) -> Result<Response> {
    let q = q.q.unwrap_or_default().trim().to_lowercase().chars().take(40).collect::<String>();
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let tags = json_all!(
            tx,
            Tag,
            "select jsonb_build_object('name', t.name, 'slug', t.slug) from tags t
             left join (select pt.tag_id, count(*) as n from project_tags pt join projects p on p.published_version_id = pt.version_id and p.state = 'published' group by 1) used on used.tag_id = t.id
             where t.is_active and ($1 = '' or t.slug = $1 or position($1 in lower(t.name)) > 0) order by position($1 in lower(t.name)), used.n desc nulls last, t.name limit 12",
            &q
        )?;
        Ok(Data { data: tags })
    };
    state.cache.json(format!("tags:{q}"), &headers, load).await
}

#[utoipa::path(get, path = "/v1/users/{handle}", tag = "profiles", params(("handle" = String, Path)), responses((status = 200, body = Data<Profile>), (status = 404, body = ErrorResponse)))]
pub async fn profile(State(state): State<AppState>, headers: HeaderMap, Path(handle): Path<String>) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let profile = json_opt!(
            tx,
            Profile,
            "select app.person(u.id) || jsonb_build_object('is_public', u.is_public, 'joined_at', u.created_at, 'badges', coalesce(app.badges(u.id), '{}'), 'bio', case when u.is_public then u.bio else '' end,
               'github_url', case when u.is_public then u.github_url end, 'linkedin_url', case when u.is_public then u.linkedin_url end,
               'facebook_url', case when u.is_public then u.facebook_url end, 'instagram_url', case when u.is_public then u.instagram_url end, 'tiktok_url', case when u.is_public then u.tiktok_url end, 'youtube_url', case when u.is_public then u.youtube_url end, 'x_url', case when u.is_public then u.x_url end,
               'portfolio_url', case when u.is_public then u.portfolio_url end,
               'owned', coalesce((select jsonb_agg(app.project_card(p.id) order by p.published_at desc) from projects p where p.owner_id = u.id and p.state = 'published' and u.is_public), '[]'),
               'collaborations', coalesce((select jsonb_agg(app.project_card(p.id) order by p.published_at desc) from project_members m join projects p on p.id = m.project_id and p.state = 'published'
                  where m.user_id = u.id and m.status = 'accepted' and p.owner_id <> u.id and u.is_public), '[]'),
               'achievements', coalesce((select jsonb_agg(jsonb_build_object('week_start', r.week_start, 'rank', r.rank, 'title', r.project_title, 'slug', p.slug, 'votes', r.votes) order by r.week_start desc, r.rank)
                  from weekly_leaderboard_results r join projects p on p.id = r.project_id and p.state = 'published' join project_members m on m.project_id = p.id and m.status = 'accepted'
                  where m.user_id = u.id and r.rank <= 3 and u.is_public and u.show_achievements), '[]'))
             from profiles u where u.handle = $1 and u.suspended_at is null",
            &handle
        )?;
        Ok(Data { data: profile.ok_or_else(|| AppError::rule(StatusCode::NOT_FOUND, "user_not_found"))? })
    };
    state.cache.json(format!("user:{handle}"), &headers, load).await
}

/// How the whole site looks at the moment, chosen by an administrator.
#[utoipa::path(get, path = "/v1/site", tag = "site", responses((status = 200, body = Data<Site>)))]
pub async fn site(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let load = async {
        let mut tx = state.db.begin(None).await?;
        let (theme, maintenance): (String, bool) =
            sqlx::query_as("select theme, maintenance from site_settings").fetch_one(&mut *tx).await?;
        Ok(Data { data: Site { theme, maintenance } })
    };
    state.cache.json("site".into(), &headers, load).await
}

/// The username behind the QR code of a virtual ID.
#[utoipa::path(get, path = "/v1/cards/{code}", tag = "profiles", params(("code" = String, Path)), responses((status = 200, body = Data<String>), (status = 404, body = ErrorResponse)))]
pub async fn card_owner(State(state): State<AppState>, Path(code): Path<String>) -> Result<Response> {
    let mut tx = state.db.begin(None).await?;
    let handle: Option<String> = sqlx::query_scalar("select handle from profiles where card_code = $1 and suspended_at is null")
        .bind(code)
        .fetch_optional(&mut *tx)
        .await?;
    Ok(ok(handle.ok_or_else(|| AppError::rule(StatusCode::NOT_FOUND, "user_not_found"))?))
}

/// Finds people by name. Leaves out private profiles and anyone not verified, and never lists everybody.
#[utoipa::path(get, path = "/v1/people", tag = "profiles", params(ListQuery), responses((status = 200, body = Page<FoundPerson>)))]
pub async fn people(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<ListQuery>) -> Result<Response> {
    let page = page_no(q.page);
    let q = q.q.unwrap_or_default().trim().to_lowercase().chars().take(60).collect::<String>();
    let load = async {
        if q.chars().count() < 2 {
            return Ok(page_of(Vec::<FoundPerson>::new(), 0, page, PER_PAGE));
        }
        let mut tx = state.db.begin(None).await?;
        let rows = sqlx::query_as(
            "select app.person(u.id) || jsonb_build_object('bio', u.bio, 'joined_at', u.created_at, 'badges', coalesce(app.badges(u.id), '{}'), 'projects', made.projects, 'votes', made.votes), count(*) over ()
             from profiles u cross join lateral (select count(*) as projects, coalesce(sum(p.vote_count), 0)::bigint as votes from project_members m
                join projects p on p.id = m.project_id and p.state = 'published' where m.user_id = u.id and m.status = 'accepted') made
             where u.is_public and u.verification_status = 'verified' and u.suspended_at is null and (position($1 in lower(u.full_name)) > 0 or position($1 in u.handle) > 0)
             order by made.projects desc, u.full_name, u.id limit $2 offset $3",
        )
        .bind(&q)
        .bind(PER_PAGE)
        .bind((page - 1) * PER_PAGE)
        .fetch_all(&mut *tx)
        .await?;
        let (people, total) = split_total::<FoundPerson>(rows);
        Ok(page_of(people, total, page, PER_PAGE))
    };
    state.cache.json(format!("people:{page}:{q}"), &headers, load).await
}

/// Finds registered people to invite. Verified members only, so names cannot be harvested anonymously.
#[utoipa::path(get, path = "/v1/users", tag = "profiles", params(ListQuery), security(("bearer" = [])), responses((status = 200, body = Data<Vec<Person>>), (status = 403, body = ErrorResponse)))]
pub async fn find_users(State(state): State<AppState>, viewer: Viewer, Query(q): Query<ListQuery>) -> Result<Response> {
    let id = viewer.participant()?;
    let q = q.q.unwrap_or_default().trim().to_lowercase();
    if q.chars().count() < 2 {
        return Ok(ok(Vec::<Person>::new()));
    }
    let mut tx = state.db.begin(Some(id)).await?;
    let people = json_all!(
        tx,
        Person,
        "select app.person(id) from profiles where id <> $2 and suspended_at is null and verification_status = 'verified' and position($1 in lower(full_name)) > 0 order by full_name, id limit 8",
        &q,
        id
    )?;
    Ok(ok(people))
}

#[utoipa::path(post, path = "/v1/projects/{id}/views", tag = "projects", params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn record_view(
    State(state): State<AppState>,
    viewer: Option<Viewer>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    use hmac::{Hmac, Mac};
    let agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let subject = viewer.as_ref().map_or_else(|| format!("{ip}|{agent}"), |v| v.id.to_string());
    let mut mac = Hmac::<Sha256>::new_from_slice(state.config.view_hash_secret.as_bytes()).map_err(AppError::internal)?;
    mac.update(subject.as_bytes());
    let key: String = mac.finalize().into_bytes()[..16].iter().map(|b| format!("{b:02x}")).collect();
    let mut tx = state.db.begin(viewer.map(|v| v.id)).await?;
    exec!(tx, "select app.record_view($1, $2)", id, key)?;
    tx.commit().await?;
    Ok(done())
}

pub async fn not_found() -> Response {
    AppError::not_found("There is nothing at this address.").into_response()
}

pub async fn openapi(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    state.cache.json("openapi".into(), &headers, async { Ok(crate::routes::openapi()) }).await
}
