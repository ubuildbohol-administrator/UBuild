use axum::{
    Json,
    extract::{FromRequest, FromRequestParts},
    http::{HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    errors::AppError,
    models::{Data, Page, PageMeta},
};

pub mod account;
pub mod admin;
pub mod blog;
pub mod community;
pub mod editor;
pub mod me;
pub mod media;
pub mod public;

/// Request extractors whose failures use the standard error body.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct Body<T>(pub T);
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(AppError))]
pub struct Query<T>(pub T);
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(AppError))]
pub struct Path<T>(pub T);

/// Everything that is not explicitly public is marked `no-store`.
const NO_STORE: (HeaderName, HeaderValue) = (header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

pub fn ok<T: Serialize + ToSchema>(data: T) -> Response {
    ([NO_STORE], Json(Data { data })).into_response()
}
pub fn created<T: Serialize + ToSchema>(data: T) -> Response {
    (StatusCode::CREATED, ok(data)).into_response()
}
pub fn done() -> Response {
    (StatusCode::NO_CONTENT, [NO_STORE]).into_response()
}
pub fn page_of<T: Serialize + ToSchema>(data: Vec<T>, total: i64, page: i64, per_page: i64) -> Page<T> {
    Page { data, meta: PageMeta { page, per_page, total } }
}
pub fn page<T: Serialize + ToSchema>(data: Vec<T>, total: i64, page: i64, per_page: i64) -> Response {
    ([NO_STORE], Json(page_of(data, total, page, per_page))).into_response()
}
/// Clamps the page so nobody can force a deep scan.
pub fn page_no(page: Option<i64>) -> i64 {
    page.unwrap_or(1).clamp(1, 500)
}
