//! Drives the real router against the local Supabase stack, as the restricted `ubuild_api` role.
//! Every test makes its own people and projects, so tests can run in parallel and repeatedly.
#![allow(dead_code)]
use std::{
    env,
    net::SocketAddr,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::connect_info::MockConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;
use ubuild_api::{config::Config, db::Db, routes, state::AppState};
use uuid::Uuid;

pub struct App {
    pub router: Router,
    pub state: AppState,
    /// Owner connection for arranging data. The API itself never gets one.
    pub admin: PgPool,
    secret: String,
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub bytes: Bytes,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or_else(|_| panic!("not JSON: {:?}", self.bytes))
    }
    pub fn data(&self) -> Value {
        assert!(self.status.is_success(), "{} {}", self.status, String::from_utf8_lossy(&self.bytes));
        self.json()["data"].take()
    }
    #[track_caller]
    pub fn expect(&self, status: u16, code: &str) {
        assert_eq!((self.status.as_u16(), self.json()["error"]["code"].as_str().unwrap()), (status, code), "{}", self.json());
    }
    #[track_caller]
    pub fn done(&self) {
        assert!(self.status.is_success(), "{} {}", self.status, String::from_utf8_lossy(&self.bytes));
    }
}

fn var(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| panic!("{key} is not set; run scripts/cargo.sh test"))
}

pub async fn app() -> App {
    let secret = var("SUPABASE_JWT_SECRET");
    let config = Config {
        port: 0,
        database_url: var("DATABASE_URL"),
        db_max_connections: 8,
        supabase_url: var("SUPABASE_URL"),
        supabase_publishable_key: var("SUPABASE_PUBLISHABLE_KEY"),
        supabase_secret_key: var("SUPABASE_SECRET_KEY"),
        jwt_issuer: var("SUPABASE_JWT_ISSUER"),
        jwt_legacy_secret: Some(secret.clone()),
        allowed_origins: vec!["http://localhost:5173".into()],
        proxy_secret: "p".repeat(32),
        view_hash_secret: "v".repeat(32),
        client_ip_header: Some("x-real-ip".into()),
    };
    let db = Db::connect(&config.database_url, 8).await.expect("connect as ubuild_api");
    let admin = PgPoolOptions::new().max_connections(2).connect(&var("TEST_OWNER_URL")).await.expect("connect as owner");
    let state = AppState::new(config, db);
    let router = routes::router(state.clone()).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 9))));
    App { router, state, admin, secret }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

/// A random, well-formed student ID.
pub fn student_id() -> String {
    let n = (Uuid::new_v4().as_u128() % 1_000_000_000) as u64;
    format!("{:02}-{:04}-{:03}", n / 10_000_000, n / 1000 % 10_000, n % 1000)
}

impl App {
    pub fn sign(&self, claims: Value, secret: &str, algorithm: Algorithm) -> String {
        encode(&Header::new(algorithm), &claims, &EncodingKey::from_secret(secret.as_bytes()).unwrap()).unwrap()
    }
    pub fn claims(&self, user: Uuid) -> Value {
        json!({ "sub": user, "role": "authenticated", "aud": "authenticated", "iss": self.state.config.jwt_issuer, "exp": now() + 600 })
    }
    pub fn token(&self, user: Uuid) -> String {
        self.sign(self.claims(user), &self.secret, Algorithm::HS256)
    }
    pub fn secret(&self) -> &str {
        &self.secret
    }

