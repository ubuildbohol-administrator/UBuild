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
    session_id: Option<Uuid>,
    #[serde(default)]
    amr: Vec<SignInMethod>,
}
#[derive(Deserialize)]
struct SignInMethod {
    method: String,
}

/// What a verified access token says about its owner.
#[derive(Clone, Copy)]
pub struct Token {
    pub user: Uuid,
    pub session: Option<Uuid>,
    /// This session was opened with a code or link sent by email.
    pub by_email: bool,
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

    /// Checks signature, issuer, audience, expiry and role, and returns who it belongs to.
    pub async fn verify(&self, token: &str) -> Result<Token> {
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
        Ok(Token { user: claims.sub, session: claims.session_id, by_email: claims.amr.iter().any(|m| m.method == "otp") })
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
    owner: bool,
    pub verified: bool,
    pub suspended: bool,
    code_needed: bool,
    session_ended: bool,
    #[serde(skip)]
    pub session: Option<Uuid>,
    #[serde(skip)]
    pub by_email: bool,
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
    /// The one administrator without limits.
    pub fn owner(&self) -> Result<Uuid> {
        let id = self.admin()?;
        if self.owner { Ok(id) } else { Err(AppError::rule(StatusCode::FORBIDDEN, "main_admin_only")) }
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
        let token = match parts.extensions.get::<Subject>() {
            Some(subject) => subject.0,
            None => state.jwt.verify(bearer(&parts.headers).ok_or_else(AppError::unauthenticated)?).await?,
        };
        let mut tx = state.db.begin(Some(token.user)).await?;
        let viewer = json_opt!(
            tx,
            Viewer,
            "select jsonb_build_object('id', id, 'role', app.role_of(id), 'owner', app.is_owner(), 'verified', verification_status = 'verified',
               'suspended', suspended_at is not null, 'code_needed', two_step and not $2,
               'session_ended', $3::uuid is not null and not app.session_live($3)) from profiles where id = $1",
            token.user,
            token.by_email,
            token.session
        )?;
        tx.commit().await?;
        let viewer: Self = viewer.ok_or_else(|| {
            AppError::new(StatusCode::FORBIDDEN, "profile_missing", "This account has no UBuild profile. Register to create one.")
        })?;
        if viewer.session_ended {
            return Err(AppError::unauthenticated());
        }
        // Enforced here, because anyone who knows the password can get a token from Supabase without our sign-in page.
        if viewer.code_needed {
            return Err(AppError::rule(StatusCode::UNAUTHORIZED, "code_required"));
        }
        Ok(Self { session: token.session, by_email: token.by_email, ..viewer })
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
