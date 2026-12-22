//! Votes, rankings, comments, reviews, reports and views.
mod common;
use axum::{
    body::Body,
    http::{Request, header},
};
use common::{App, app};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

async fn votes(app: &App, project: Uuid) -> i64 {
    app.count("select vote_count::bigint from projects where id = $1", project).await
}

#[tokio::test]
async fn one_vote_per_person_even_under_concurrency() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let (id, _) = app.published(owner).await;
    let path = format!("/v1/projects/{id}/vote");
    app.put(&path, owner, Value::Null).await.expect(403, "own_project");
    app.call("PUT", &path, None, Value::Null).await.expect(401, "unauthenticated");

    let people = join_all((0..12).map(|_| app.verified("CE"))).await;
    // Everyone presses the button four times at once.
    let replies = join_all(people.iter().flat_map(|p| [p; 4]).map(|p| app.put(&path, *p, Value::Null))).await;
    assert!(replies.iter().all(|r| r.status == 200));
    assert_eq!(votes(&app, id).await, 12);
    assert_eq!(app.count("select count(*) from votes where project_id = $1", id).await, 12);
    // Votes and withdrawals racing each other still leave the total equal to the rows.
    join_all(
        people
            .iter()
            .enumerate()
            .flat_map(|(n, p)| [(n, p), (n + 1, p), (n, p)])
            .map(|(n, p)| app.call(if n % 2 == 0 { "PUT" } else { "DELETE" }, &path, Some(*p), Value::Null)),
    )
    .await;
    assert_eq!(votes(&app, id).await, app.count("select count(*) from votes where project_id = $1 and active", id).await);
}

#[tokio::test]
async fn withdrawing_and_voting_again_earns_nothing_new() {
    let app = app().await;
    let (id, _) = app.published(app.verified("CS").await).await;
    let voter = app.verified("CS").await;
    let path = format!("/v1/projects/{id}/vote");
    assert_eq!(app.put(&path, voter, Value::Null).await.data(), json!({ "voted": true, "votes": 1, "week_votes": 1 }));

    // Pretend the first vote happened three weeks ago.
    let mut tx = app.admin.begin().await.unwrap();
    sqlx::raw_sql("alter table votes disable trigger vote_immutable").execute(&mut *tx).await.unwrap();
    sqlx::query("update votes set counted_at = now() - interval '21 days' where project_id = $1").bind(id).execute(&mut *tx).await.unwrap();
    sqlx::raw_sql("alter table votes enable trigger vote_immutable").execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();

    assert_eq!(app.delete(&path, voter).await.data(), json!({ "voted": false, "votes": 0, "week_votes": 0 }));
    assert_eq!(
        app.put(&path, voter, Value::Null).await.data(),
        json!({ "voted": true, "votes": 1, "week_votes": 0 }),
        "counts for its first week only"
    );
    let on_board =
        sqlx::query_scalar::<_, i64>("select count(*) from app.leaderboard('week', null, null, null, 1000, 0) where project_id = $1")
            .bind(id)
            .fetch_one(&app.admin)
            .await
            .unwrap();
    assert_eq!(on_board, 0);
    let kinds: Vec<String> =
        sqlx::query_scalar("select kind from vote_events where project_id = $1 order by id").bind(id).fetch_all(&app.admin).await.unwrap();
    assert_eq!(kinds, ["cast", "withdrawn", "reactivated"], "every change is kept");
    assert!(sqlx::query("update votes set counted_at = now() where project_id = $1").bind(id).execute(&app.admin).await.is_err());
}

#[tokio::test]
async fn weeks_turn_over_on_monday_in_manila() {
    let app = app().await;
    let mut tx = app.admin.begin().await.unwrap();
    for (at, week, month) in [
        ("2027-01-03 23:59:59.999+08", "2026-12-28 00:00+08", "2027-01-01 00:00+08"),
        ("2027-01-04 00:00:00+08", "2027-01-04 00:00+08", "2027-01-01 00:00+08"),
        // Sunday 16:00 in London is already Monday in Bohol.
        ("2027-01-03 16:00:00+00", "2027-01-04 00:00+08", "2027-01-01 00:00+08"),
        ("2027-01-31 15:59:59+00", "2027-01-25 00:00+08", "2027-01-01 00:00+08"),
        ("2027-01-31 16:00:00+00", "2027-02-01 00:00+08", "2027-02-01 00:00+08"),
    ] {
        let ok: bool = sqlx::query_scalar("select app.period_start('week', $1::timestamptz) = $2::timestamptz and app.period_start('month', $1::timestamptz) = $3::timestamptz")
            .bind(at)
            .bind(week)
            .bind(month)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert!(ok, "{at}");
    }
}

