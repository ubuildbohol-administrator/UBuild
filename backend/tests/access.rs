//! Who may see and do what: tokens, registration, private data and roles.
mod common;
use axum::{
    body::Body,
    http::{Request, header},
};
use common::{app, now, student_id};
use jsonwebtoken::Algorithm;
use serde_json::{Value, json};
use uuid::Uuid;

#[tokio::test]
async fn only_properly_signed_tokens_are_accepted() {
    let app = app().await;
    let user = app.verified("CS").await;
    app.get("/v1/me", user).await.done();
    app.get("/v1/me", None).await.expect(401, "unauthenticated");

    let with = |change: fn(&mut Value)| {
        let mut claims = app.claims(user);
        change(&mut claims);
        app.sign(claims, app.secret(), Algorithm::HS256)
    };
    let good = app.token(user);
    let unsigned = format!("eyJhbGciOiJub25lIn0.{}.", good.split('.').nth(1).unwrap());
    for (why, token) in [
        ("wrong secret", app.sign(app.claims(user), &"z".repeat(40), Algorithm::HS256)),
        ("wrong algorithm", app.sign(app.claims(user), app.secret(), Algorithm::HS512)),
        ("expired", with(|c| c["exp"] = json!(now() - 60))),
        ("issuer", with(|c| c["iss"] = json!("https://evil.example/auth/v1"))),
        ("audience", with(|c| c["aud"] = json!("anon"))),
        ("service role", with(|c| c["role"] = json!("service_role"))),
        ("no expiry", with(|c| _ = c.as_object_mut().unwrap().remove("exp"))),
        ("alg none", unsigned),
        ("garbage", "abc".into()),
    ] {
        for path in ["/v1/me", "/v1/projects/00000000-0000-0000-0000-000000000000/reviews"] {
            let request = Request::get(path).header(header::AUTHORIZATION, format!("Bearer {token}")).body(Body::empty()).unwrap();
            assert_eq!(app.send(request).await.status, 401, "{why} on {path}");
        }
    }
    // Identity and role come from the token and the database; nothing in a request can change them.
    let request = Request::get("/v1/admin/overview")
        .header(header::AUTHORIZATION, format!("Bearer {good}"))
        .header("x-user-role", "administrator")
        .body(Body::empty())
        .unwrap();
    app.send(request).await.expect(403, "forbidden");
}

#[tokio::test]
async fn registration_validates_and_never_reveals_who_exists() {
    let app = app().await;
    let meta = app.get("/v1/meta", None).await.data();
    let sid = student_id();
    let form = |email: &str, sid: &str| {
        json!({ "first_name": "Rosa", "middle_name": null, "surname": "Lim", "birthdate": "2004-02-03", "phone": "0917 123 4567", "student_id": sid,
            "affiliation": "student", "department_id": meta["departments"][0]["id"], "email": email, "password": "correct-horse-9", "consent": true })
    };
    let register = async |body: Value| app.call("POST", "/v1/register", None, body).await;
    let email = || format!("{}@example.test", Uuid::new_v4().simple());

    for (field, value) in [
        ("student_id", json!("22-2124-47")),
        ("student_id", json!("22-2124-4745")),
        ("student_id", json!("ab-cdef-ghi")),
        ("phone", json!("12345")),
        ("email", json!("nope")),
        ("password", json!("short12")),
        ("password", json!("onlylettershere")),
        ("birthdate", json!("2025-01-01")),
        ("affiliation", json!("faculty")),
        ("surname", json!("<b>Lim</b>")),
        ("consent", json!(false)),
        ("department_id", json!(Uuid::new_v4())),
    ] {
        let mut body = form(&email(), &sid);
        body[field] = value;
        let reply = register(body).await;
        reply.expect(422, "validation_failed");
        assert!(reply.json()["error"]["fields"][field].is_string(), "{field}: {}", reply.json());
    }

    let first = email();
    let created = register(form(&first, &sid.replace('-', ""))).await;
    assert_eq!(created.status, 202, "{}", created.json());
    let stored: String =
        sqlx::query_scalar("select d.student_id from private_user_details d join auth.users u on u.id = d.user_id where u.email = $1")
            .bind(&first)
            .fetch_one(&app.admin)
            .await
            .unwrap();
    assert_eq!(stored, sid, "typed without hyphens, stored in the official format");

    // The same student ID and the same email both get exactly the answer a new person gets.
    let second = email();
    for body in [form(&second, &sid), form(&first, &student_id())] {
        let again = register(body).await;
        assert_eq!((again.status, &again.bytes), (created.status, &created.bytes));
    }
    let accounts: i64 =
        sqlx::query_scalar("select count(*) from auth.users where email = $1").bind(&second).fetch_one(&app.admin).await.unwrap();
    assert_eq!(accounts, 0, "no account for a student ID that is taken");
    // The database is the last word.
    let raced = sqlx::query("update private_user_details set student_id = $2 where user_id = $1")
        .bind(app.newcomer("CS").await)
        .bind(&sid)
        .execute(&app.admin)
        .await;
    assert!(matches!(raced, Err(sqlx::Error::Database(e)) if e.constraint().is_some_and(|c| c.contains("student_id"))));
}

