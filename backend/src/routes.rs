use std::time::Duration;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware,
    routing::get,
};
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    handlers::{account, admin, blog, community, editor, me, media, public},
    middleware::rate_limit,
    services::images,
    state::AppState,
};

#[derive(OpenApi)]
#[openapi(info(title = "UBuild API", description = "Student innovation showcase for the University of Bohol."), modifiers(&Bearer))]
struct ApiDoc;

struct Bearer;
impl Modify for Bearer {
    fn modify(&self, api: &mut utoipa::openapi::OpenApi) {
        let scheme =
            HttpBuilder::new().scheme(HttpAuthScheme::Bearer).bearer_format("JWT").description(Some("Supabase access token")).build();
        api.components.get_or_insert_default().add_security_scheme("bearer", SecurityScheme::Http(scheme));
    }
}

fn api() -> OpenApiRouter<AppState> {
    let uploads = OpenApiRouter::new()
        .routes(routes!(editor::add_image, editor::arrange_images))
        .routes(routes!(editor::replace_image))
        .routes(routes!(editor::put_logo, editor::delete_logo))
        .routes(routes!(blog::put_cover, blog::delete_cover))
        .routes(routes!(media::put_avatar, media::delete_avatar))
        .layer(DefaultBodyLimit::max(images::MAX_BYTES + 64 * 1024));
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(public::live))
        .routes(routes!(public::ready))
        .routes(routes!(public::meta))
        .routes(routes!(public::home))
        .routes(routes!(public::spotlight))
        .routes(routes!(public::people))
        .routes(routes!(blog::posts))
        .routes(routes!(blog::post))
        .routes(routes!(public::discover, editor::create))
        .routes(routes!(public::project))
        .routes(routes!(public::record_view))
        .routes(routes!(public::leaderboard))
        .routes(routes!(public::archive))
        .routes(routes!(public::archived_week))
        .routes(routes!(public::tags))
        .routes(routes!(public::find_users))
        .routes(routes!(public::profile))
        .routes(routes!(public::card_owner))
        .routes(routes!(account::register))
        .routes(routes!(me::accept_badge))
        .routes(routes!(me::card))
        .routes(routes!(me::request_card, me::cancel_card))
        .routes(routes!(me::me))
        .routes(routes!(me::get_profile, me::put_profile))
        .routes(routes!(me::get_identity, me::put_identity))
        .routes(routes!(me::projects))
        .routes(routes!(me::bookmarks))
        .routes(routes!(me::invitations))
        .routes(routes!(me::respond))
        .routes(routes!(me::notifications))
        .routes(routes!(me::mark_read))
        .routes(routes!(me::get_mutes, me::put_mutes))
        .routes(routes!(me::sessions, me::end_other_sessions))
        .routes(routes!(me::end_session))
        .routes(routes!(me::put_two_step))
        .routes(routes!(me::project_state))
        .routes(routes!(me::request_deletion, me::cancel_deletion))
        .routes(routes!(editor::get, editor::save, editor::delete))
        .routes(routes!(editor::preview))
        .routes(routes!(editor::revise))
        .routes(routes!(editor::submit, editor::withdraw))
        .routes(routes!(editor::archive))
        .routes(routes!(editor::remove_image))
        .routes(routes!(editor::invite))
        .routes(routes!(editor::update_member, editor::remove_member))
        .routes(routes!(community::vote, community::unvote))
        .routes(routes!(community::bookmark, community::unbookmark))
        .routes(routes!(community::reviews))
        .routes(routes!(community::my_review, community::review, community::delete_review))
        .routes(routes!(community::report))
        .routes(routes!(community::senate))
        .routes(routes!(community::vote_spotlight))
        .routes(routes!(media::image))
        .routes(routes!(media::logo))
        .routes(routes!(media::post_cover))
        .routes(routes!(media::avatar))
        .routes(routes!(admin::overview))
        .routes(routes!(admin::users))
        .routes(routes!(admin::user, admin::delete_user))
        .routes(routes!(admin::verify))
        .routes(routes!(admin::set_role))
        .routes(routes!(admin::set_founder))
        .routes(routes!(admin::suspend))
        .routes(routes!(admin::queue))
        .routes(routes!(admin::projects))
        .routes(routes!(admin::review_project))
        .routes(routes!(admin::set_senator))
        .routes(routes!(blog::all, blog::create))
        .routes(routes!(blog::edit, blog::save, blog::delete))
        .routes(routes!(admin::content))
        .routes(routes!(admin::remove_content))
        .routes(routes!(admin::reports))
        .routes(routes!(admin::resolve_report))
        .routes(routes!(admin::audit))
        .routes(routes!(admin::set_theme))
        .routes(routes!(admin::set_maintenance))
        .routes(routes!(public::site))
        .routes(routes!(admin::cards))
        .routes(routes!(admin::set_card))
        .routes(routes!(admin::archive_weeks))
        .routes(routes!(admin::taxonomy, admin::add_taxonomy))
        .routes(routes!(admin::edit_taxonomy))
        .layer(DefaultBodyLimit::max(128 * 1024))
        .merge(uploads)
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    api().into_openapi()
}

pub fn router(state: AppState) -> Router {
    let origins: Vec<HeaderValue> = state.config.allowed_origins.iter().filter_map(|o| o.parse().ok()).collect();
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .max_age(Duration::from_secs(3600));
    let fixed = |name: &'static str, value: &'static str| {
        SetResponseHeaderLayer::if_not_present(HeaderName::from_static(name), HeaderValue::from_static(value))
    };
    // Outermost first. The trace span carries method, path and request id: never headers, queries or bodies.
    let layers = ServiceBuilder::new()
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|r: &axum::extract::Request| {
                    let id = r.headers().get("x-request-id").and_then(|v| v.to_str().ok()).unwrap_or_default();
                    tracing::info_span!("request", method = %r.method(), path = r.uri().path(), id)
                })
                .on_response(tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(CatchPanicLayer::new())
        .layer(fixed("x-content-type-options", "nosniff"))
        .layer(fixed("x-frame-options", "DENY"))
        .layer(fixed("referrer-policy", "no-referrer"))
        .layer(fixed("content-security-policy", "default-src 'none'; frame-ancestors 'none'"))
        .layer(fixed("strict-transport-security", "max-age=63072000; includeSubDomains"))
        .layer(fixed("cross-origin-resource-policy", "cross-origin"))
        .layer(cors)
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(StatusCode::GATEWAY_TIMEOUT, Duration::from_secs(30)));
    let (router, _) = api().split_for_parts();
    router
        .route("/openapi.json", get(public::openapi))
        .fallback(public::not_found)
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit::limit))
        .layer(layers)
        .with_state(state)
}
