//! Drafts, images, review workflow, teams and search.
mod common;
use axum::http::header;
use common::{app, png};
use serde_json::{Value, json};
use uuid::Uuid;

#[tokio::test]
async fn a_project_goes_from_draft_to_published_and_back_through_review() {
    let app = app().await;
    let (owner, stranger, moderator) = (app.verified("CPE").await, app.verified("CS").await, app.staff("moderator").await);
    let id = app.draft(owner, "Solar  Dryer <x>").await;
    let p = format!("/v1/projects/{id}");
    let state = async || app.get(&format!("{p}/draft"), owner).await.data()["state"].as_str().unwrap().to_owned();

    // A draft is invisible to everyone else and cannot be interacted with.
    for viewer in [Some(stranger), None] {
        assert!([401, 404].contains(&app.get(&format!("{p}/draft"), viewer).await.status.as_u16()));
    }
    app.put(&format!("{p}/draft"), stranger, app.draft_body("Stolen", "CS").await).await.expect(404, "project_not_found");
    app.put(&format!("{p}/vote"), stranger, Value::Null).await.expect(404, "project_not_found");
    app.put(&format!("{p}/review"), stranger, json!({ "rating": 5, "body": "" })).await.expect(404, "project_not_found");
    app.post(&format!("{p}/submission"), stranger, Value::Null).await.expect(403, "owner_only");

    // Incomplete drafts save but cannot be submitted.
    let empty = app.post("/v1/projects", owner, json!({ "title": "Barely started" })).await.data()["id"].as_str().unwrap().to_owned();
    app.post(&format!("/v1/projects/{empty}/submission"), owner, Value::Null).await.expect(422, "incomplete_project");

    app.post(&format!("{p}/submission"), owner, Value::Null).await.done();
    assert_eq!(state().await, "pending_review");
    app.put(&format!("{p}/draft"), owner, app.draft_body("Changed", "CPE").await).await.expect(409, "under_review");
    let verdict = format!("/v1/admin/projects/{id}/verdict");
    app.post(&verdict, moderator, json!({ "approve": false, "note": " " })).await.expect(422, "reason_required");
    app.post(&verdict, moderator, json!({ "approve": false, "note": "Add your sources." })).await.done();
    assert_eq!(state().await, "rejected");
    let notes = app.get("/v1/me/notifications", owner).await.data();
    assert_eq!(notes[0]["kind"], "project_rejected");
    assert_eq!(notes[0]["icon"]["department"]["abbr"], "CPE", "a private project shows its picture to its own team");
    let mine = app.get("/v1/me/projects", owner).await.data();
    let row = mine.as_array().unwrap().iter().find(|r| r["id"] == json!(id)).unwrap();
    assert_eq!(row["rejection_reason"], "Add your sources.");

    // Fix, resubmit, approve.
    app.put(&format!("{p}/draft"), owner, app.draft_body("Solar Dryer <x>", "CPE").await).await.done();
    app.post(&format!("{p}/submission"), owner, Value::Null).await.done();
    // The team hears about it once, however often it was sent; the owner does not.
    let told = "select count(*) from notifications where kind = 'submission' and project_id = $1 and user_id = ";
    let to = |who: Uuid| sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!("{told}'{who}'"))).bind(id);
    assert_eq!(to(moderator).fetch_one(&app.admin).await.unwrap(), 1);
    assert_eq!(to(owner).fetch_one(&app.admin).await.unwrap(), 0);
    app.post(&verdict, moderator, json!({ "approve": true })).await.done();
    app.post(&verdict, moderator, json!({ "approve": true })).await.expect(409, "not_under_review");
    let slug = app.get(&format!("{p}/draft"), owner).await.data()["slug"].as_str().unwrap().to_owned();
    assert!(slug.starts_with("solar-dryer-x"));
    let public = app.get(&format!("/v1/projects/{slug}"), None).await.data();
    assert_eq!(
        (public["title"].as_str(), public["description_html"].as_str()),
        (Some("Solar Dryer <x>"), Some("<p>Some <strong>words</strong> about it.</p>\n"))
    );

    // Changing a published project leaves the public version alone until a moderator approves.
    app.put(&format!("{p}/draft"), owner, app.draft_body("Solar Dryer 2", "CPE").await).await.done();
    app.post(&format!("{p}/submission"), owner, Value::Null).await.done();
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["title"], "Solar Dryer <x>");
    app.post(&verdict, moderator, json!({ "approve": true })).await.done();
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["title"], "Solar Dryer 2", "same address, new content");

    // Archiving hides it; published projects cannot be deleted; a moderator's archive stays.
    app.delete(&format!("{p}/draft"), owner).await.expect(409, "already_published");
    app.put(&format!("{p}/archive"), owner, json!({ "archived": true })).await.done();
    app.get(&format!("/v1/projects/{slug}"), None).await.expect(404, "project_not_found");
    app.put(&format!("{p}/archive"), owner, json!({ "archived": false })).await.done();
    app.get(&format!("/v1/projects/{slug}"), None).await.done();
    app.put(&format!("{p}/archive"), moderator, json!({ "archived": true })).await.done();
    app.put(&format!("{p}/archive"), owner, json!({ "archived": false })).await.expect(403, "archived_by_moderator");
}