#[tokio::test]
async fn private_details_stay_private() {
    let app = app().await;
    let (owner, stranger) = (app.verified("CS").await, app.verified("ME").await);
    let (_, slug) = app.published(owner).await;
    let mine = app.get("/v1/me/identity", owner).await.data();
    let secrets = [mine["student_id"].as_str().unwrap(), "2003-01-02", "09170000000"].map(str::to_owned);
    let handle = app.get("/v1/me", owner).await.data()["person"]["handle"].as_str().unwrap().to_owned();

    for path in [
        format!("/v1/projects/{slug}"),
        format!("/v1/users/{handle}"),
        "/v1/home".into(),
        "/v1/projects".into(),
        "/v1/leaderboard?period=all".into(),
    ] {
        for viewer in [None, Some(stranger)] {
            let reply = app.get(&path, viewer).await;
            reply.done();
            let text = String::from_utf8_lossy(&reply.bytes);
            assert!(!secrets.iter().any(|s| text.contains(s)) && !text.contains("@example.test") && !text.contains("birthdate"), "{path}");
        }
    }
    // Moderators handle content, not identities.
    app.get(&format!("/v1/admin/users/{owner}"), app.staff("moderator").await).await.expect(403, "forbidden");
    app.get(&format!("/v1/admin/users/{owner}"), stranger).await.expect(403, "forbidden");
    let admin = app.staff("administrator").await;
    assert_eq!(app.get(&format!("/v1/admin/users/{owner}"), admin).await.data()["student_id"], mine["student_id"]);
    let logged = app.count("select count(*) from audit_logs where action = 'identity.viewed' and target_id = $1::text", owner).await;
    assert_eq!(logged, 1, "looking at someone's identity is recorded");
    // Personal responses must never reach a shared cache.
    assert_eq!(app.get("/v1/me", owner).await.headers[header::CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn every_admin_endpoint_refuses_members() {
    let app = app().await;
    let (member, id) = (app.verified("CS").await, Uuid::new_v4());
    let spec: Value = serde_json::to_value(ubuild_api::routes::openapi()).unwrap();
    let mut checked = 0;
    for (path, methods) in spec["paths"].as_object().unwrap() {
        if !path.starts_with("/v1/admin") {
            continue;
        }
        for (method, operation) in methods.as_object().unwrap() {
            let url = path.replace("{id}", &id.to_string()).replace("{kind}", if path.contains("content") { "review" } else { "tags" });
            let body = match operation["requestBody"]["content"]["application/json"]["schema"]["$ref"].as_str() {
                Some(r) if r.ends_with("/Verdict") => json!({ "approve": true }),
                Some(r) if r.ends_with("/RoleInput") => json!({ "role": "administrator" }),
                Some(r) if r.ends_with("/FounderInput") => json!({ "founder": true }),
                Some(r) if r.ends_with("/SuspensionInput") => json!({ "suspended": true, "reason": "x" }),
                Some(r) if r.ends_with("/ReportDecision") => json!({ "status": "resolved" }),
                Some(r) if r.ends_with("/CardDecision") => json!({ "state": "ready" }),
                Some(r) if r.ends_with("/ThemeInput") => json!({ "theme": "christmas" }),
                Some(r) if r.ends_with("/MaintenanceInput") => json!({ "on": true }),
                Some(r) if r.ends_with("/TaxonomyInput") => json!({ "name": "x", "is_active": true }),
                Some(r) if r.ends_with("/SenatorInput") => json!({ "seated": true }),
                Some(r) if r.ends_with("/NewPost") => json!({ "title": "A title" }),
                Some(r) if r.ends_with("/PostInput") => json!({ "title": "A title", "excerpt": "x", "body_md": "x", "published": true }),
                Some(_) => json!({}),
                None => Value::Null,
            };
            let method = method.to_uppercase();
            if operation["requestBody"]["content"].get("multipart/form-data").is_some() {
                app.upload(&method, &url, member, b"x").await.expect(403, "forbidden");
            } else {
                app.call(&method, &url, Some(member), body.clone()).await.expect(403, "forbidden");
            }
            app.call(&method, &url, None, body).await.expect(401, "unauthenticated");
            checked += 1;
        }
    }
    assert!(checked >= 20, "only {checked} admin endpoints found");
}

#[tokio::test]
async fn row_level_security_holds_without_the_api() {
    let app = app().await;
    let (owner, stranger) = (app.verified("CS").await, app.verified("CS").await);
    let project = app.draft(owner, "Hidden draft").await;
    let denied = |r: Result<sqlx::postgres::PgQueryResult, sqlx::Error>| matches!(r, Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501"));

    let mut tx = app.state.db.begin(Some(stranger)).await.unwrap();
    for sql in [
        "select count(*) from projects where id = $1",
        "select count(*) from project_versions where project_id = $1",
        "select count(*) from project_members where project_id = $1",
    ] {
        let seen: i64 = sqlx::query_scalar(sql).bind(project).fetch_one(&mut *tx).await.unwrap();
        assert_eq!(seen, 0, "{sql}");
    }
    let seen: i64 = sqlx::query_scalar("select count(*) from private_user_details").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(seen, 1, "only the person's own row");
    let changed =
        sqlx::query("update project_versions set title = 'Hijacked' where project_id = $1").bind(project).execute(&mut *tx).await.unwrap();
    assert_eq!(changed.rows_affected(), 0);
    let changed = sqlx::query("update profiles set bio = 'Hijacked' where id = $1").bind(owner).execute(&mut *tx).await.unwrap();
    assert_eq!(changed.rows_affected(), 0);
    drop(tx);

    // Things the API role may not do at all, whoever is asking.
    for sql in [
        "update profiles set verification_status = 'verified'",
        "update profiles set suspended_at = null",
        "insert into user_roles (user_id, role) select id, 'administrator' from profiles limit 1",
        "update projects set vote_count = 1000",
        "update projects set state = 'published'",
        "insert into votes (project_id, user_id) select p.id, u.id from projects p, profiles u limit 1",
        "update votes set counted_at = now()",
        "delete from projects",
        "select * from vote_events",
        "select * from auth.users",
        "delete from audit_logs",
        "insert into posts (title, author_id) select 'Hijacked', id from profiles limit 1",
        "insert into senators (user_id) select id from profiles limit 1",
        "select * from spotlight_votes",
        "insert into featured_projects (project_id) select id from projects limit 1",
        "select app.bootstrap_admin('a@example.test')",
        "insert into weekly_leaderboards (week_start, starts_at, ends_at) values ('2020-01-06', now(), now())",
    ] {
        let mut tx = app.state.db.begin(Some(stranger)).await.unwrap();
        assert!(denied(sqlx::query(sql).execute(&mut *tx).await), "{sql}");
    }

    // The browser-facing Supabase roles reach nothing.
    for role in ["set local role anon", "set local role authenticated"] {
        for sql in [
            "select * from public.profiles",
            "select * from public.private_user_details",
            "select * from public.projects",
            "select * from public.posts",
            "select app.uid()",
        ] {
            let mut tx = app.admin.begin().await.unwrap();
            sqlx::query(role).execute(&mut *tx).await.unwrap();
            assert!(denied(sqlx::query(sql).execute(&mut *tx).await), "{role}: {sql}");
        }
    }
}

#[tokio::test]
async fn unverified_and_suspended_people_are_limited() {
    let app = app().await;
    let newcomer = app.newcomer("CS").await;
    let (project, _) = app.published(app.verified("CS").await).await;
    // Unverified: may draft, may not take part.
    let draft = app.draft(newcomer, "Early idea").await;
    let p = format!("/v1/projects/{project}");
    app.post(&format!("/v1/projects/{draft}/submission"), newcomer, Value::Null).await.expect(403, "not_verified");
    app.put(&format!("{p}/vote"), newcomer, Value::Null).await.expect(403, "not_verified");
    app.put(&format!("{p}/review"), newcomer, json!({ "rating": 5, "body": "Ten characters" })).await.expect(403, "not_verified");

    // Verification needs an administrator, and rejection needs a reason.
    let admin = app.staff("administrator").await;
    let verdict = format!("/v1/admin/users/{newcomer}/verification");
    app.post(&verdict, newcomer, json!({ "approve": true })).await.expect(403, "forbidden");
    app.post(&verdict, admin, json!({ "approve": false })).await.expect(422, "reason_required");
    app.post(&verdict, admin, json!({ "approve": true })).await.done();
    app.put(&format!("{p}/vote"), newcomer, Value::Null).await.done();
    app.put(&format!("{p}/review"), newcomer, json!({ "rating": 5, "body": "Ten characters" })).await.done();

    // Changing a verified detail sends the account back for checking.
    let mut identity = app.get("/v1/me/identity", newcomer).await.data();
    identity["surname"] = json!("Changed");
    assert_eq!(app.put("/v1/me/identity", newcomer, identity).await.data(), "pending");
    app.put(&format!("{p}/review"), newcomer, json!({ "rating": 4, "body": "" })).await.expect(403, "not_verified");
    app.post(&verdict, admin, json!({ "approve": true })).await.done();

    // Suspension applies at once, takes the votes and stars out, and reinstatement restores them.
    let suspension = format!("/v1/admin/users/{newcomer}/suspension");
    let stars = "select (review_count * 10 + rating_sum)::bigint from projects where id = $1";
    app.put(&suspension, admin, json!({ "suspended": true, "reason": "Spam" })).await.done();
    app.put(&format!("{p}/review"), newcomer, json!({ "rating": 4, "body": "" })).await.expect(403, "suspended");
    app.post("/v1/projects", newcomer, json!({ "title": "Another" })).await.expect(403, "suspended");
    assert_eq!(app.count("select vote_count::bigint from projects where id = $1", project).await, 0);
    assert_eq!(app.count(stars, project).await, 0);
    assert!(app.get(&format!("{p}/reviews"), None).await.data().as_array().unwrap().is_empty());
    app.put(&suspension, admin, json!({ "suspended": false })).await.done();
    assert_eq!(app.count("select vote_count::bigint from projects where id = $1", project).await, 1);
    assert_eq!(app.count(stars, project).await, 15);
    assert_eq!(app.get(&format!("{p}/reviews"), None).await.data().as_array().unwrap().len(), 1);
    // Nobody can lock themself out or promote themself.
    app.put(&format!("/v1/admin/users/{admin}/suspension"), admin, json!({ "suspended": true, "reason": "x" }))
        .await
        .expect(403, "self_action");
    let owner = app.owner().await;
    app.put(&format!("/v1/admin/users/{owner}/role"), owner, json!({ "role": "member" })).await.expect(403, "self_action");
}

#[tokio::test]
async fn only_the_main_administrator_has_no_limits() {
    let app = app().await;
    let (owner, admin, colleague) = (app.owner().await, app.staff("administrator").await, app.staff("moderator").await);
    let member = app.verified("CS").await;
    let users = "/v1/admin/users";
    assert_eq!(app.get("/v1/me", owner).await.data()["owner"], true);
    assert_eq!(app.get("/v1/me", admin).await.data()["owner"], false);

    for (method, url, body) in [
        ("PUT", format!("{users}/{member}/role"), json!({ "role": "administrator" })),
        ("PUT", format!("{users}/{member}/founder"), json!({ "founder": true })),
        ("DELETE", format!("{users}/{member}"), Value::Null),
        ("PUT", format!("/v1/admin/senators/{member}"), json!({ "seated": true })),
        ("PUT", "/v1/admin/site".into(), json!({ "theme": "christmas" })),
        ("GET", "/v1/admin/audit".into(), Value::Null),
        ("GET", "/v1/admin/taxonomy/tags".into(), Value::Null),
        ("POST", "/v1/admin/taxonomy/tags".into(), json!({ "name": "x", "is_active": true })),
        ("POST", "/v1/admin/leaderboard/archive".into(), Value::Null),
        // The team's own accounts.
        ("GET", format!("{users}/{colleague}"), Value::Null),
        ("GET", format!("{users}/{owner}"), Value::Null),
        ("POST", format!("{users}/{owner}/verification"), json!({ "approve": false, "note": "x" })),
        ("PUT", format!("{users}/{owner}/suspension"), json!({ "suspended": true, "reason": "x" })),
        ("PUT", format!("{users}/{colleague}/suspension"), json!({ "suspended": true, "reason": "x" })),
    ] {
        app.call(method, &url, Some(admin), body).await.expect(403, "main_admin_only");
    }
    // The daily work stays open to them.
    app.get(&format!("{users}/{member}"), admin).await.done();
    app.put(&format!("{users}/{member}/suspension"), admin, json!({ "suspended": true, "reason": "Spam" })).await.done();
    app.put(&format!("{users}/{member}/suspension"), admin, json!({ "suspended": false })).await.done();
    app.get("/v1/admin/cards", admin).await.done();

    // The database refuses too, whatever the API asks.
    for sql in [
        "select app.set_role($1, 'administrator')",
        "select app.set_founder($1, true)",
        "select app.prepare_deletion($1)",
        "select app.set_theme('christmas') where $1::uuid is not null",
        "insert into tags (name, slug) select 'Hijacked', 'hijacked' where $1::uuid is not null",
    ] {
        let mut tx = app.state.db.begin(Some(admin)).await.unwrap();
        assert!(sqlx::query(sql).bind(member).execute(&mut *tx).await.is_err(), "{sql}");
    }
    let mut tx = app.state.db.begin(Some(admin)).await.unwrap();
    let seen: i64 = sqlx::query_scalar("select count(*) from audit_logs").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(seen, 0);
    drop(tx);

    // And the main administrator can: appoint, see and dismiss.
    app.put(&format!("{users}/{member}/role"), owner, json!({ "role": "moderator" })).await.done();
    app.get(&format!("{users}/{member}"), owner).await.done();
    app.put(&format!("{users}/{member}/suspension"), owner, json!({ "suspended": true, "reason": "x" })).await.done();
    // Suspended staff still belong to the main administrator.
    app.put(&format!("{users}/{member}/suspension"), admin, json!({ "suspended": false })).await.expect(403, "main_admin_only");
    app.put(&format!("{users}/{member}/role"), owner, json!({ "role": "member" })).await.done();
}

#[tokio::test]
async fn administrators_hear_about_people_to_verify() {
    let app = app().await;
    let (admin, moderator) = (app.staff("administrator").await, app.staff("moderator").await);
    let told = async |who: Uuid, about: Uuid| -> i64 {
        sqlx::query_scalar("select count(*) from notifications where kind = 'signup' and user_id = $1 and actor_id = $2")
            .bind(who)
            .bind(about)
            .fetch_one(&app.admin)
            .await
            .unwrap()
    };
    // Nothing before the email is confirmed, because nobody can be verified until then.
    let person = Uuid::new_v4();
    sqlx::query(
        "with u as (insert into auth.users (instance_id, id, aud, role, email, created_at, updated_at, confirmation_token, recovery_token, email_change, email_change_token_new)
           values ('00000000-0000-0000-0000-000000000000', $1, 'authenticated', 'authenticated', $1::text || '@example.test', now(), now(), '', '', '', '') returning id) select id from u",
    )
    .bind(person)
    .execute(&app.admin)
    .await
    .unwrap();
    sqlx::query(
        "select app.create_account($1, jsonb_build_object('first_name', 'New', 'surname', 'Person', 'birthdate', '2003-01-02', 'phone', '09170000000',
           'student_id', null, 'affiliation', 'student', 'department_id', (select id from departments limit 1)))",
    )
    .bind(person)
    .execute(&app.admin)
    .await
    .unwrap();
    assert_eq!(told(admin, person).await, 0);
    sqlx::query("update auth.users set email_confirmed_at = now() where id = $1").bind(person).execute(&app.admin).await.unwrap();
    assert_eq!((told(admin, person).await, told(moderator, person).await), (1, 0));
    let notice = app.get("/v1/me/notifications", admin).await.data().as_array().unwrap().iter().find(|n| n["kind"] == "signup").cloned();
    assert!(notice.is_some_and(|n| n["actor"]["name"].is_string() && !n.to_string().contains("0917")));

    // Changed details need a second look, and the unread notice is replaced instead of repeated.
    let member = app.newcomer("CS").await;
    app.post(&format!("/v1/admin/users/{member}/verification"), admin, json!({ "approve": true })).await.done();
    let mut identity = app.get("/v1/me/identity", member).await.data();
    identity["surname"] = json!("Changed");
    app.put("/v1/me/identity", member, identity).await.done();
    assert_eq!(told(admin, member).await, 1);
}

#[tokio::test]
async fn deleting_an_account_hands_over_team_projects() {
    let app = app().await;
    let (owner, mate, admin) = (app.verified("CS").await, app.verified("ME").await, app.owner().await);
    let (team, _) = app.published(owner).await;
    let (solo, _) = app.published(owner).await;
    let handle = app.get("/v1/me", mate).await.data()["person"]["handle"].clone();
    app.post(&format!("/v1/projects/{team}/members"), owner, json!({ "handle": handle, "role_title": "Designer", "can_edit": false }))
        .await
        .done();
    let invitation = app.get("/v1/me/invitations", mate).await.data()[0]["id"].as_str().unwrap().to_owned();
    app.post(&format!("/v1/me/invitations/{invitation}"), mate, json!({ "accept": true })).await.done();

    app.delete(&format!("/v1/admin/users/{owner}"), admin).await.expect(409, "no_deletion_request");
    app.post("/v1/me/deletion-request", owner, json!({ "reason": null })).await.done();
    app.delete(&format!("/v1/admin/users/{owner}"), admin).await.done();
    assert_eq!(app.count("select count(*) from auth.users where id = $1", owner).await, 0);
    assert_eq!(app.count("select count(*) from private_user_details where user_id = $1", owner).await, 0);
    assert_eq!(app.count("select count(*) from projects where id = $1", solo).await, 0);
    let new_owner: Uuid = sqlx::query_scalar("select owner_id from projects where id = $1").bind(team).fetch_one(&app.admin).await.unwrap();
    assert_eq!(new_owner, mate);
}

#[tokio::test]
async fn errors_limits_and_headers() {
    let app = app().await;
    app.get("/v1/nothing-here", None).await.expect(404, "not_found");
    app.get("/v1/projects/no-such-project", None).await.expect(404, "project_not_found");
    app.get("/v1/projects?page=abc", None).await.expect(400, "invalid_query");
    let user = app.verified("CS").await;
    app.post("/v1/projects", user, json!({ "title": "Okay", "owner_id": user })).await.expect(422, "invalid_json");
    app.post("/v1/projects", user, json!({ "title": "x".repeat(200_000) })).await.expect(413, "invalid_json");

    let reply = app.get("/v1/home", None).await;
    assert_eq!(reply.headers["x-content-type-options"], "nosniff");
    assert!(reply.headers.contains_key("x-request-id"));
    let etag = reply.headers[header::ETAG].clone();
    let request = Request::get("/v1/home").header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
    assert_eq!(app.send(request).await.status, 304);

    let preflight = |origin: &str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/v1/me")
            .header("origin", origin)
            .header("access-control-request-method", "GET")
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(app.send(preflight("http://localhost:5173")).await.headers["access-control-allow-origin"], "http://localhost:5173");
    assert!(!app.send(preflight("https://evil.example")).await.headers.contains_key("access-control-allow-origin"));

    let mut limited = 0;
    for _ in 0..130 {
        limited += (app.post("/v1/reports", user, json!({})).await.status == 429) as u32;
    }
    assert_eq!(limited, 12, "120 writes a minute per person; two were used above");
}

#[tokio::test]
async fn visitor_address_comes_only_from_the_configured_header() {
    let app = common::app().await;
    let peer = std::net::IpAddr::from([10, 0, 0, 1]);
    let ip = |name: &'static str, value: &'static str| {
        let headers = [(header::HeaderName::from_static(name), header::HeaderValue::from_static(value))].into_iter().collect();
        ubuild_api::middleware::rate_limit::client_ip(&app.state, &headers, peer).to_string()
    };
    assert_eq!(ip("x-real-ip", "203.0.113.7"), "203.0.113.7");
    assert_eq!(ip("x-real-ip", "nonsense"), "10.0.0.1");
    assert_eq!(ip("x-forwarded-for", "203.0.113.7"), "10.0.0.1");
    assert_eq!(ip("x-ubuild-client-ip", "203.0.113.7"), "10.0.0.1", "needs the shared secret");
}

/// The tokens of a person signed in on two devices: one with a password, one with a code by email.
#[tokio::test]
async fn devices_can_be_signed_out_and_a_code_can_be_required() {
    let app = common::app().await;
    let user = app.newcomer("CS").await;
    let device = async |method: &str| {
        let id = Uuid::new_v4();
        sqlx::query("insert into auth.sessions (id, user_id, created_at, updated_at, user_agent) values ($1, $2, now(), now(), 'Test')")
            .bind(id)
            .bind(user)
            .execute(&app.admin)
            .await
            .unwrap();
        let mut claims = app.claims(user);
        claims["session_id"] = json!(id);
        claims["amr"] = json!([{ "method": method, "timestamp": 1 }]);
        (id, app.sign(claims, app.secret(), Algorithm::HS256))
    };
    let ask = async |method: &str, path: &str, token: &str, body: Value| {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json");
        app.send(request.body(if body.is_null() { Body::empty() } else { Body::from(body.to_string()) }).unwrap()).await
    };
    let (_, password) = device("password").await;
    let (phone, by_phone) = device("password").await;
    let (_, code) = device("otp").await;

    let sessions = ask("GET", "/v1/me/sessions", &password, Value::Null).await.data();
    assert_eq!(sessions.as_array().unwrap().len(), 3);
    assert_eq!(sessions.as_array().unwrap().iter().filter(|s| s["current"] == true).count(), 1);

    // Nobody can end someone else's session, and an ended one stops working at once.
    let stranger = app.newcomer("CS").await;
    app.delete(&format!("/v1/me/sessions/{phone}"), stranger).await.done();
    ask("GET", "/v1/me", &by_phone, Value::Null).await.done();
    ask("DELETE", &format!("/v1/me/sessions/{phone}"), &password, Value::Null).await.done();
    ask("GET", "/v1/me", &by_phone, Value::Null).await.expect(401, "unauthenticated");

    // Only a device that has shown a code can require codes, and the others are signed out.
    ask("PUT", "/v1/me/two-step", &password, json!({ "on": true })).await.expect(401, "code_required");
    ask("PUT", "/v1/me/two-step", &code, json!({ "on": true })).await.done();
    ask("GET", "/v1/me", &password, Value::Null).await.expect(401, "unauthenticated");
    let (_, stolen) = device("password").await;
    ask("GET", "/v1/me", &stolen, Value::Null).await.expect(401, "code_required");
    ask("PUT", "/v1/me/two-step", &stolen, json!({ "on": false })).await.expect(401, "code_required");
    ask("GET", "/v1/me", &code, Value::Null).await.done();

    ask("DELETE", "/v1/me/sessions", &code, Value::Null).await.done();
    assert_eq!(app.count("select count(*) from auth.sessions where user_id = $1", user).await, 1);
    ask("PUT", "/v1/me/two-step", &code, json!({ "on": false })).await.done();
}
