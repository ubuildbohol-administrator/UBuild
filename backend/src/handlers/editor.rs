//! Creating, editing and submitting projects.
use axum::{
    body::Bytes,
    extract::{Multipart, State},
    http::StatusCode,
    response::Response,
};
use uuid::Uuid;

use super::{Body, Path, created, done, ok};
use crate::{
    auth::Viewer,
    db::Tx,
    errors::{AppError, ErrorResponse, Result},
    exec, json_opt,
    models::*,
    services::{images, markdown, supabase},
    state::AppState,
    validation::{self, Checker},
};

const DEV_STATUSES: [&str; 5] = ["concept", "in_development", "prototype", "completed", "deployed"];

fn missing() -> AppError {
    AppError::rule(StatusCode::NOT_FOUND, "project_not_found")
}

/// The newest version for members and staff. RLS hides the row from everyone else.
pub async fn load_editor(tx: &mut Tx, id: Uuid, viewer: Uuid) -> Result<ProjectEditor> {
    json_opt!(
        *tx,
        ProjectEditor,
        "select jsonb_build_object('id', p.id, 'slug', p.slug, 'state', p.state, 'published', p.published_version_id is not null, 'is_owner', p.owner_id = $2, 'can_edit', app.can_edit(p.id), 'owner', app.person(p.owner_id),
           'version', to_jsonb(v) || jsonb_build_object('logo', right(v.logo_path, 36),
              'images', coalesce((select jsonb_agg(to_jsonb(i) order by i.position) from project_images i where i.version_id = v.id), '[]'),
              'tags', coalesce((select jsonb_agg(jsonb_build_object('name', t.name, 'slug', t.slug) order by t.name) from project_tags pt join tags t on t.id = pt.tag_id where pt.version_id = v.id), '[]')),
           'members', coalesce((select jsonb_agg(jsonb_build_object('id', m.id, 'person', app.person(m.user_id), 'role_title', m.role_title, 'status', m.status, 'can_edit', m.can_edit)
              order by m.user_id = p.owner_id desc, m.created_at) from project_members m where m.project_id = p.id and m.status in ('accepted', 'invited')), '[]'))
         from projects p join lateral (select * from project_versions x where x.project_id = p.id order by x.version_no desc limit 1) v on true
         where p.id = $1 and (app.is_member(p.id, $2) or app.is_staff())",
        id,
        viewer
    )?
    .ok_or_else(missing)
}

#[utoipa::path(post, path = "/v1/projects", tag = "editor", security(("bearer" = [])), request_body = NewProject, responses((status = 201, body = Data<Created>), (status = 422, body = ErrorResponse)))]
pub async fn create(State(state): State<AppState>, viewer: Viewer, Body(input): Body<NewProject>) -> Result<Response> {
    let title = validation::line(&input.title);
    let mut c = Checker::default();
    c.length(&title, 3, 100, "title");
    c.finish()?;
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    let id = sqlx::query_scalar("select app.create_project($1)").bind(title).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(created(Created { id }))
}

#[utoipa::path(get, path = "/v1/projects/{id}/draft", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<ProjectEditor>), (status = 404, body = ErrorResponse)))]
pub async fn get(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    Ok(ok(load_editor(&mut tx, id, viewer.id).await?))
}

/// The newest version as visitors would see it, for authors and reviewers.
#[utoipa::path(get, path = "/v1/projects/{id}/preview", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<Preview>), (status = 404, body = ErrorResponse)))]
pub async fn preview(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.id)).await?;
    let editor = load_editor(&mut tx, id, viewer.id).await?;
    let description_html = markdown::render(&editor.version.description_md);
    Ok(ok(Preview { editor, description_html }))
}

/// Opens an editable version: reopens a rejected one, or copies the published one.
#[utoipa::path(post, path = "/v1/projects/{id}/revision", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 200, body = Data<ProjectEditor>), (status = 409, body = ErrorResponse)))]
pub async fn revise(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.open_draft($1)", id)?;
    let editor = load_editor(&mut tx, id, viewer.id).await?;
    tx.commit().await?;
    Ok(ok(editor))
}