#[tokio::test]
async fn moderators_cannot_approve_their_own_project() {
    let app = app().await;
    let moderator = app.staff("moderator").await;
    let id = app.draft(moderator, "My own work").await;
    app.post(&format!("/v1/projects/{id}/submission"), moderator, Value::Null).await.done();
    app.post(&format!("/v1/admin/projects/{id}/verdict"), moderator, json!({ "approve": true })).await.expect(403, "own_project");
}

#[tokio::test]
async fn draft_input_is_validated() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let id = app.draft(owner, "Validation").await;
    let path = format!("/v1/projects/{id}/draft");
    let good = app.draft_body("Validation", "CS").await;
    for (field, value) in [
        ("title", json!("x")),
        ("short_description", json!("x".repeat(161))),
        ("dev_status", json!("finished")),
        ("project_type", json!("solo")),
        ("academic_year", json!("2026-2028")),
        ("website_url", json!("javascript:alert(1)")),
        ("github_url", json!("ftp://example.com/x")),
        ("youtube_url", json!("https://vimeo.com/12345")),
        ("youtube_url", json!("https://youtube.com.evil.example/watch?v=dQw4w9WgXcQ")),
        ("tags", json!(["a", "b", "c", "d", "e", "f", "g", "h", "i"])),
        ("category_id", json!(Uuid::new_v4())),
        ("primary_department_id", json!(Uuid::new_v4())),
    ] {
        let mut body = good.clone();
        body[field] = value;
        let reply = app.put(&path, owner, body).await;
        reply.expect(422, "validation_failed");
        assert!(reply.json()["error"]["fields"][field].is_string(), "{field}: {}", reply.json());
    }
    let mut body = good.clone();
    body["youtube_url"] = json!("https://youtube.com/shorts/dQw4w9WgXcQ?feature=share");
    body["tags"] = json!(["Rust", "rust", " RUST ", "C++", "C#"]);
    let saved = app.put(&path, owner, body).await.data();
    assert_eq!(saved["version"]["youtube_id"], "dQw4w9WgXcQ");
    let slugs: Vec<_> = saved["version"]["tags"].as_array().unwrap().iter().map(|t| t["slug"].as_str().unwrap().to_owned()).collect();
    assert_eq!(slugs, ["c-sharp", "c-plus-plus", "rust"].map(String::from), "normalised and de-duplicated");
}

