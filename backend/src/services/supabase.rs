//! Calls to Supabase Auth and Storage. The secret key never leaves this module.
use axum::{body::Bytes, http::StatusCode};
use reqwest::{RequestBuilder, header};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    errors::{AppError, Result},
    state::AppState,
};

const BUCKET: &str = "ubuild-media";

pub enum SignUp {
    Created(Uuid),
    /// The address already has an account. Never reveal this to the caller.
    Exists,
}

fn privileged(state: &AppState, request: RequestBuilder) -> RequestBuilder {
    request.header("apikey", &state.config.supabase_secret_key).bearer_auth(&state.config.supabase_secret_key)
}

pub async fn sign_up(state: &AppState, email: &str, password: &str) -> Result<SignUp> {
    #[derive(Deserialize)]
    struct User {
        id: Uuid,
        #[serde(default)]
        identities: Vec<serde_json::Value>,
    }
    #[derive(Deserialize, Default)]
    struct Failure {
        #[serde(default)]
        error_code: String,
    }
    let response = state
        .http
        .post(format!("{}/auth/v1/signup", state.config.supabase_url))
        .header("apikey", &state.config.supabase_publishable_key)
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .map_err(AppError::internal)?;
    if response.status().is_success() {
        let user: User = response.json().await.map_err(AppError::internal)?;
        // With confirmations on, Supabase answers with a decoy that has no identities.
        return Ok(if user.identities.is_empty() { SignUp::Exists } else { SignUp::Created(user.id) });
    }
    let status = response.status();
    match response.json::<Failure>().await.unwrap_or_default().error_code.as_str() {
        "user_already_exists" | "email_exists" => Ok(SignUp::Exists),
        "weak_password" => {
            Err(AppError::field("password", "Choose a stronger password: at least 10 characters, with letters and numbers."))
        }
        "email_address_invalid" => Err(AppError::field("email", "Enter a valid email address.")),
        "over_email_send_rate_limit" | "over_request_rate_limit" => Err(AppError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            "Too many registrations right now. Try again in a few minutes.",
        )),
        code => Err(AppError::internal(format!("sign-up failed: {status} {code}"))),
    }
}

/// Emails someone their badge invitation. Supabase only sends its own kinds of email, so this is the sign-in
/// code email: its template shows the invitation instead whenever the return address is the badge page.
pub async fn send_badge_invitation(state: &AppState, email: &str) -> Result<()> {
    let page = format!("{}/settings/badge", state.config.allowed_origins[0]);
    let response = state
        .http
        .post(format!("{}/auth/v1/otp?redirect_to={page}", state.config.supabase_url))
        .header("apikey", &state.config.supabase_publishable_key)
        .json(&serde_json::json!({ "email": email, "create_user": false }))
        .send()
        .await
        .map_err(AppError::internal)?;
    if response.status().is_success() { Ok(()) } else { Err(AppError::internal(format!("badge invitation: {}", response.status()))) }
}

pub async fn delete_user(state: &AppState, id: Uuid) -> Result<()> {
    let url = format!("{}/auth/v1/admin/users/{id}", state.config.supabase_url);
    let response = privileged(state, state.http.delete(url)).send().await.map_err(AppError::internal)?;
    if response.status().is_success() || response.status() == StatusCode::NOT_FOUND {
        Ok(())
    } else {
        Err(AppError::internal(format!("deleting auth user: {}", response.status())))
    }
}

fn object_url(state: &AppState, path: &str) -> String {
    format!("{}/storage/v1/object/{BUCKET}/{path}", state.config.supabase_url)
}

pub async fn upload(state: &AppState, path: &str, bytes: Bytes) -> Result<()> {
    let request = state.http.post(object_url(state, path)).header(header::CONTENT_TYPE, "image/webp").body(bytes);
    let response = privileged(state, request).send().await.map_err(AppError::internal)?;
    if response.status().is_success() { Ok(()) } else { Err(AppError::internal(format!("storage upload: {}", response.status()))) }
}

pub async fn download(state: &AppState, path: &str) -> Result<Bytes> {
    let response = privileged(state, state.http.get(object_url(state, path))).send().await.map_err(AppError::internal)?;
    if !response.status().is_success() {
        return Err(AppError::internal(format!("storage download: {}", response.status())));
    }
    response.bytes().await.map_err(AppError::internal)
}

pub async fn remove(state: &AppState, paths: &[String]) -> Result<()> {
    let request = state
        .http
        .delete(format!("{}/storage/v1/object/{BUCKET}", state.config.supabase_url))
        .json(&serde_json::json!({ "prefixes": paths }));
    let response = privileged(state, request).send().await.map_err(AppError::internal)?;
    if response.status().is_success() { Ok(()) } else { Err(AppError::internal(format!("storage delete: {}", response.status()))) }
}