#[utoipa::path(put, path = "/v1/projects/{id}/draft", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = DraftInput,
    responses((status = 200, body = Data<ProjectEditor>), (status = 409, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn save(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, Body(input): Body<DraftInput>) -> Result<Response> {
    let mut c = Checker::default();
    let title = validation::line(&input.title);
    let short = validation::line(&input.short_description);
    let description = validation::text(&input.description_md);
    c.length(&title, 3, 100, "title");
    c.length(&short, 0, 160, "short_description");
    c.length(&description, 0, 20_000, "description_md");
    let dev_status = validation::optional(input.dev_status);
    c.check(dev_status.as_deref().is_none_or(|s| DEV_STATUSES.contains(&s)), "dev_status", "Choose a status from the list.");
    c.check(matches!(input.project_type.as_str(), "individual" | "team"), "project_type", "Choose Individual or Team.");
    let year = validation::optional(input.academic_year);
    let year_ok = year.as_deref().is_none_or(|y| {
        y.split_once('-').is_some_and(|(a, b)| {
            a.len() == 4 && matches!((a.parse::<u16>(), b.parse::<u16>()), (Ok(a), Ok(b)) if (1990..2100).contains(&a) && b == a + 1)
        })
    });
    c.check(year_ok, "academic_year", "Use the format 2026-2027.");
    c.check(
        !matches!((input.started_on, input.completed_on), (Some(a), Some(b)) if b < a),
        "completed_on",
        "The completion date is before the start date.",
    );
    let mut links = [
        (input.website_url, "website_url"),
        (input.github_url, "github_url"),
        (input.docs_url, "docs_url"),
        (input.download_url, "download_url"),
        (input.other_url, "other_url"),
    ]
    .map(|(value, field)| validation::optional(value).and_then(|v| c.parse(validation::link(&v), field)))
    .into_iter();
    let mut link = || links.next().flatten();
    let youtube = validation::optional(input.youtube_url).and_then(|v| c.parse(validation::youtube_id(&v), "youtube_url"));
    let tags: Vec<String> = input.tags.iter().map(|t| validation::line(t)).filter(|t| !t.is_empty()).collect();
    c.check(tags.len() <= 8, "tags", "Use at most eight tags.");
    c.check(
        tags.iter().all(|t| t.chars().count() <= 40 && t.contains(char::is_alphanumeric)),
        "tags",
        "Tags can be up to 40 characters and need a letter or number.",
    );
    c.finish()?;

    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    let known: (bool, bool) = sqlx::query_as("select exists (select from departments where id = $1 and is_active), $2::uuid is null or exists (select from categories where id = $2 and is_active)")
        .bind(input.primary_department_id)
        .bind(input.category_id)
        .fetch_one(&mut *tx)
        .await?;
    let mut c = Checker::default();
    c.check(known.0, "primary_department_id", "Choose a department from the list.");
    c.check(known.1, "category_id", "Choose a category from the list.");
    c.finish()?;
    exec!(
        tx,
        "update project_versions set title = $2, short_description = $3, description_md = $4, primary_department_id = $5, category_id = $6, dev_status = $7, project_type = $8, started_on = $9,
           completed_on = $10, academic_year = $11, website_url = $12, github_url = $13, docs_url = $14, download_url = $15, other_url = $16, youtube_id = $17 where id = $1",
        version,
        title,
        short,
        description,
        input.primary_department_id,
        input.category_id,
        dev_status,
        input.project_type,
        input.started_on,
        input.completed_on,
        year,
        link(),
        link(),
        link(),
        link(),
        link(),
        youtube
    )?;
    exec!(tx, "select app.set_tags($1, $2)", version, tags)?;
    let editor = load_editor(&mut tx, id, viewer.id).await?;
    tx.commit().await?;
    Ok(ok(editor))
}

#[utoipa::path(post, path = "/v1/projects/{id}/submission", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 403, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn submit(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    exec!(tx, "select app.submit_project($1)", id)?;
    tx.commit().await?;
    // The main administrator's project is online now.
    state.cache.clear();
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/projects/{id}/submission", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 409, body = ErrorResponse)))]
pub async fn withdraw(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.withdraw_submission($1)", id)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(put, path = "/v1/projects/{id}/archive", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = Archive, responses((status = 204), (status = 403, body = ErrorResponse)))]
pub async fn archive(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, Body(input): Body<Archive>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.set_archived($1, $2)", id, input.archived)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// Only projects that were never published can be deleted.
#[utoipa::path(delete, path = "/v1/projects/{id}/draft", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 409, body = ErrorResponse)))]
pub async fn delete(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.delete_draft($1)", id)?;
    tx.commit().await?;
    Ok(done())
}

/// Reads the `file` part of a multipart form, refusing to buffer more than an image may weigh.
pub async fn read_file(mut form: Multipart) -> Result<Bytes> {
    let bad = |_| AppError::new(StatusCode::BAD_REQUEST, "invalid_upload", "The upload was interrupted. Please try again.");
    while let Some(mut field) = form.next_field().await.map_err(bad)? {
        if field.name() != Some("file") {
            continue;
        }
        let mut data = Vec::new();
        while let Some(chunk) = field.chunk().await.map_err(bad)? {
            if data.len() + chunk.len() > images::MAX_BYTES {
                return Err(AppError::new(StatusCode::PAYLOAD_TOO_LARGE, "image_too_large", "Images can be up to 5 MB each."));
            }
            data.extend_from_slice(&chunk);
        }
        return Ok(data.into());
    }
    Err(AppError::new(StatusCode::BAD_REQUEST, "invalid_upload", "Choose an image to upload."))
}

/// Validates, converts and stores an image, and returns its storage folder and size.
pub async fn store_image(state: &AppState, folder: String, bytes: Bytes) -> Result<(String, i32, i32)> {
    let slot = state.image_slots.acquire().await.map_err(AppError::internal)?;
    let image = tokio::task::spawn_blocking(move || images::process(&bytes)).await.map_err(AppError::internal)??;
    drop(slot);
    let path = format!("{folder}/{}", Uuid::new_v4());
    for (name, bytes) in image.variants {
        supabase::upload(state, &format!("{path}/{name}.webp"), bytes).await?;
    }
    Ok((path, image.width, image.height))
}

/// Marks files for the cleanup job when the database refused the row that would have owned them.
pub async fn discard(state: &AppState, path: &str) {
    let paths: Vec<String> = images::VARIANTS.iter().map(|(name, ..)| format!("{path}/{name}.webp")).collect();
    if let Err(error) = supabase::remove(state, &paths).await {
        tracing::warn!(path, code = %error.code, "orphaned image files left in storage");
    }
}

/// Uploads a new logo to the draft, or removes it.
async fn set_logo(state: &AppState, user: Uuid, id: Uuid, path: Option<&str>) -> Result<()> {
    let mut tx = state.db.begin(Some(user)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    exec!(tx, "update project_versions set logo_path = $2 where id = $1", version, path)?;
    tx.commit().await?;
    Ok(())
}

#[utoipa::path(put, path = "/v1/projects/{id}/logo", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)),
    request_body(content_type = "multipart/form-data"), responses((status = 200, body = Data<Created>, description = "The logo's new address"), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn put_logo(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, form: Multipart) -> Result<Response> {
    let user = viewer.active()?;
    // Check permission before doing any work on the file.
    let mut tx = state.db.begin(Some(user)).await?;
    exec!(tx, "select app.open_draft($1)", id)?;
    tx.commit().await?;
    let (path, ..) = store_image(&state, "logos".into(), read_file(form).await?).await?;
    if let Err(error) = set_logo(&state, user, id, Some(&path)).await {
        discard(&state, &path).await;
        return Err(error);
    }
    Ok(ok(Created { id: stored_id(&path)? }))
}

#[utoipa::path(delete, path = "/v1/projects/{id}/logo", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn delete_logo(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    set_logo(&state, viewer.active()?, id, None).await?;
    Ok(done())
}

/// The last part of a storage path made by `store_image`, which is the picture's public id.
pub fn stored_id(path: &str) -> Result<Uuid> {
    path.rsplit('/').next().unwrap_or_default().parse().map_err(AppError::internal)
}

#[utoipa::path(post, path = "/v1/projects/{id}/images", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)),
    request_body(content_type = "multipart/form-data", description = "One `file` part: JPEG, PNG or WebP up to 5 MB"),
    responses((status = 201, body = Data<Image>), (status = 409, body = ErrorResponse), (status = 413, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn add_image(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, form: Multipart) -> Result<Response> {
    let user = viewer.active()?;
    // Check permission and room before doing any work on the file.
    let mut tx = state.db.begin(Some(user)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    let count: i64 =
        sqlx::query_scalar("select count(*) from project_images where version_id = $1").bind(version).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    if count >= 5 {
        return Err(AppError::rule(StatusCode::CONFLICT, "too_many_images"));
    }
    let (path, width, height) = store_image(&state, format!("projects/{id}"), read_file(form).await?).await?;
    let insert = async {
        let mut tx = state.db.begin(Some(user)).await?;
        let image = json_opt!(
            tx,
            Image,
            "insert into project_images as i (version_id, storage_path, width, height, position, is_cover)
             select $1, $2, $3, $4, coalesce(max(position) + 1, 0), count(*) = 0 from project_images where version_id = $1 returning to_jsonb(i)",
            version,
            &path,
            width,
            height
        )?;
        tx.commit().await?;
        image.ok_or_else(missing)
    };
    match insert.await {
        Ok(image) => Ok(created(image)),
        Err(error) => {
            discard(&state, &path).await;
            Err(error)
        }
    }
}

#[utoipa::path(put, path = "/v1/projects/{id}/images/{image}/file", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path), ("image" = Uuid, Path)),
    request_body(content_type = "multipart/form-data"), responses((status = 200, body = Data<Image>), (status = 404, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
pub async fn replace_image(
    State(state): State<AppState>,
    viewer: Viewer,
    Path((id, image)): Path<(Uuid, Uuid)>,
    form: Multipart,
) -> Result<Response> {
    let user = viewer.active()?;
    let mut tx = state.db.begin(Some(user)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    exec!(tx, "select 1 from project_images where id = $1 and version_id = $2", image, version)?
        .rows_affected()
        .checked_sub(1)
        .ok_or_else(missing)?;
    tx.commit().await?;
    let (path, width, height) = store_image(&state, format!("projects/{id}"), read_file(form).await?).await?;
    // A new row gives the picture a new address, so no cache can keep showing the old one.
    let swap = async {
        let mut tx = state.db.begin(Some(user)).await?;
        let old: Option<(Option<String>, Option<String>, i32, bool)> =
            sqlx::query_as("delete from project_images where id = $1 and version_id = $2 returning caption, alt_text, position, is_cover")
                .bind(image)
                .bind(version)
                .fetch_optional(&mut *tx)
                .await?;
        let (caption, alt_text, position, is_cover) = old.ok_or_else(missing)?;
        let row = json_opt!(
            tx,
            Image,
            "insert into project_images as i (version_id, storage_path, width, height, caption, alt_text, position, is_cover)
             values ($1, $2, $3, $4, $5, $6, $7, $8) returning to_jsonb(i)",
            version,
            &path,
            width,
            height,
            caption,
            alt_text,
            position,
            is_cover
        )?;
        tx.commit().await?;
        row.ok_or_else(missing)
    };
    match swap.await {
        Ok(image) => Ok(ok(image)),
        Err(error) => {
            discard(&state, &path).await;
            Err(error)
        }
    }
}

/// Saves order, captions, alternative text and the cover choice in one go.
#[utoipa::path(put, path = "/v1/projects/{id}/images", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = Vec<ImageMeta>, responses((status = 204), (status = 422, body = ErrorResponse)))]
pub async fn arrange_images(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<Vec<ImageMeta>>,
) -> Result<Response> {
    let mut c = Checker::default();
    c.check(input.len() <= 5, "images", "A project can have at most five images.");
    c.check(input.iter().filter(|i| i.is_cover).count() <= 1, "images", "Choose one cover image.");
    c.check(
        input.iter().all(|i| i.caption.as_ref().is_none_or(|t| t.chars().count() <= 200)),
        "caption",
        "Captions can be up to 200 characters.",
    );
    c.check(
        input.iter().all(|i| i.alt_text.as_ref().is_none_or(|t| t.chars().count() <= 300)),
        "alt_text",
        "Alternative text can be up to 300 characters.",
    );
    c.finish()?;
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    exec!(tx, "update project_images set is_cover = false where version_id = $1 and is_cover", version)?;
    for (position, image) in input.into_iter().enumerate() {
        exec!(
            tx,
            "update project_images set position = $3, caption = $4, alt_text = $5, is_cover = $6 where id = $1 and version_id = $2",
            image.id,
            version,
            position as i32,
            validation::optional(image.caption),
            validation::optional(image.alt_text),
            image.is_cover
        )?;
    }
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(delete, path = "/v1/projects/{id}/images/{image}", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path), ("image" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn remove_image(State(state): State<AppState>, viewer: Viewer, Path((id, image)): Path<(Uuid, Uuid)>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    let version: Uuid = sqlx::query_scalar("select app.open_draft($1)").bind(id).fetch_one(&mut *tx).await?;
    if exec!(tx, "delete from project_images where id = $1 and version_id = $2", image, version)?.rows_affected() == 0 {
        return Err(missing());
    }
    exec!(
        tx,
        "update project_images set is_cover = true where id = (select id from project_images where version_id = $1 order by position limit 1)
         and not exists (select from project_images where version_id = $1 and is_cover)",
        version
    )?;
    tx.commit().await?;
    Ok(done())
}

fn check_role(role: &str) -> Result<String> {
    let role = validation::line(role);
    let mut c = Checker::default();
    c.length(&role, 2, 60, "role_title");
    c.finish().map(|()| role)
}

#[utoipa::path(post, path = "/v1/projects/{id}/members", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = Invite, responses((status = 204), (status = 403, body = ErrorResponse), (status = 409, body = ErrorResponse)))]
pub async fn invite(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>, Body(input): Body<Invite>) -> Result<Response> {
    let role = check_role(&input.role_title)?;
    let mut tx = state.db.begin(Some(viewer.participant()?)).await?;
    exec!(tx, "select app.invite_member($1, $2, $3, $4)", id, input.handle, role, input.can_edit)?;
    tx.commit().await?;
    Ok(done())
}

#[utoipa::path(put, path = "/v1/members/{id}", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = MemberInput, responses((status = 204), (status = 404, body = ErrorResponse)))]
pub async fn update_member(
    State(state): State<AppState>,
    viewer: Viewer,
    Path(id): Path<Uuid>,
    Body(input): Body<MemberInput>,
) -> Result<Response> {
    let role = check_role(&input.role_title)?;
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.update_member($1, $2, $3)", id, role, input.can_edit)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}

/// Owners remove people; everyone else can only remove themself.
#[utoipa::path(delete, path = "/v1/members/{id}", tag = "editor", security(("bearer" = [])), params(("id" = Uuid, Path)), responses((status = 204), (status = 404, body = ErrorResponse), (status = 409, body = ErrorResponse)))]
pub async fn remove_member(State(state): State<AppState>, viewer: Viewer, Path(id): Path<Uuid>) -> Result<Response> {
    let mut tx = state.db.begin(Some(viewer.active()?)).await?;
    exec!(tx, "select app.remove_member($1)", id)?;
    tx.commit().await?;
    state.cache.clear();
    Ok(done())
}