#[tokio::test]
async fn images_are_limited_checked_and_private_until_published() {
    let app = app().await;
    let (owner, stranger) = (app.verified("CPE").await, app.verified("CS").await);
    let id = app.draft(owner, &format!("Pictures {}", Uuid::new_v4().simple())).await;
    let path = format!("/v1/projects/{id}/images");
    app.upload("POST", &path, stranger, &png(400, 300)).await.expect(404, "project_not_found");
    for bad in [b"<svg onload=alert(1)>".to_vec(), b"GIF89a".to_vec(), png(400, 300)[..200].to_vec()] {
        assert_eq!(app.upload("POST", &path, owner, &bad).await.status, 422);
    }
    app.upload("POST", &path, owner, &vec![0; 5 * 1024 * 1024 + 10]).await.expect(413, "image_too_large");

    let mut ids = Vec::new();
    for _ in 0..5 {
        ids.push(app.upload("POST", &path, owner, &png(400, 300)).await.data()["id"].as_str().unwrap().to_owned());
    }
    app.upload("POST", &path, owner, &png(400, 300)).await.expect(409, "too_many_images");

    // Order, captions and cover.
    let order: Vec<Value> = ids
        .iter()
        .rev()
        .enumerate()
        .map(|(n, i)| json!({ "id": i, "caption": format!("No. {n}"), "alt_text": null, "is_cover": n == 1 }))
        .collect();
    app.put(&path, owner, json!(order)).await.done();
    let replaced = app.upload("PUT", &format!("{path}/{}/file", ids[4]), owner, &png(640, 480)).await.data();
    assert_eq!((replaced["width"].as_i64(), replaced["caption"].as_str()), (Some(640), Some("No. 0")));
    app.delete(&format!("{path}/{}", ids[3]), owner).await.done();
    let images = app.get(&format!("/v1/projects/{id}/draft"), owner).await.data()["version"]["images"].clone();
    let images = images.as_array().unwrap();
    assert_eq!(images.len(), 4);
    assert_eq!(images[0]["id"], replaced["id"], "a replacement keeps its place");
    assert_eq!(images[0]["is_cover"], true, "removing the cover promotes the first image");

    let file = format!("/v1/media/images/{}/card", replaced["id"].as_str().unwrap());
    assert_eq!(app.get(&file, None).await.status, 404);
    assert_eq!(app.get(&file, stranger).await.status, 404);
    let private = app.get(&file, owner).await;
    assert_eq!((private.status.as_u16(), private.headers[header::CACHE_CONTROL].to_str().unwrap()), (200, "private, max-age=300"));
    assert_eq!(&private.bytes[8..12], b"WEBP");

    app.post(&format!("/v1/projects/{id}/submission"), owner, Value::Null).await.done();
    app.post(&format!("/v1/admin/projects/{id}/verdict"), app.staff("moderator").await, json!({ "approve": true })).await.done();
    let public = app.get(&file, None).await;
    assert!(public.status == 200 && public.headers[header::CACHE_CONTROL].to_str().unwrap().starts_with("public"));

    // Removed files are cleaned out of storage.
    let garbage = async || {
        sqlx::query_scalar::<_, i64>("select count(*) from storage_garbage where storage_path like 'projects/' || $1 || '/%'")
            .bind(id.to_string())
            .fetch_one(&app.admin)
            .await
            .unwrap()
    };
    assert_eq!(garbage().await, 2);
    ubuild_api::jobs::maintain(&app.state).await.unwrap();
    assert_eq!(garbage().await, 0);
    assert_eq!(app.get(&file, None).await.status, 200, "files still in use survive");
}

