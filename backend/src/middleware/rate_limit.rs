use std::{
    net::{IpAddr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use moka::future::Cache;

use uuid::Uuid;

use crate::{auth::bearer, errors::AppError, state::AppState};

/// Fixed-window counters keyed by client.
/// shortcut: counted per API instance, so N instances allow N times the limit. Use Redis before scaling out.
pub struct RateLimiter {
    minute: Cache<String, Arc<AtomicU32>>,
    ten_minutes: Cache<String, Arc<AtomicU32>>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        let window = |secs| Cache::builder().max_capacity(100_000).time_to_live(Duration::from_secs(secs)).build();
        Self { minute: window(60), ten_minutes: window(600) }
    }

    async fn allow(&self, window: &Cache<String, Arc<AtomicU32>>, key: String, limit: u32) -> bool {
        window.get_with(key, async { Arc::default() }).await.fetch_add(1, Ordering::Relaxed) < limit
    }
}

/// The visitor's address. A forwarded address counts only when the SvelteKit server proves itself
/// with the shared secret, or when the platform proxy is explicitly trusted.
pub fn client_ip(state: &AppState, headers: &HeaderMap, peer: IpAddr) -> IpAddr {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let trusted_bff = text("x-ubuild-proxy-secret").is_some_and(|s| constant_time_eq(s, &state.config.proxy_secret));
    if trusted_bff && let Some(ip) = text("x-ubuild-client-ip").and_then(|v| v.parse().ok()) {
        return ip;
    }
    if state.config.trust_forwarded_for
        && let Some(ip) = text("x-forwarded-for").and_then(|v| v.rsplit(',').next()?.trim().parse().ok())
    {
        return ip;
    }
    peer
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub async fn limit(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Response {
    let ip = client_ip(&state, request.headers(), peer.ip());
    request.extensions_mut().insert(ClientIp(ip));
    // Campus users share one public address, so signed-in requests are counted per person instead.
    let user = match bearer(request.headers()) {
        Some(token) => state.jwt.verify(token).await.ok(),
        None => None,
    };
    let client = match user {
        Some(id) => {
            request.extensions_mut().insert(Subject(id));
            id.to_string()
        }
        None => ip.to_string(),
    };
    let path = request.uri().path();
    let write = !matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let l = &state.limiter;
    let allowed = match path {
        "/v1/register" => l.allow(&l.ten_minutes, format!("register:{ip}"), 30).await,
        p if write && (p.ends_with("/images") || p.ends_with("/file") || p.ends_with("/avatar")) => {
            l.allow(&l.ten_minutes, format!("upload:{client}"), 60).await
        }
        p if write && p.ends_with("/vote") => l.allow(&l.minute, format!("vote:{client}"), 60).await,
        _ if write => l.allow(&l.minute, format!("write:{client}"), 120).await,
        p if p.starts_with("/health") => true,
        _ => l.allow(&l.minute, format!("read:{client}"), 1200).await,
    };
    if !allowed {
        tracing::warn!(target: "security", path, "rate limit reached");
        let error = AppError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited", "Too many requests. Wait a minute and try again.");
        return ([("retry-after", "60")], error).into_response();
    }
    next.run(request).await
}

#[derive(Clone, Copy)]
pub struct ClientIp(pub IpAddr);

/// The user id of a token this middleware already verified.
#[derive(Clone, Copy)]
pub struct Subject(pub Uuid);