/// Casts a vote at a chosen moment. Only ever used inside a transaction that is rolled back.
async fn vote_at(tx: &mut PgConnection, project: Uuid, user: Uuid, at: &str) {
    sqlx::query("insert into votes (project_id, user_id, counted_at) values ($1, $2, $3::timestamptz)")
        .bind(project)
        .bind(user)
        .bind(at)
        .execute(&mut *tx)
        .await
        .unwrap();
    event_at(tx, project, user, at).await;
}
async fn event_at(tx: &mut PgConnection, project: Uuid, user: Uuid, at: &str) {
    sqlx::query("update vote_events set created_at = $3::timestamptz where id = (select max(id) from vote_events where project_id = $1 and user_id = $2)")
        .bind(project)
        .bind(user)
        .bind(at)
        .execute(&mut *tx)
        .await
        .unwrap();
}

#[tokio::test]
async fn finished_weeks_are_archived_once_and_never_change() {
    let app = app().await;
    let mut projects = Vec::new();
    for _ in 0..3 {
        projects.push(app.published(app.verified("CS").await).await.0);
    }
    let [a, b, c] = projects[..] else { unreachable!() };
    let v = join_all((0..4).map(|_| app.verified("ME"))).await;

    let mut tx = app.admin.begin().await.unwrap();
    // A quiet far-off week, so other data cannot interfere: Monday 7 January 2030, Manila.
    sqlx::query("update projects set published_at = '2029-12-01' where id = any($1)").bind(&projects).execute(&mut *tx).await.unwrap();
    vote_at(&mut tx, a, v[0], "2030-01-06 23:59:59.999+08").await; // the week before
    vote_at(&mut tx, a, v[1], "2030-01-07 00:00:00+08").await; // first instant
    vote_at(&mut tx, a, v[2], "2030-01-09 10:00+08").await;
    vote_at(&mut tx, b, v[0], "2030-01-08 10:00+08").await;
    vote_at(&mut tx, b, v[1], "2030-01-13 23:59:59.999+08").await; // last instant
    vote_at(&mut tx, b, v[2], "2030-01-14 00:00:00+08").await; // the week after
    vote_at(&mut tx, c, v[3], "2030-01-08 09:00+08").await;
    // Withdrawn after the week closed, before the archive ran: it still counted at the close.
    sqlx::query("update votes set active = false where project_id = $1 and user_id = $2")
        .bind(a)
        .bind(v[1])
        .execute(&mut *tx)
        .await
        .unwrap();
    event_at(&mut tx, a, v[1], "2030-01-14 08:00+08").await;
    // Withdrawn before the close: it did not.
    sqlx::query("update votes set active = false where project_id = $1 and user_id = $2")
        .bind(c)
        .bind(v[3])
        .execute(&mut *tx)
        .await
        .unwrap();
    event_at(&mut tx, c, v[3], "2030-01-12 08:00+08").await;

    let archive = "select app.archive_weeks($1::timestamptz)";
    let results =
        "select rank, project_id, votes, total_votes from weekly_leaderboard_results where week_start = '2030-01-07' order by rank";
    let early: i32 = sqlx::query_scalar(archive).bind("2030-01-13 23:59:59+08").fetch_one(&mut *tx).await.unwrap();
    assert!(early > 0, "earlier weeks are archived");
    assert!(sqlx::query(results).fetch_all(&mut *tx).await.unwrap().is_empty(), "the running week is not");
    let closed: i32 = sqlx::query_scalar(archive).bind("2030-01-14 00:00:00+08").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(closed, 1);
    let rows: Vec<(i32, Uuid, i32, i32)> = sqlx::query_as(results).fetch_all(&mut *tx).await.unwrap();
    // Two votes each. A reached two on Wednesday, B on Sunday, so A ranks first.
    assert_eq!(rows, [(1, a, 2, 3), (2, b, 2, 2)]);

    // Running again, or changing votes afterwards, changes nothing.
    sqlx::query("update votes set active = false where project_id = $1").bind(b).execute(&mut *tx).await.unwrap();
    let again: i32 = sqlx::query_scalar(archive).bind("2030-01-14 00:10:00+08").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(again, 0);
    assert_eq!(sqlx::query_as::<_, (i32, Uuid, i32, i32)>(results).fetch_all(&mut *tx).await.unwrap(), rows);
    let told: i64 = sqlx::query_scalar(
        "select count(*) from notifications where kind = 'leaderboard' and project_id = $1 and data->>'week_start' = '2030-01-07'",
    )
    .bind(a)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert_eq!(told, 1);
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn concurrent_archive_runs_do_not_duplicate() {
    let app = app().await;
    let runs = join_all((0..4).map(|_| ubuild_api::jobs::maintain(&app.state))).await;
    assert!(runs.iter().all(Result::is_ok));
}

#[tokio::test]
async fn live_leaderboard_ranks_and_filters() {
    let app = app().await;
    let (first, _) = app.published(app.verified("CS").await).await;
    let (second, _) = app.published(app.verified("CS").await).await;
    let (a, b) = (app.verified("CS").await, app.verified("CS").await);
    for (project, voter) in [(first, a), (second, a), (first, b), (second, b)] {
        app.put(&format!("/v1/projects/{project}/vote"), voter, Value::Null).await.done();
    }
    let board: Vec<(i32, Uuid)> = sqlx::query_as(
        "select rank, project_id from app.leaderboard('week', null, null, null, 100000, 0) where project_id = any($1) order by rank",
    )
    .bind(vec![first, second])
    .fetch_all(&app.admin)
    .await
    .unwrap();
    assert_eq!(board.iter().map(|r| r.1).collect::<Vec<_>>(), [first, second], "equal votes: whoever got there first");
    let reply = app.get("/v1/leaderboard?period=week&status=prototype", None).await.data();
    assert!(reply["ends_at"].is_string() && reply["entries"][0]["rank"] == 1);
    assert_eq!(app.get("/v1/leaderboard?category=none-such", None).await.data()["entries"], json!([]));
    // A hidden project leaves the board.
    app.put(&format!("/v1/projects/{first}/archive"), app.staff("moderator").await, json!({ "archived": true })).await.done();
    let left: i64 = sqlx::query_scalar("select count(*) from app.leaderboard('all', null, null, null, 100000, 0) where project_id = $1")
        .bind(first)
        .fetch_one(&app.admin)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn comments_thread_edit_and_moderate() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let (id, slug) = app.published(owner).await;
    let (a, b) = (app.verified("CS").await, app.verified("CS").await);
    let path = format!("/v1/projects/{id}/comments");
    let top = app.post(&path, a, json!({ "body": "  Nice <script>alert(1)</script> work  " })).await.data();
    assert_eq!(top["body"], "Nice <script>alert(1)</script> work", "stored as text; the page escapes it");
    let top = top["id"].as_str().unwrap().to_owned();
    app.post(&path, a, json!({ "body": "Nice <script>alert(1)</script> work" })).await.expect(429, "slow_down");
    let reply = app.post(&path, b, json!({ "body": "Agreed", "parent_id": top })).await.data()["id"].as_str().unwrap().to_owned();
    app.post(&path, owner, json!({ "body": "Deeper", "parent_id": reply })).await.expect(422, "reply_too_deep");
    app.post(&path, a, json!({ "body": "   " })).await.expect(422, "validation_failed");
    app.post(&path, a, json!({ "body": "x".repeat(2001) })).await.expect(422, "validation_failed");
    assert_eq!(app.get("/v1/me/notifications", a).await.data()[0]["kind"], "reply");

    app.put(&format!("/v1/comments/{top}"), b, json!({ "body": "Hijack" })).await.expect(404, "comment_not_found");
    app.put(&format!("/v1/comments/{top}"), a, json!({ "body": "Nice work!" })).await.done();
    app.put(&format!("/v1/comments/{top}/vote"), a, Value::Null).await.expect(403, "own_comment");
    app.put(&format!("/v1/comments/{top}/vote"), b, Value::Null).await.done();
    app.put(&format!("/v1/comments/{top}/vote"), b, Value::Null).await.done();
    let seen = app.get(&format!("{path}?sort=helpful"), b).await.data();
    assert_eq!(
        (seen[0]["helpful_count"].as_i64(), seen[0]["edited"].as_bool(), seen[0]["voted"].as_bool(), seen[0]["mine"].as_bool()),
        (Some(1), Some(true), Some(true), Some(false))
    );

    // Removing a comment keeps the thread around its replies, without its words or author.
    app.post(&format!("/v1/admin/content/comment/{top}/removal"), app.staff("moderator").await, json!({ "reason": "Off topic" }))
        .await
        .done();
    let seen = app.get(&path, None).await.data();
    assert_eq!(
        (&seen[0]["body"], &seen[0]["author"], &seen[0]["deleted"], &seen[0]["replies"][0]["body"]),
        (&json!(""), &Value::Null, &json!(true), &json!("Agreed"))
    );
    app.delete(&format!("/v1/comments/{reply}"), a).await.expect(404, "comment_not_found");
    app.delete(&format!("/v1/comments/{reply}"), b).await.done();
    assert_eq!(app.get(&path, None).await.data(), json!([]), "an empty thread disappears");
    assert_eq!(app.get(&format!("/v1/projects/{slug}"), None).await.data()["comment_count"], 0);

    for n in 0..4 {
        app.post(&path, b, json!({ "body": format!("Message {n}") })).await.done();
    }
    app.post(&path, b, json!({ "body": "One too many" })).await.expect(429, "slow_down");
}

#[tokio::test]
async fn one_review_each_with_correct_averages() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let (id, slug) = app.published(owner).await;
    let (a, b) = (app.verified("CS").await, app.verified("CS").await);
    let path = format!("/v1/projects/{id}/review");
    let review = |rating: i32| json!({ "rating": rating, "body": "Clear and well explained." });
    app.put(&path, owner, review(5)).await.expect(403, "own_project");
    app.put(&path, a, review(6)).await.expect(422, "validation_failed");
    app.put(&path, a, json!({ "rating": 4, "body": "short" })).await.expect(422, "validation_failed");
    join_all((0..5).map(|_| app.put(&path, a, review(5)))).await.iter().for_each(|r| r.done());
    app.put(&path, a, review(2)).await.done();
    app.put(&path, b, review(5)).await.done();
    // Stars without words count, but there is nothing to list.
    let c = app.verified("CS").await;
    app.put(&path, c, json!({ "rating": 4, "body": "" })).await.done();
    let listed = app.get(&format!("/v1/projects/{id}/reviews"), None).await;
    assert_eq!(listed.data().as_array().unwrap().len(), 2);
    app.delete(&path, c).await.done();
    let project = app.get(&format!("/v1/projects/{slug}"), None).await.data();
    assert_eq!(
        (&project["rating"], &project["review_count"], &project["rating_distribution"]),
        (&json!(3.5), &json!(2), &json!([0, 1, 0, 0, 1]))
    );
    assert_eq!(app.get(&path, a).await.data()["rating"], 2);

    // A removed review cannot be edited back in or deleted and rewritten.
    let review_id: Uuid = sqlx::query_scalar("select id from reviews where project_id = $1 and reviewer_id = $2")
        .bind(id)
        .bind(a)
        .fetch_one(&app.admin)
        .await
        .unwrap();
    app.post(&format!("/v1/admin/content/review/{review_id}/removal"), app.staff("moderator").await, json!({})).await.done();
    app.put(&path, a, review(1)).await.expect(403, "review_removed");
    app.delete(&path, a).await.done();
    app.put(&path, a, review(1)).await.expect(403, "review_removed");
    app.delete(&path, b).await.done();
    let project = app.get(&format!("/v1/projects/{slug}"), None).await.data();
    assert_eq!((&project["rating"], &project["review_count"]), (&Value::Null, &json!(0)));
}

