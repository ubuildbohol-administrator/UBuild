//! Logos, the spotlight, the blog and finding people.
mod common;
use common::{app, png};
use serde_json::{Value, json};
use uuid::Uuid;

#[tokio::test]
async fn a_logo_is_reviewed_with_its_version_and_private_until_then() {
    let app = app().await;
    let (owner, stranger, moderator) = (app.verified("CPE").await, app.verified("CS").await, app.staff("moderator").await);
    let (id, slug) = app.published(owner).await;
    let path = format!("/v1/projects/{id}/logo");
    app.upload("PUT", &path, stranger, &png(300, 300)).await.expect(404, "project_not_found");
    app.upload("PUT", &path, owner, b"<svg onload=alert(1)>").await.expect(422, "invalid_image");

    let logo = app.upload("PUT", &path, owner, &png(300, 300)).await.data()["id"].as_str().unwrap().to_owned();
    let picture = format!("/v1/media/logos/{logo}");
    for viewer in [None, Some(stranger)] {
        assert_eq!(app.get(&picture, viewer).await.status, 404);
    }
    let own = app.get(&picture, owner).await;
    assert_eq!((own.status.as_u16(), own.headers["cache-control"].to_str().unwrap()), (200, "private, max-age=300"));
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["logo"], Value::Null);

    app.post(&format!("/v1/projects/{id}/submission"), owner, Value::Null).await.done();
    app.post(&format!("/v1/admin/projects/{id}/verdict"), moderator, json!({ "approve": true })).await.done();
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["logo"], json!(logo));
    assert!(app.get(&picture, None).await.headers["cache-control"].to_str().unwrap().starts_with("public"));

    // The next version starts with the same logo. Taking it out there must not remove the file of the published one.
    const GARBAGE: &str = "select count(*) from storage_garbage where storage_path = 'logos/' || $1::text";
    app.post(&format!("/v1/projects/{id}/revision"), owner, Value::Null).await.done();
    assert_eq!(app.get(&format!("/v1/projects/{id}/draft"), owner).await.data()["version"]["logo"], json!(logo));
    app.delete(&path, owner).await.done();
    assert_eq!(app.count(GARBAGE, logo.parse().unwrap()).await, 0);
    assert_eq!(app.get(&picture, None).await.status, 200);

    // A logo that never went public is cleaned up when it is replaced.
    let first = app.upload("PUT", &path, owner, &png(300, 300)).await.data()["id"].as_str().unwrap().to_owned();
    app.upload("PUT", &path, owner, &png(320, 320)).await.done();
    assert_eq!(app.count(GARBAGE, first.parse().unwrap()).await, 1);
}

#[tokio::test]
async fn only_administrators_choose_the_spotlight_and_owners_must_stay_verified() {
    let app = app().await;
    let (owner, admin, moderator) = (app.verified("CPE").await, app.staff("administrator").await, app.staff("moderator").await);
    let ((one, one_slug), (two, two_slug)) = (app.published(owner).await, app.published(owner).await);
    let draft = app.draft(owner, "Not published yet").await;
    let pick = async |who: Uuid, id: Uuid, on: bool| app.put("/v1/admin/featured", who, json!({ "project_id": id, "featured": on })).await;
    pick(owner, one, true).await.expect(403, "forbidden");
    pick(moderator, one, true).await.expect(403, "forbidden");
    pick(admin, draft, true).await.expect(404, "project_not_found");
    pick(admin, one, true).await.done();
    pick(admin, one, true).await.done(); // twice is fine
    pick(admin, two, true).await.done();

    let mine = async || {
        app.state.cache.clear();
        let all = app.get("/v1/spotlight", None).await.data();
        let slugs = all.as_array().unwrap().iter().map(|p| p["slug"].as_str().unwrap().to_owned());
        slugs.filter(|s| *s == one_slug || *s == two_slug).collect::<Vec<_>>()
    };
    assert_eq!(mine().await, [two_slug.clone(), one_slug.clone()], "newest pick first");
    pick(admin, two, false).await.done();
    assert_eq!(mine().await, std::slice::from_ref(&one_slug));
    sqlx::query("update profiles set verification_status = 'rejected' where id = $1").bind(owner).execute(&app.admin).await.unwrap();
    assert!(mine().await.is_empty());
    pick(admin, two, true).await.expect(409, "owner_not_verified");
}