    pub async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        Reply { status: parts.status, headers: parts.headers, bytes: body.collect().await.unwrap().to_bytes() }
    }
    pub async fn call(&self, method: &str, path: &str, user: Option<Uuid>, body: Value) -> Reply {
        let mut request = Request::builder().method(method.parse::<Method>().unwrap()).uri(path);
        if let Some(user) = user {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", self.token(user)));
        }
        let body = if body.is_null() {
            Body::empty()
        } else {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        };
        self.send(request.body(body).unwrap()).await
    }
    pub async fn get(&self, path: &str, user: impl Into<Option<Uuid>>) -> Reply {
        self.call("GET", path, user.into(), Value::Null).await
    }
    pub async fn post(&self, path: &str, user: Uuid, body: Value) -> Reply {
        self.call("POST", path, Some(user), body).await
    }
    pub async fn put(&self, path: &str, user: Uuid, body: Value) -> Reply {
        self.call("PUT", path, Some(user), body).await
    }
    pub async fn delete(&self, path: &str, user: Uuid) -> Reply {
        self.call("DELETE", path, Some(user), Value::Null).await
    }
    pub async fn upload(&self, method: &str, path: &str, user: Uuid, file: &[u8]) -> Reply {
        let mut body =
            b"--x\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\n".to_vec();
        body.extend_from_slice(file);
        body.extend_from_slice(b"\r\n--x--\r\n");
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token(user)))
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x");
        self.send(request.body(Body::from(body)).unwrap()).await
    }

    /// A confirmed account that nobody has verified yet.
    pub async fn newcomer(&self, department: &str) -> Uuid {
        let id = Uuid::new_v4();
        let mut tx = self.admin.begin().await.unwrap();
        sqlx::query(
            "insert into auth.users (instance_id, id, aud, role, email, email_confirmed_at, created_at, updated_at,
               confirmation_token, recovery_token, email_change, email_change_token_new)
             values ('00000000-0000-0000-0000-000000000000', $1, 'authenticated', 'authenticated', $1::text || '@example.test', now(), now(), now(), '', '', '', '')",
        )
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query(
            "select app.create_account($1, jsonb_build_object('first_name', 'Test', 'surname', 'Person', 'birthdate', '2003-01-02', 'phone', '09170000000',
               'student_id', $2::text, 'affiliation', 'student', 'department_id', (select id from departments where abbr = $3)))",
        )
        .bind(id)
        .bind(student_id())
        .bind(department)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
        id
    }
    pub async fn verified(&self, department: &str) -> Uuid {
        let id = self.newcomer(department).await;
        sqlx::query("update profiles set verification_status = 'verified', verified_at = now() where id = $1")
            .bind(id)
            .execute(&self.admin)
            .await
            .unwrap();
        id
    }
    pub async fn staff(&self, role: &str) -> Uuid {
        let id = self.verified("CS").await;
        sqlx::query("insert into user_roles (user_id, role) values ($1, $2)").bind(id).bind(role).execute(&self.admin).await.unwrap();
        id
    }
    /// The main administrator. A database has room for only one, so every test shares it.
    pub async fn owner(&self) -> Uuid {
        const FIND: &str = "select id from profiles where is_ceo";
        if let Some(id) = sqlx::query_scalar(FIND).fetch_optional(&self.admin).await.unwrap() {
            return id;
        }
        let id = self.staff("administrator").await;
        // Another test may have been faster; then its account is the one.
        let _ = sqlx::query("update profiles set is_ceo = true where id = $1").bind(id).execute(&self.admin).await;
        sqlx::query_scalar(FIND).fetch_one(&self.admin).await.unwrap()
    }
    pub async fn count(&self, sql: &'static str, id: Uuid) -> i64 {
        sqlx::query_scalar(sql).bind(id).fetch_one(&self.admin).await.unwrap()
    }

    pub async fn draft_body(&self, title: &str, department: &str) -> Value {
        let meta = self.get("/v1/meta", None).await.data();
        let department = meta["departments"].as_array().unwrap().iter().find(|d| d["abbr"] == department).unwrap()["id"].clone();
        json!({ "title": title, "short_description": "A short description.", "description_md": "Some **words** about it.",
            "primary_department_id": department, "category_id": meta["categories"][0]["id"], "dev_status": "prototype", "project_type": "team", "tags": ["Rust", "Testing"] })
    }
    /// A complete draft, ready to submit.
    pub async fn draft(&self, owner: Uuid, title: &str) -> Uuid {
        let id: Uuid =
            serde_json::from_value(self.post("/v1/projects", owner, json!({ "title": title })).await.data()["id"].take()).unwrap();
        self.put(&format!("/v1/projects/{id}/draft"), owner, self.draft_body(title, "CPE").await).await.done();
        id
    }
    /// A project taken through the real workflow. Returns its id and slug.
    pub async fn published(&self, owner: Uuid) -> (Uuid, String) {
        let id = self.draft(owner, &format!("Project {}", Uuid::new_v4().simple())).await;
        self.post(&format!("/v1/projects/{id}/submission"), owner, Value::Null).await.done();
        let staff = self.staff("moderator").await;
        self.post(&format!("/v1/admin/projects/{id}/verdict"), staff, json!({ "approve": true })).await.done();
        let slug = sqlx::query_scalar("select slug from projects where id = $1").bind(id).fetch_one(&self.admin).await.unwrap();
        (id, slug)
    }
}

pub fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(width, height, |x, y| image::Rgb([x as u8, y as u8, 80])))
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}
