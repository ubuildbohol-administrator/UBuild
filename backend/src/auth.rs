use std::{
    sync::RwLock,
    time::{Duration, Instant},
};

use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{HeaderMap, StatusCode, header, request::Parts},
};
use jsonwebtoken::{
    Algorithm, DecodingKey, Validation, decode, decode_header,
    jwk::{Jwk, JwkSet},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    config::Config,
    errors::{AppError, Result},
    json_opt,
    middleware::rate_limit::Subject,
    state::AppState,
};

#[derive(Deserialize)]
struct Claims {
    sub: Uuid,
    role: String,
}

pub struct JwtVerifier {
    jwks_url: String,
    issuer: String,
    legacy: Option<DecodingKey>,
    http: reqwest::Client,
    keys: RwLock<(Vec<Jwk>, Option<Instant>)>,
}

impl JwtVerifier {
    pub fn new(config: &Config, http: reqwest::Client) -> Self {
        Self {
            jwks_url: format!("{}/auth/v1/.well-known/jwks.json", config.supabase_url),
            issuer: config.jwt_issuer.clone(),
            legacy: config
                .jwt_legacy_secret
                .as_ref()
                .map(|s| DecodingKey::from_secret(s.as_bytes()).expect("SUPABASE_JWT_SECRET is not usable")),
            http,
            keys: RwLock::new((Vec::new(), None)),
        }
    }

    /// Checks signature, issuer, audience, expiry and role, and returns the user id.
    pub async fn verify(&self, token: &str) -> Result<Uuid> {
        let invalid = |why: &dyn std::fmt::Display| {
            tracing::warn!(target: "security", %why, "rejected access token");
            AppError::unauthenticated()
        };
        let header = decode_header(token).map_err(|e| invalid(&e))?;
        // The key decides the algorithm, never the token, so algorithms cannot be confused.
        let (key, algorithm) = match (header.alg, &self.legacy) {
            (Algorithm::HS256, Some(secret)) => (secret.clone(), Algorithm::HS256),
            (Algorithm::HS256, None) => return Err(invalid(&"symmetric tokens are disabled")),
            _ => {
                let kid = header.kid.ok_or_else(|| invalid(&"missing kid"))?;
                let jwk = self.key(&kid).await?.ok_or_else(|| invalid(&"unknown kid"))?;
                let algorithm = jwk
                    .common
                    .key_algorithm
                    .and_then(|a| Algorithm::try_from(a).ok())
                    .filter(|a| matches!(a, Algorithm::ES256 | Algorithm::RS256 | Algorithm::EdDSA))
                    .ok_or_else(|| invalid(&"unsupported key algorithm"))?;
                (DecodingKey::from_jwk(&jwk).map_err(|e| invalid(&e))?, algorithm)
            }
        };
        let mut rules = Validation::new(algorithm);
        rules.set_issuer(&[&self.issuer]);
        rules.set_audience(&["authenticated"]);
        rules.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        rules.leeway = 15;
        let claims = decode::<Claims>(token, &key, &rules).map_err(|e| invalid(&e))?.claims;
        if claims.role != "authenticated" {
            return Err(invalid(&"unexpected role claim"));
        }
        Ok(claims.sub)
    }

    fn cached(&self, kid: &str) -> (Option<Jwk>, Option<Instant>) {
        let guard = self.keys.read().unwrap_or_else(|e| e.into_inner());
        (guard.0.iter().find(|k| k.common.key_id.as_deref() == Some(kid)).cloned(), guard.1)
    }

    /// Keys are refreshed hourly, or once a minute at most when an unknown key id appears.
    async fn key(&self, kid: &str) -> Result<Option<Jwk>> {
        let (found, fetched) = self.cached(kid);
        let age = fetched.map_or(Duration::MAX, |t| t.elapsed());
        if age < Duration::from_secs(if found.is_some() { 3600 } else { 60 }) {
            return Ok(found);
        }
        let set = async { self.http.get(&self.jwks_url).send().await?.error_for_status()?.json::<JwkSet>().await }.await;
        match set {
            Ok(set) => *self.keys.write().unwrap_or_else(|e| e.into_inner()) = (set.keys, Some(Instant::now())),
            // A known key stays usable through a brief outage of the key endpoint.
            Err(e) if found.is_none() => return Err(AppError::internal(e)),
            Err(e) => tracing::warn!(error = %e, "could not refresh signing keys"),
        }
        Ok(self.cached(kid).0)
    }
}

/// The signed-in person, loaded from the database on every request so that
/// suspensions and role changes apply immediately.
#[derive(Clone, Deserialize)]
pub struct Viewer {
    pub id: Uuid,
    pub role: String,
    pub verified: bool,
    pub suspended: bool,
}

impl Viewer {
    /// For anything that changes data.
    pub fn active(&self) -> Result<Uuid> {
        if self.suspended { Err(AppError::rule(StatusCode::FORBIDDEN, "suspended")) } else { Ok(self.id) }
    }
    pub fn participant(&self) -> Result<Uuid> {
        self.active()?;
        if self.verified { Ok(self.id) } else { Err(AppError::rule(StatusCode::FORBIDDEN, "not_verified")) }
    }
    pub fn staff(&self) -> Result<Uuid> {
        self.require(self.role != "member")
    }
    pub fn admin(&self) -> Result<Uuid> {
        self.require(self.role == "administrator")
    }
    fn require(&self, allowed: bool) -> Result<Uuid> {
        self.active()?;
        if allowed {
            return Ok(self.id);
        }
        tracing::warn!(target: "security", user = %self.id, "administrative access denied");
        Err(AppError::rule(StatusCode::FORBIDDEN, "forbidden"))
    }
}

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")
}

impl FromRequestParts<AppState> for Viewer {
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        let id = match parts.extensions.get::<Subject>() {
            Some(subject) => subject.0,
            None => state.jwt.verify(bearer(&parts.headers).ok_or_else(AppError::unauthenticated)?).await?,
        };
        let mut tx = state.db.begin(Some(id)).await?;
        let viewer = json_opt!(
            tx,
            Viewer,
            "select jsonb_build_object('id', id, 'role', app.role_of(id), 'verified', verification_status = 'verified',
               'suspended', suspended_at is not null) from profiles where id = $1",
            id
        )?;
        tx.commit().await?;
        viewer.ok_or_else(|| {
            AppError::new(StatusCode::FORBIDDEN, "profile_missing", "This account has no UBuild profile. Register to create one.")
        })
    }
}

/// `Option<Viewer>`: no token means a visitor, but a bad token is still an error.
impl OptionalFromRequestParts<AppState> for Viewer {
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Option<Self>> {
        if bearer(&parts.headers).is_none() {
            return Ok(None);
        }
        <Self as FromRequestParts<AppState>>::from_request_parts(parts, state).await.map(Some)
    }
}