#[tokio::test]
async fn administrators_write_the_blog_and_visitors_see_only_what_is_published() {
    let app = app().await;
    let (admin, moderator, member) = (app.staff("administrator").await, app.staff("moderator").await, app.verified("CS").await);
    let title = format!("Lessons {}", Uuid::new_v4().simple());
    for who in [moderator, member] {
        app.post("/v1/admin/posts", who, json!({ "title": title })).await.expect(403, "forbidden");
        app.get("/v1/admin/posts", who).await.expect(403, "forbidden");
    }
    let id = app.post("/v1/admin/posts", admin, json!({ "title": title })).await.data()["id"].as_str().unwrap().to_owned();
    let path = format!("/v1/admin/posts/{id}");
    let slug = app.get(&path, admin).await.data()["slug"].as_str().unwrap().to_owned();
    let public = format!("/v1/posts/{slug}");
    let body =
        |published: bool, text: &str| json!({ "title": title, "excerpt": "What we learned.", "body_md": text, "published": published });

    app.put(&path, admin, body(false, "")).await.done();
    app.get(&public, None).await.expect(404, "post_not_found");
    app.put(&path, admin, body(true, "")).await.expect(422, "validation_failed");
    app.put(&path, member, body(true, "x")).await.expect(403, "forbidden");
    let cover = app.upload("PUT", &format!("{path}/cover"), admin, &png(1200, 630)).await.data()["id"].as_str().unwrap().to_owned();
    let picture = format!("/v1/media/posts/{cover}/card");
    assert_eq!(app.get(&picture, None).await.status, 404);

    app.put(&path, admin, body(true, "Start <script>small</script> with **one** problem.")).await.done();
    let post = app.get(&public, None).await.data();
    assert_eq!(post["body_html"], "<p>Start &lt;script&gt;small&lt;/script&gt; with <strong>one</strong> problem.</p>\n");
    assert_eq!((post["minutes"].as_i64(), post["cover"].as_str()), (Some(1), Some(cover.as_str())));
    assert_eq!(app.get(&picture, None).await.status, 200);
    assert!(app.get("/v1/posts", None).await.data().as_array().unwrap().iter().any(|p| p["slug"] == json!(slug)));

    // The address people already shared survives a new title.
    app.put(&path, admin, json!({ "title": "Another title", "excerpt": "x", "body_md": "y", "published": true })).await.done();
    assert_eq!(app.get(&public, None).await.data()["title"], "Another title");
    app.delete(&path, moderator).await.expect(403, "forbidden");
    app.delete(&path, admin).await.done();
    app.get(&public, None).await.expect(404, "post_not_found");
    assert_eq!(
        app.count("select count(*) from storage_garbage where storage_path = 'posts/' || $1::text", cover.parse().unwrap()).await,
        1
    );
    assert_eq!(
        app.count("select count(*) from audit_logs where target_id = $1::text and action = 'post.published'", id.parse().unwrap()).await,
        1
    );
}

#[tokio::test]
async fn people_are_found_by_name_unless_private_unverified_or_suspended() {
    let app = app().await;
    let name = format!("Zed{}", &Uuid::new_v4().simple().to_string()[..10]);
    let (shown, private, suspended, pending) =
        (app.verified("CPE").await, app.verified("CPE").await, app.verified("CPE").await, app.newcomer("CPE").await);
    sqlx::query(
        "update profiles set surname = $1, is_public = id <> $2, suspended_at = case when id = $3 then now() end where id = any($4)",
    )
    .bind(&name)
    .bind(private)
    .bind(suspended)
    .bind([shown, private, suspended, pending])
    .execute(&app.admin)
    .await
    .unwrap();
    app.published(shown).await;
    let reply = app.get(&format!("/v1/people?q={}", name.to_uppercase()), None).await;
    let found = reply.data();
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!((found[0]["id"].clone(), found[0]["projects"].as_i64()), (json!(shown), Some(1)));
    for secret in ["phone", "student_id", "birthdate", "email"] {
        assert!(found[0].get(secret).is_none());
    }
    for nothing in ["", "z", "%25%25"] {
        assert_eq!(app.get(&format!("/v1/people?q={nothing}"), None).await.json()["meta"]["total"], 0);
    }
}

#[tokio::test]
async fn usernames_can_be_changed_but_not_shared_or_faked() {
    let app = app().await;
    let (me, other) = (app.verified("CPE").await, app.verified("CPE").await);
    let taken = app.get("/v1/me/profile", other).await.data()["handle"].clone();
    let old = app.get("/v1/me/profile", me).await.data()["handle"].as_str().unwrap().to_owned();
    let new = format!("zed-{}", &Uuid::new_v4().simple().to_string()[..10]);
    let profile = |handle: Value| json!({ "handle": handle, "bio": "", "is_public": true, "show_achievements": true });
    app.put("/v1/me/profile", me, profile(json!(format!(" @{} ", new.to_uppercase())))).await.done();
    assert_eq!(app.get(&format!("/v1/users/{new}"), None).await.data()["id"], json!(me));
    app.get(&format!("/v1/users/{old}"), None).await.expect(404, "user_not_found");
    for bad in [taken, json!("ab"), json!("two--hyphens"), json!("juan dela cruz"), json!("ub-admin"), json!("theubuildteam")] {
        let reply = app.put("/v1/me/profile", me, profile(bad)).await;
        assert!(reply.json()["error"]["fields"]["handle"].is_string(), "{}", reply.json());
    }
    // Saving the rest of the profile, with the same username or none, keeps it.
    app.put("/v1/me/profile", me, profile(json!(new))).await.done();
    app.put("/v1/me/profile", me, profile(Value::Null)).await.done();
    assert_eq!(app.get("/v1/me/profile", me).await.data()["handle"], json!(new));
}