#[tokio::test]
async fn teams_need_consent_and_bring_their_departments() {
    let app = app().await;
    let (owner, mate) = (app.verified("CPE").await, app.verified("ME").await);
    let (id, slug) = app.published(owner).await;
    let p = format!("/v1/projects/{id}");
    let handle = app.get("/v1/me", mate).await.data()["person"]["handle"].clone();
    let invite = json!({ "handle": handle, "role_title": "UI/UX Designer", "can_edit": false });
    app.post(&format!("{p}/members"), mate, invite.clone()).await.expect(403, "owner_only");
    app.post(&format!("{p}/members"), owner, invite.clone()).await.done();
    app.post(&format!("{p}/members"), owner, invite).await.expect(409, "already_member");

    let detail = async || app.get(&format!("/v1/projects/{slug}"), None).await.data();
    assert_eq!(detail().await["team"].as_array().unwrap().len(), 1, "invited people are not listed");
    let invitation = app.get("/v1/me/invitations", mate).await.data()[0]["id"].as_str().unwrap().to_owned();
    app.post(&format!("/v1/me/invitations/{invitation}"), owner, json!({ "accept": true })).await.expect(404, "invitation_not_found");

    // A vote cast before joining stops counting.
    app.put(&format!("{p}/vote"), mate, Value::Null).await.done();
    app.post(&format!("/v1/me/invitations/{invitation}"), mate, json!({ "accept": true })).await.done();
    let project = detail().await;
    assert_eq!((project["team"].as_array().unwrap().len(), project["votes"].as_i64()), (2, Some(0)));
    assert_eq!(project["department"]["abbr"], "CPE");
    assert_eq!(project["additional_departments"][0]["abbr"], "ME");
    app.put(&format!("{p}/vote"), mate, Value::Null).await.expect(403, "own_project");
    app.put(&format!("{p}/review"), mate, json!({ "rating": 5, "body": "Ten characters" })).await.expect(403, "own_project");
    app.put(&format!("{p}/draft"), mate, app.draft_body("No rights", "ME").await).await.expect(404, "project_not_found");
    assert_eq!(app.get("/v1/me/notifications", owner).await.data()[0]["kind"], "invitation_accepted");

    // The department filter finds it under both.
    for department in [&project["department"], &project["additional_departments"][0]] {
        let found = app.get(&format!("/v1/projects?department={}&sort=recent", department["slug"].as_str().unwrap()), None).await.data();
        assert!(found.as_array().unwrap().iter().any(|c| c["id"] == json!(id)));
    }
    let member = |m: &Value| m["id"].as_str().unwrap().to_owned();
    let team = app.get(&format!("{p}/draft"), owner).await.data()["members"].clone();
    app.delete(&format!("/v1/members/{}", member(&team[0])), owner).await.expect(409, "owner_cannot_leave");
    app.delete(&format!("/v1/members/{}", member(&team[1])), mate).await.done();
    assert_eq!(detail().await["additional_departments"], json!([]));
}

#[tokio::test]
async fn search_and_filters_find_only_published_work() {
    let app = app().await;
    let owner = app.verified("CPE").await;
    let word = format!("zq{}", &Uuid::new_v4().simple().to_string()[..10]);
    let hidden = app.draft(owner, &format!("Hidden {word}")).await;
    let shown = app.draft(owner, &format!("Shown {word}")).await;
    app.post(&format!("/v1/projects/{shown}/submission"), owner, Value::Null).await.done();
    app.post(&format!("/v1/admin/projects/{shown}/verdict"), app.staff("moderator").await, json!({ "approve": true })).await.done();
    let find = async |query: &str| -> Vec<Value> {
        let reply = app.get(&format!("/v1/projects?{query}"), None).await;
        reply.data().as_array().unwrap().iter().map(|c| c["id"].clone()).collect()
    };
    for query in [format!("q={word}"), format!("q={}", &word[..7]), format!("q={word}&tags=rust,testing&status=prototype&type=team")] {
        let found = find(&query).await;
        assert!(found == [json!(shown)] && !found.contains(&json!(hidden)), "{query}: {found:?}");
    }
    for query in ["tags=rust,no-such-tag", "status=concept", "type=individual", "department=nowhere", "category=nothing"] {
        assert!(find(&format!("q={word}&{query}")).await.is_empty(), "{query}");
    }
    for sort in ["trending", "votes", "rating", "recent", "oldest", "relevance", "'; drop table projects"] {
        assert_eq!(find(&format!("q={word}&sort={}", sort.replace(' ', "%20"))).await.len(), 1, "{sort}");
    }
    // Wildcards and operators are plain text.
    for query in ["q=%25%25%25", "q=%27%22%3A%2A%26%7C", "q=_______________"] {
        app.get(&format!("/v1/projects?{query}"), None).await.done();
    }
    assert!(find("q=_______________").await.is_empty());
}

