use std::{ops::Deref, sync::Arc, time::Duration};

use tokio::sync::Semaphore;

use crate::{auth::JwtVerifier, cache::Caches, config::Config, db::Db, middleware::rate_limit::RateLimiter};

pub struct Inner {
    pub config: Config,
    pub db: Db,
    pub http: reqwest::Client,
    pub jwt: JwtVerifier,
    pub cache: Caches,
    pub limiter: RateLimiter,
    /// Image decoding is memory-hungry, so only a few run at once.
    pub image_slots: Semaphore,
}

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl AppState {
    pub fn new(config: Config, db: Db) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(20))
            .build()
            .expect("static HTTP client settings");
        Self(Arc::new(Inner {
            jwt: JwtVerifier::new(&config, http.clone()),
            cache: Caches::new(),
            limiter: RateLimiter::new(),
            image_slots: Semaphore::new(2),
            config,
            db,
            http,
        }))
    }
}