#[tokio::test]
async fn badges_come_from_activity_and_only_administrators_name_a_founder() {
    let app = app().await;
    let (person, admin) = (app.verified("CPE").await, app.staff("administrator").await);
    app.published(person).await;
    let handle = app.get("/v1/me/profile", person).await.data()["handle"].as_str().unwrap().to_owned();
    let path = format!("/v1/admin/users/{person}/founder");
    app.put(&path, person, json!({ "founder": true })).await.expect(403, "forbidden");
    app.put(&path, admin, json!({ "founder": true })).await.done();
    let badges = app.get(&format!("/v1/users/{handle}"), None).await.data()["badges"].clone();
    assert_eq!((&badges[0], badges.as_array().unwrap().contains(&json!("creator"))), (&json!("founder"), true));

    // Administrator follows the role, and a title replaces Student or Alumni in public only.
    sqlx::query("update profiles set title = 'CEO of UBuild' where id = $1").bind(admin).execute(&app.admin).await.unwrap();
    let handle = app.get("/v1/me/profile", admin).await.data()["handle"].as_str().unwrap().to_owned();
    let boss = app.get(&format!("/v1/users/{handle}"), None).await.data();
    assert_eq!((&boss["badges"][0], &boss["affiliation"]), (&json!("admin"), &json!("CEO of UBuild")));
    assert_eq!(app.get("/v1/me/identity", admin).await.data()["affiliation"], "student");

    // The rankings compare everybody, so try them in a transaction that is thrown away.
    let mut tx = app.admin.begin().await.unwrap();
    let busy = app.verified("CPE").await;
    let mut has: Vec<Vec<String>> = Vec::new();
    for change in [
        "select $1::uuid",
        "insert into reviews (project_id, reviewer_id, rating, body) select id, $1, 5, 'Clear and useful.' from projects where state = 'published'",
        "insert into project_members (project_id, user_id, role_title, status) select id, $1, 'Helper', 'accepted' from projects where state = 'published'",
        "update profiles set is_public = false where id = $1",
    ] {
        sqlx::query("set local session_replication_role = replica").execute(&mut *tx).await.unwrap();
        sqlx::query(change).bind(busy).execute(&mut *tx).await.unwrap();
        has.push(sqlx::query_scalar("select coalesce(app.badges($1), '{}')").bind(busy).fetch_one(&mut *tx).await.unwrap());
    }
    tx.rollback().await.unwrap();
    let got = |step: usize, badge: &str| has[step].iter().any(|b| b == badge);
    assert!(!got(0, "creator") && !got(0, "top_fan") && !got(0, "top_contributor"));
    assert!(got(1, "top_fan") && !got(1, "creator"));
    // Reviewing projects of one's own does not make a fan.
    assert!(got(2, "top_contributor") && got(2, "creator") && !got(2, "top_fan"));
    assert!(has[3].is_empty());
}

#[tokio::test]
async fn social_accounts_take_a_username_or_a_link_and_follow_privacy() {
    let app = app().await;
    let me = app.verified("CPE").await;
    let mut profile = app.get("/v1/me/profile", me).await.data();
    let path = format!("/v1/users/{}", profile["handle"].as_str().unwrap());
    profile["tiktok_url"] = json!("@juan");
    profile["facebook_url"] = json!("https://www.facebook.com/profile.php?id=100");
    app.put("/v1/me/profile", me, profile.clone()).await.done();
    let shown = app.get(&path, None).await.data();
    assert_eq!(shown["tiktok_url"], "https://tiktok.com/@juan");
    assert_eq!(shown["facebook_url"], "https://www.facebook.com/profile.php?id=100");
    profile["instagram_url"] = json!("https://example.com/juan");
    let refused = app.put("/v1/me/profile", me, profile.clone()).await.json();
    assert!(refused["error"]["fields"]["instagram_url"].is_string());
    profile["instagram_url"] = Value::Null;
    profile["is_public"] = json!(false);
    app.put("/v1/me/profile", me, profile).await.done();
    assert!(app.get(&path, None).await.data()["tiktok_url"].is_null());
}
