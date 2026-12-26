use std::collections::BTreeMap;

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

pub type Result<T, E = AppError> = std::result::Result<T, E>;
pub type Fields = BTreeMap<&'static str, String>;

#[derive(Debug, Clone)]
pub struct AppError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
    pub fields: Option<Fields>,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    /// Stable, machine-readable identifier.
    pub code: String,
    /// Plain-language explanation, safe to show to people.
    pub message: String,
    /// Per-field messages for validation errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<std::collections::HashMap<String, String>>)]
    pub fields: Option<Fields>,
}

/// Wording for every code a database rule can raise.
fn message_for(code: &str) -> &'static str {
    match code {
        "unauthenticated" => "Sign in to continue.",
        "code_required" => "Enter the code we send to your email to continue.",
        "suspended" => "Your account is suspended. Contact the UBuild team for help.",
        "not_verified" => "Your university affiliation has to be verified before you can do this.",
        "forbidden" => "You do not have permission to do this.",
        "owner_only" => "Only the project owner can do this.",
        "own_project" => "You cannot do this on a project you are part of.",
        "main_admin_only" => "Only the main administrator can do this.",
        "not_senator" => "Only senators vote for the Spotlight.",
        "senate_full" => "All ten seats are taken. Remove a senator first.",
        "senator_not_verified" => "Only verified members can be senators.",
        "self_action" => "You cannot do this to your own account.",
        "project_not_found" => "That project does not exist or is not available.",
        "project_archived" => "This project is private. Make it public first.",
        "archived_by_moderator" => "A moderator made this project private. Contact the UBuild team to make it public.",
        "report_open" => "Someone reported this project. You can make it public again once a moderator has looked at the report.",
        "under_review" => "This version is being reviewed. Withdraw it to make changes.",
        "not_under_review" => "This project is not waiting for review.",
        "nothing_to_submit" => "There is no draft to submit.",
        "incomplete_project" => "Add a short description, full description, category and status before submitting.",
        "owner_not_verified" => "The owner's account is no longer verified, so this cannot be published.",
        "already_published" => "This project has been published. Make it private instead.",
        "too_many_drafts" => "You have 20 drafts already. Delete one to start another.",
        "too_many_images" => "A project can have at most five images.",
        "too_many_tags" => "A project can have at most eight tags.",
        "reason_required" => "Write a reason so the person knows what to change.",
        "user_not_found" => "We could not find that person.",
        "already_member" => "That person is already on the team or has a pending invitation.",
        "team_full" => "A project can have at most 20 people, counting pending invitations.",
        "member_not_found" => "That team member does not exist.",
        "invitation_not_found" => "This invitation is no longer available.",
        "owner_cannot_leave" => "The project owner cannot leave the team.",
        "badge_needs_project" => "Publish a project first, then claim your badge.",
        "card_not_cancellable" => "Your card is already printed or was cancelled. Ask the UBuild team if something is wrong.",
        "card_state" => "This request changed in the meantime. Refresh the page.",
        "unknown_theme" => "That theme does not exist.",
        "no_badge_offer" => "There is no invitation for this account.",
        "comment_not_found" => "That comment is no longer available.",
        "slow_down" => "You are posting too quickly. Wait a moment and try again.",
        "review_removed" => "A moderator removed this review, so it cannot be changed.",
        "post_not_found" => "That post does not exist or is not published.",
        "target_not_found" => "That content is no longer available.",
        "report_not_found" => "That report has already been handled.",
        "student_id_missing" => "This account has no student ID to verify.",
        "email_not_confirmed" => "This person has not confirmed their email yet.",
        "no_deletion_request" => "This person has not asked for their account to be deleted.",
        _ => "This could not be completed.",
    }
}

impl AppError {
    pub fn new(status: StatusCode, code: &str, message: impl Into<String>) -> Self {
        Self { status, code: code.into(), message: message.into(), fields: None }
    }
    /// An error whose wording lives in `message_for`.
    pub fn rule(status: StatusCode, code: &str) -> Self {
        Self::new(status, code, message_for(code))
    }
    pub fn not_found(message: &str) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }
    pub fn unauthenticated() -> Self {
        Self::rule(StatusCode::UNAUTHORIZED, "unauthenticated")
    }
    pub fn validation(fields: Fields) -> Self {
        Self { fields: Some(fields), ..Self::new(StatusCode::UNPROCESSABLE_ENTITY, "validation_failed", "Check the highlighted fields.") }
    }
    pub fn field(name: &'static str, message: &str) -> Self {
        Self::validation(Fields::from([(name, message.to_owned())]))
    }
    /// Logs the cause; the caller only learns that something failed.
    pub fn internal(cause: impl std::fmt::Display) -> Self {
        tracing::error!(%cause, "internal error");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Something went wrong on our side. Please try again.")
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        let db = match &error {
            sqlx::Error::RowNotFound => return Self::not_found("We could not find that."),
            sqlx::Error::PoolTimedOut => {
                tracing::error!("database pool exhausted");
                return Self::new(StatusCode::SERVICE_UNAVAILABLE, "busy", "UBuild is busy. Please try again.");
            }
            sqlx::Error::Database(db) => db,
            _ => return Self::internal(error),
        };
        let code = db.code().unwrap_or_default();
        if let Some(status) = code.strip_prefix("UB").and_then(|s| s.parse().ok()) {
            return Self::rule(StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST), db.message());
        }
        match (code.as_ref(), db.constraint()) {
            ("23505", Some(c)) if c.contains("student_id") => {
                Self::field("student_id", "This student ID cannot be used. Contact the UBuild team if it is yours.")
            }
            ("23505", Some(c)) if c.contains("handle") => Self::field("handle", "This username is taken. Try another one."),
            ("23505", _) => Self::new(StatusCode::CONFLICT, "conflict", "That already exists."),
            ("23503" | "23514" | "22001", constraint) => {
                tracing::warn!(?constraint, "database constraint rejected input");
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid", "Some of the details are not valid.")
            }
            // Row Level Security said no.
            ("42501", _) => {
                tracing::warn!(target: "security", "row level security rejected a statement");
                Self::rule(StatusCode::FORBIDDEN, "forbidden")
            }
            _ => Self::internal(error),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(r: JsonRejection) -> Self {
        Self::new(r.status(), "invalid_json", "The request body is not valid.")
    }
}
impl From<QueryRejection> for AppError {
    fn from(_: QueryRejection) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "invalid_query", "One of the filters is not valid.")
    }
}
impl From<PathRejection> for AppError {
    fn from(_: PathRejection) -> Self {
        Self::not_found("We could not find that.")
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = ErrorBody { code: self.code, message: self.message, fields: self.fields };
        (self.status, Json(ErrorResponse { error: body })).into_response()
    }
}
