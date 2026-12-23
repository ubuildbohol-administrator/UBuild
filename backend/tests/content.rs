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
async fn senators_choose_one_project_a_week_for_the_spotlight() {
    let app = app().await;
    let (boss, admin, owner) = (app.owner().await, app.staff("administrator").await, app.verified("CPE").await);
    let ((one, _), (two, _)) = (app.published(owner).await, app.published(owner).await);
    let seat = async |who: Uuid, id: Uuid, on: bool| app.put(&format!("/v1/admin/senators/{id}"), who, json!({ "seated": on })).await;
    let vote = async |who: Uuid, id: Uuid| app.put("/v1/senate/vote", who, json!({ "project_id": id })).await;

    // Ten seats, given by the main administrator only. Seats from other runs stay as they are.
    let taken: i64 = sqlx::query_scalar("select count(*) from senators").fetch_one(&app.admin).await.unwrap();
    let mut senators = vec![];
    for _ in taken..10 {
        senators.push(app.verified("CS").await);
        seat(boss, senators[senators.len() - 1], true).await.done();
    }
    assert!(senators.len() >= 4, "too few free seats to test with");
    let (a, b, c) = (senators[0], senators[1], senators[2]);
    seat(admin, owner, true).await.expect(403, "main_admin_only");
    seat(boss, owner, true).await.expect(409, "senate_full");
    seat(boss, a, true).await.done(); // twice is fine
    let last = senators.pop().unwrap();
    seat(boss, last, false).await.done();
    seat(boss, app.newcomer("CS").await, true).await.expect(409, "senator_not_verified");
    seat(boss, owner, true).await.done();
    assert_eq!(app.get("/v1/me", a).await.data()["senator"], true);
    assert_eq!(app.count("select count(*) from notifications where user_id = $1 and kind = 'senator'", a).await, 1);

    // One vote each, never for a project of their own, and nobody sees the count while it is open.
    vote(admin, one).await.expect(403, "not_senator");
    app.get("/v1/senate", admin).await.expect(403, "not_senator");
    vote(owner, one).await.expect(403, "own_project");
    vote(a, app.draft(owner, "Not published yet").await).await.expect(404, "project_not_found");
    for (who, id) in [(a, one), (b, two), (c, one), (c, two)] {
        vote(who, id).await.done();
    }
    let senate = app.get("/v1/senate", c).await.data();
    assert_eq!(senate["choice"]["id"], json!(two), "voting again moves the vote");
    assert!(senate["voted"].as_i64().unwrap() >= 3 && senate.get("votes").is_none());

    // The week is moved far ahead, so that this test meets nobody else's votes.
    let weeks = 1000 + (Uuid::new_v4().as_u128() % 100_000) as i32;
    sqlx::query("update spotlight_votes set week_start = week_start + $1 * interval '7 days' where user_id = any($2)")
        .bind(weeks)
        .bind([a, b, c])
        .execute(&app.admin)
        .await
        .unwrap();
    let shown = async |later: i32| -> Option<(Uuid, i32)> {
        sqlx::query_as("select project_id, votes from app.spotlight(now() + $1 * interval '7 days')")
            .bind(weeks + later)
            .fetch_optional(&app.admin)
            .await
            .unwrap()
    };
    assert_ne!(shown(0).await.map(|s| s.0), Some(two), "an open vote decides nothing yet");
    assert_eq!(shown(1).await, Some((two, 2)));
    assert_eq!(shown(3).await, Some((two, 2)), "it stays until another week has a winner");
    // A tie goes to the project that got there first.
    sqlx::query("update profiles set suspended_at = now() where id = $1").bind(b).execute(&app.admin).await.unwrap();
    assert_eq!(shown(1).await, Some((one, 1)));
    sqlx::query("update profiles set verification_status = 'rejected' where id = $1").bind(owner).execute(&app.admin).await.unwrap();
    assert!(!shown(1).await.is_some_and(|s| s.0 == one || s.0 == two), "the owner is no longer verified");

    // Losing the seat takes the open vote along.
    senators.push(owner);
    for id in senators {
        seat(boss, id, false).await.done();
    }
    vote(a, one).await.expect(403, "not_senator");
    let board = app.get("/v1/spotlight", None).await.data();
    assert!(board["next_at"].is_string() && board["senators"].is_array(), "{board}");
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
async fn badges_come_from_activity_and_only_the_main_administrator_names_a_founder() {
    let app = app().await;
    let (person, admin) = (app.verified("CPE").await, app.staff("administrator").await);
    app.published(person).await;
    let handle = app.get("/v1/me/profile", person).await.data()["handle"].as_str().unwrap().to_owned();
    let path = format!("/v1/admin/users/{person}/founder");
    app.put(&path, person, json!({ "founder": true })).await.expect(403, "forbidden");
    app.put(&path, admin, json!({ "founder": true })).await.expect(403, "main_admin_only");
    app.put(&path, app.owner().await, json!({ "founder": true })).await.done();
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

#[tokio::test]
async fn the_first_twenty_are_invited_to_the_badge_and_accepting_shows_it() {
    let app = app().await;
    let (person, other) = (app.verified("CS").await, app.verified("CS").await);
    app.put("/v1/me/badge", other, Value::Null).await.expect(404, "no_badge_offer");

    // Emails are marked as sent, so a running server does not write to anybody.
    sqlx::query("insert into badge_offers (user_id, emailed_at) values ($1, now())").bind(person).execute(&app.admin).await.unwrap();
    let me = app.get("/v1/me", person).await.data();
    assert_eq!((&me["badge"], &me["person"]["verified"]), (&json!("offered"), &json!(false)));
    app.put("/v1/me/badge", person, Value::Null).await.expect(409, "badge_needs_project");
    let (project, _) = app.published(person).await;
    assert_eq!(app.get("/v1/me", person).await.data()["badge"], "ready");
    app.put("/v1/me/badge", person, Value::Null).await.done();
    app.put("/v1/me/badge", person, Value::Null).await.done();
    assert_eq!(app.get("/v1/me", person).await.data()["person"]["pioneer"], true);
    // It is theirs for good.
    sqlx::query("update projects set state = 'archived' where id = $1").bind(project).execute(&app.admin).await.unwrap();
    let me = app.get("/v1/me", person).await.data();
    assert_eq!((&me["badge"], &me["person"]["verified"]), (&json!("accepted"), &json!(true)));
    // The mark never stands beside someone whose affiliation is not confirmed.
    sqlx::query("update profiles set verification_status = 'pending' where id = $1").bind(person).execute(&app.admin).await.unwrap();
    assert_eq!(app.get("/v1/me", person).await.data()["person"]["verified"], false);
    sqlx::query("delete from badge_offers where user_id = $1").bind(person).execute(&app.admin).await.unwrap();

    // Handing out the places looks at everybody, so it runs in a transaction that is thrown away.
    let mut tx = app.admin.begin().await.unwrap();
    sqlx::raw_sql("delete from badge_offers").execute(&mut *tx).await.unwrap();
    let first = "select p.id from profiles p join auth.users u on u.id = p.id where u.email_confirmed_at is not null and p.title is null and p.suspended_at is null order by p.created_at, p.id";
    let line: Vec<Uuid> = sqlx::query_scalar(first).fetch_all(&mut *tx).await.unwrap();
    sqlx::query("update profiles set title = 'Runs UBuild' where id = $1").bind(line[0]).execute(&mut *tx).await.unwrap();
    let given: i32 = sqlx::query_scalar("select app.offer_badges()").fetch_one(&mut *tx).await.unwrap();
    let invited: Vec<Uuid> =
        sqlx::query_scalar("select o.user_id from badge_offers o join profiles p on p.id = o.user_id order by p.created_at, p.id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    assert_eq!(invited, line[1..].iter().take(20).copied().collect::<Vec<_>>(), "by registration, without people who run UBuild");
    assert_eq!(given as usize, invited.len());
    // Whoever publishes after being invited hears once that the badge can be claimed.
    sqlx::query("update badge_offers set ready_at = null").execute(&mut *tx).await.unwrap();
    let ready = "select count(*) from notifications where kind = 'badge' and data @> '{\"approved\": true}'";
    let before: i64 = sqlx::query_scalar(ready).fetch_one(&mut *tx).await.unwrap();
    let due: i64 =
        sqlx::query_scalar("select count(*) from badge_offers where app.on_published_project(user_id)").fetch_one(&mut *tx).await.unwrap();
    for _ in 0..2 {
        sqlx::query("select app.offer_badges()").execute(&mut *tx).await.unwrap();
        assert_eq!(sqlx::query_scalar::<_, i64>(ready).fetch_one(&mut *tx).await.unwrap(), before + due);
    }
    let told: i64 = sqlx::query_scalar("select count(distinct user_id) from notifications where kind = 'badge' and user_id = any($1)")
        .bind(&invited)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(told as usize, invited.len());
    let again: i32 = sqlx::query_scalar("select app.offer_badges()").fetch_one(&mut *tx).await.unwrap();
    if invited.len() == 20 {
        assert_eq!(again, 0, "the places are gone");
    }
    // Each invitation is handed out for sending once.
    let a: Option<Uuid> = sqlx::query_scalar("select user_id from app.next_badge_email()").fetch_optional(&mut *tx).await.unwrap();
    let b: Option<Uuid> = sqlx::query_scalar("select user_id from app.next_badge_email()").fetch_optional(&mut *tx).await.unwrap();
    assert!(a.is_some() && a != b);
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn the_code_on_an_id_leads_to_its_owner_and_the_number_to_nobody() {
    let app = app().await;
    let (first, second) = (app.verified("CS").await, app.verified("CS").await);
    let (a, b) = (app.get("/v1/me/card", first).await.data(), app.get("/v1/me/card", second).await.data());
    assert!(a["number"].as_i64() < b["number"].as_i64() && a["code"] != b["code"]);
    let link = format!("/v1/cards/{}", a["code"].as_str().unwrap());
    assert_eq!(app.get(&link, None).await.data(), app.get("/v1/me", first).await.data()["person"]["handle"]);
    app.get(&format!("/v1/cards/{}", a["number"]), None).await.expect(404, "user_not_found");
    app.get("/v1/me/card", None).await.expect(401, "unauthenticated");
    sqlx::query("update profiles set suspended_at = now() where id = $1").bind(first).execute(&app.admin).await.unwrap();
    app.get(&link, None).await.expect(404, "user_not_found");
}

#[tokio::test]
async fn a_printed_card_is_requested_printed_and_handed_over() {
    let app = app().await;
    let (owner, admin, moderator) = (app.verified("CS").await, app.staff("administrator").await, app.staff("moderator").await);
    let pending = app.newcomer("CS").await;
    app.post("/v1/me/card/request", pending, Value::Null).await.expect(403, "not_verified");
    app.post("/v1/me/card/request", owner, Value::Null).await.done();
    app.post("/v1/me/card/request", owner, Value::Null).await.done();
    assert_eq!(app.count("select count(*) from card_requests where user_id = $1", owner).await, 1);
    assert_eq!(app.count("select count(*) from notifications where kind = 'card_request' and user_id = $1", admin).await, 1);
    assert_eq!(app.count("select count(*) from notifications where kind = 'card_request' and user_id = $1", moderator).await, 0);
    assert_eq!(app.get("/v1/me/card", owner).await.data()["request"], "requested");

    let id: Uuid = sqlx::query_scalar("select id from card_requests where user_id = $1").bind(owner).fetch_one(&app.admin).await.unwrap();
    let path = format!("/v1/admin/cards/{id}");
    app.get("/v1/admin/cards", owner).await.expect(403, "forbidden");
    app.get("/v1/admin/cards", moderator).await.expect(403, "forbidden");
    app.put(&path, owner, json!({ "state": "ready" })).await.expect(403, "forbidden");
    // The card carries the student ID, so showing it to an administrator is recorded.
    let own = app.get("/v1/me/card", owner).await.data();
    assert!(own["student_id"].is_string());
    let listed = app.get("/v1/admin/cards", admin).await.data();
    let mine = listed.as_array().unwrap().iter().find(|r| r["id"] == json!(id)).expect("the request is listed");
    assert_eq!(mine["card"]["student_id"], own["student_id"]);
    assert_eq!(app.count("select count(*) from audit_logs where action = 'identity.viewed' and target_id = $1::text", owner).await, 1);
    app.put(&path, admin, json!({ "state": "handed_over" })).await.expect(409, "card_state");
    app.put(&path, admin, json!({ "state": "ready" })).await.done();
    assert_eq!(app.count("select count(*) from notifications where kind = 'card_ready' and user_id = $1", owner).await, 1);
    app.delete("/v1/me/card/request", owner).await.expect(409, "card_not_cancellable");
    app.put(&path, admin, json!({ "state": "handed_over" })).await.done();
    assert!(app.get("/v1/me/card", owner).await.data()["request"].is_null());
    // A lost card can be asked for again, and called off before it is printed.
    app.post("/v1/me/card/request", owner, Value::Null).await.done();
    app.delete("/v1/me/card/request", owner).await.done();
}

#[tokio::test]
async fn one_account_is_the_ceo_and_picks_the_theme() {
    let app = app().await;
    let (boss, other) = (app.staff("administrator").await, app.staff("administrator").await);
    // In a transaction that is thrown away, because a database has room for only one.
    let mut tx = app.admin.begin().await.unwrap();
    sqlx::query("update profiles set is_ceo = false where is_ceo").execute(&mut *tx).await.unwrap();
    sqlx::query("update profiles set is_ceo = true where id = $1").bind(boss).execute(&mut *tx).await.unwrap();
    let marks: Vec<bool> = sqlx::query_scalar("select (app.person(id) ->> 'ceo')::boolean from unnest($1::uuid[]) as id")
        .bind(vec![boss, other])
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(marks, [true, false]);
    assert!(sqlx::query("update profiles set is_ceo = true where id = $1").bind(other).execute(&mut *tx).await.is_err());
    drop(tx);
    // Not even an administrator can take the mark through the API's own database role.
    let mut tx = app.state.db.begin(Some(other)).await.unwrap();
    assert!(sqlx::query("update profiles set is_ceo = true where id = $1").bind(other).execute(&mut *tx).await.is_err());
    drop(tx);

    app.put("/v1/admin/site", app.staff("moderator").await, json!({ "theme": "christmas" })).await.expect(403, "forbidden");
    app.put("/v1/admin/site", other, json!({ "theme": "christmas" })).await.expect(403, "main_admin_only");
    let boss = app.owner().await;
    app.put("/v1/admin/site", boss, json!({ "theme": "easter" })).await.expect(422, "unknown_theme");
    app.put("/v1/admin/site", boss, json!({ "theme": "christmas" })).await.done();
    assert_eq!(app.get("/v1/site", None).await.data()["theme"], "christmas");
    app.put("/v1/admin/site", boss, json!({ "theme": "none" })).await.done();
    assert_eq!(app.get("/v1/site", None).await.data()["theme"], "none");
}