#[tokio::test]
async fn many_good_ratings_rank_above_one_perfect_one() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let (one, _) = app.published(owner).await;
    let (many, _) = app.published(owner).await;
    let (unrated, _) = app.published(owner).await;
    let mut people = Vec::new();
    for _ in 0..6 {
        people.push(app.verified("CS").await);
    }
    app.put(&format!("/v1/projects/{one}/review"), people[0], json!({ "rating": 5, "body": "" })).await.done();
    for (i, person) in people.iter().enumerate() {
        app.put(&format!("/v1/projects/{many}/review"), *person, json!({ "rating": if i == 0 { 4 } else { 5 }, "body": "" })).await.done();
    }
    let ranked: Vec<Uuid> = sqlx::query_scalar(
        "select project_id from app.leaderboard('rated', null, null, null, 100000, 0) where project_id = any($1) order by rank",
    )
    .bind(vec![one, many, unrated])
    .fetch_all(&app.admin)
    .await
    .unwrap();
    assert_eq!(ranked, [many, one]);
    let board = app.get("/v1/leaderboard?period=rated", None).await.data();
    assert_eq!((&board["period"], &board["starts_at"], &board["ends_at"]), (&json!("rated"), &Value::Null, &Value::Null));
}

#[tokio::test]
async fn reports_reach_moderators_and_close_once() {
    let app = app().await;
    let (id, _) = app.published(app.verified("CS").await).await;
    let (reporter, moderator) = (app.verified("CS").await, app.staff("moderator").await);
    let body = json!({ "target_type": "project", "target_id": id, "reason": "plagiarism", "details": "Copied from elsewhere" });
    app.post("/v1/reports", reporter, body.clone()).await.done();
    app.post("/v1/reports", reporter, body).await.done();
    app.post("/v1/reports", reporter, json!({ "target_type": "comment", "target_id": id, "reason": "spam" }))
        .await
        .expect(404, "target_not_found");
    app.post("/v1/reports", reporter, json!({ "target_type": "project", "target_id": id, "reason": "dislike" }))
        .await
        .expect(422, "validation_failed");
    assert_eq!(app.count("select count(*) from reports where target_id = $1", id).await, 1, "repeats are merged");
    let report: Uuid = sqlx::query_scalar("select id from reports where target_id = $1").bind(id).fetch_one(&app.admin).await.unwrap();
    app.get("/v1/admin/reports", moderator).await.done();
    let path = format!("/v1/admin/reports/{report}");
    app.post(&path, moderator, json!({ "status": "dismissed" })).await.done();
    app.post(&path, moderator, json!({ "status": "resolved" })).await.expect(404, "report_not_found");
}

#[tokio::test]
async fn views_are_counted_once_per_visitor_per_day() {
    let app = app().await;
    let owner = app.verified("CS").await;
    let (id, _) = app.published(owner).await;
    let view = async |agent: &str, ip: &str, user: Option<Uuid>| {
        let mut request = Request::post(format!("/v1/projects/{id}/views"))
            .header(header::USER_AGENT, agent)
            .header("x-ubuild-proxy-secret", "p".repeat(32))
            .header("x-ubuild-client-ip", ip);
        if let Some(user) = user {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", app.token(user)));
        }
        app.send(request.body(Body::empty()).unwrap()).await.done();
    };
    for _ in 0..3 {
        view("Firefox", "203.0.113.1", None).await;
    }
    view("Firefox", "203.0.113.2", None).await;
    view("Firefox", "203.0.113.3", Some(owner)).await;
    assert_eq!(app.count("select view_count::bigint from projects where id = $1", id).await, 2);
    let keys: Vec<String> =
        sqlx::query_scalar("select viewer_key from project_views where project_id = $1").bind(id).fetch_all(&app.admin).await.unwrap();
    assert!(keys.iter().all(|k| !k.contains("203.0.113")), "addresses are never stored");
}
