//! In-process cache for anonymous, public JSON and small images. Nothing user-specific goes in here.
use std::{future::Future, sync::Arc, time::Duration};

use axum::{
    body::Bytes,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use moka::future::Cache;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::errors::{AppError, Result};

#[derive(Clone)]
pub struct Entry {
    body: Bytes,
    etag: HeaderValue,
}

pub struct Caches {
    json: Cache<String, Entry>,
    pub media: Cache<String, Bytes>,
}

/// shortcut: each API instance has its own cache, so other instances can be up to JSON_TTL behind.
/// Move to a shared cache when that is noticeable.
const JSON_TTL: Duration = Duration::from_secs(30);

impl Default for Caches {
    fn default() -> Self {
        Self::new()
    }
}

impl Caches {
    pub fn new() -> Self {
        Self {
            json: Cache::builder()
                .weigher(|k: &String, v: &Entry| (k.len() + v.body.len()) as u32)
                .max_capacity(32 << 20)
                .time_to_live(JSON_TTL)
                .build(),
            media: Cache::builder()
                .weigher(|_, v: &Bytes| v.len() as u32)
                .max_capacity(64 << 20)
                .time_to_live(Duration::from_secs(3600))
                .build(),
        }
    }

    /// Serves `load` through the cache with an ETag. Concurrent misses share a single load.
    pub async fn json<T: Serialize>(&self, key: String, request: &HeaderMap, load: impl Future<Output = Result<T>>) -> Result<Response> {
        let entry = self
            .json
            .try_get_with(key, async {
                let body = serde_json::to_vec(&load.await?).map_err(AppError::internal)?;
                let digest: String = Sha256::digest(&body)[..16].iter().map(|b| format!("{b:02x}")).collect();
                let etag = HeaderValue::from_str(&format!("\"{digest}\"")).map_err(AppError::internal)?;
                Ok(Entry { body: body.into(), etag })
            })
            .await
            .map_err(|e: Arc<AppError>| (*e).clone())?;
        let headers = [
            (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=15, stale-while-revalidate=60")),
            (header::ETAG, entry.etag.clone()),
        ];
        let fresh = request.get(header::IF_NONE_MATCH).is_some_and(|v| v == entry.etag);
        if fresh {
            return Ok((StatusCode::NOT_MODIFIED, headers).into_response());
        }
        Ok((headers, [(header::CONTENT_TYPE, "application/json")], entry.body).into_response())
    }

    /// After publishing, moderation or taxonomy changes, which can affect any listing.
    pub fn clear(&self) {
        self.json.invalidate_all();
    }

    /// After a vote, comment or review: only that project's own page must be exact at once.
    pub async fn forget_project(&self, slug: &str) {
        self.json.invalidate(&project_key(slug)).await;
    }
}

pub fn project_key(slug: &str) -> String {
    format!("project:{slug}")
}