#[tokio::test]
async fn related_projects_are_published_ones_only() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let ((shown, _), (hidden, _)) = (app.published(owner).await, app.published(owner).await);
    // The function reads past row level security, so it has to do this filtering itself.
    let listed = "select count(*) from app.related($1, 100000) r join projects p on p.id = r.project_id where p.state = 'published'";
    let leaked = "select count(*) from app.related($1, 100000) r join projects p on p.id = r.project_id where p.state <> 'published'";
    assert!(app.count(listed, shown).await > 0, "same department and category");
    app.put(&format!("/v1/projects/{hidden}/archive"), owner, json!({ "archived": true })).await.done();
    assert_eq!(app.count(leaked, shown).await, 0);
    assert_eq!(app.count(listed, hidden).await, 0, "nothing is related to a hidden project");
}

#[tokio::test]
async fn the_main_administrator_publishes_without_a_review() {
    let app = app().await;
    let (owner, admin, partner) = (app.owner().await, app.staff("administrator").await, app.verified("CS").await);
    let word = format!("direct{}", Uuid::new_v4().simple());
    let id = app.draft(owner, &word).await;
    let p = format!("/v1/projects/{id}");
    let handle: String = sqlx::query_scalar("select handle from profiles where id = $1").bind(partner).fetch_one(&app.admin).await.unwrap();
    app.post(&format!("{p}/members"), owner, json!({ "handle": handle, "role_title": "Firmware", "can_edit": false })).await.done();
    sqlx::query("update project_members set status = 'accepted', responded_at = now() where project_id = $1")
        .bind(id)
        .execute(&app.admin)
        .await
        .unwrap();
    app.post(&format!("{p}/submission"), owner, Value::Null).await.done();
    let slug: String =
        sqlx::query_scalar("select slug from projects where id = $1 and state = 'published'").bind(id).fetch_one(&app.admin).await.unwrap();

    // Online at once, with the team on it and nobody asked to look at it. The audit log still has it.
    let page = app.get(&format!("/v1/projects/{slug}"), None).await.data();
    assert_eq!(page["team"][0]["person"]["id"], json!(owner));
    assert_eq!(page["team"][1]["role_title"], "Firmware");
    assert_eq!(app.count("select count(*) from notifications where project_id = $1 and kind = 'submission'", id).await, 0);
    assert_eq!(app.count("select count(*) from audit_logs where action = 'project.approved' and target_id = $1::text", id).await, 1);
    let card = app.get(&format!("/v1/projects?q={word}"), None).await.data();
    assert_eq!(card[0]["team"].as_array().map(Vec::len), Some(2), "{card}");

    // A later edit goes out directly too.
    app.post(&format!("{p}/revision"), owner, Value::Null).await;
    app.put(&format!("{p}/draft"), owner, app.draft_body("Direct again", "CPE").await).await.done();
    app.post(&format!("{p}/submission"), owner, Value::Null).await.done();
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["title"], "Direct again");

    // Every other administrator still waits for someone else.
    let theirs = app.draft(admin, "Waits its turn").await;
    app.post(&format!("/v1/projects/{theirs}/submission"), admin, Value::Null).await.done();
    assert_eq!(app.count("select count(*) from projects where id = $1 and state = 'pending_review'", theirs).await, 1);
    app.post(&format!("/v1/admin/projects/{theirs}/verdict"), admin, json!({ "approve": true })).await.expect(403, "own_project");
}
