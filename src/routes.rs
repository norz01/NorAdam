use askama::Template;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Json, Redirect, Response},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use tower_http::services::ServeDir;
use tracing::{error, warn};

use crate::contact::{submit_contact, RateLimiter, TelegramConfig};
use crate::data::{filter_projects_by_category, ProjectCategory, ResumeData, SiteProfile};
use crate::i18n::{resolve_lang, Lang};
use crate::templates::{
    build_category_chips, pick, ContactTemplate, HomeTemplate, ProjectCardsPartial, ProjectView,
    ProjectsTemplate, ResumeTemplate,
};

#[cfg(target_arch = "wasm32")]
const M3_CSS: &str = include_str!("../static/css/m3.css");
#[cfg(target_arch = "wasm32")]
const APP_JS: &str = include_str!("../static/js/app.js");

/// Application state shared across handlers.
#[derive(Clone)]
pub struct AppState {
    pub profile: SiteProfile,
    pub resume: ResumeData,
    pub projects: Vec<crate::data::Project>,
    pub rate_limiter: RateLimiter,
    pub telegram: Option<TelegramConfig>,
}

/// Query parameters for language-aware endpoints.
#[derive(Debug, Deserialize)]
pub struct LangQuery {
    pub lang: Option<String>,
}

/// Query parameters for language switcher redirect.
#[derive(Debug, Deserialize)]
pub struct SwitchLangQuery {
    pub next: Option<String>,
}

/// Query parameters for the projects list endpoint.
#[derive(Debug, Deserialize)]
pub struct ProjectsQuery {
    pub lang: Option<String>,
    pub category: Option<String>,
}

pub fn build_router(state: AppState) -> Router {
    let router = Router::new()
        .route("/", get(home_page))
        .route("/projects", get(projects_page))
        .route("/partials/projects", get(projects_partial))
        .route("/resume", get(resume_page))
        .route("/contact", get(contact_page))
        .route("/lang/{code}", get(switch_lang))
        .route("/healthz", get(healthz))
        .route("/api/profile", get(profile))
        .route("/api/projects", get(projects))
        .route("/api/contact", post(submit_contact));

    #[cfg(not(target_arch = "wasm32"))]
    let router = router.nest_service("/static", ServeDir::new("static"));

    #[cfg(target_arch = "wasm32")]
    let router = router
        .route("/static/css/m3.css", get(serve_m3_css))
        .route("/static/js/app.js", get(serve_app_js));

    router.with_state(state)
}

#[cfg(target_arch = "wasm32")]
async fn serve_m3_css() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        M3_CSS,
    )
        .into_response()
}

#[cfg(target_arch = "wasm32")]
async fn serve_app_js() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        APP_JS,
    )
        .into_response()
}

fn render_html<T: Template>(tmpl: &T) -> Response {
    match tmpl.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            error!(error = %err, "Failed to render Askama template");
            (StatusCode::INTERNAL_SERVER_ERROR, "Template render error").into_response()
        }
    }
}

fn lang_from_request(query_lang: Option<&str>, headers: &HeaderMap) -> Lang {
    resolve_lang(
        query_lang,
        headers.get(header::COOKIE).and_then(|v| v.to_str().ok()),
    )
}

/// `GET /` — SSR Home / Biodata & Featured Projects page.
async fn home_page(
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let is_ms = lang == Lang::Ms;
    let featured_projects: Vec<ProjectView> = state
        .projects
        .iter()
        .take(4)
        .map(|p| ProjectView::from_project(p, lang))
        .collect();

    let edu = &state.resume.education;
    let education_summary = format!(
        "{} ({}) — {} ({})",
        pick(&edu.qualification, lang),
        pick(&edu.field, lang),
        pick(&edu.institution, lang),
        edu.expected
    );

    let tmpl = HomeTemplate {
        lang_code: lang.as_code(),
        is_ms,
        active_nav: "home",
        request_path: "/".to_owned(),
        page_title: if is_ms {
            "Utama".to_owned()
        } else {
            "Home".to_owned()
        },
        page_description: pick(&state.profile.bio, lang),
        name: pick(&state.profile.name, lang),
        role: pick(&state.profile.role, lang),
        location: pick(&state.profile.location, lang),
        bio: pick(&state.profile.bio, lang),
        email: state.profile.email.clone(),
        telegram: state.profile.telegram.clone(),
        telegram_url: state.profile.telegram_url.clone(),
        education_summary,
        featured_projects,
    };

    render_html(&tmpl)
}

/// `GET /projects` — SSR Projects page with HTMX M3 filter chips.
async fn projects_page(
    Query(query): Query<ProjectsQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let is_ms = lang == Lang::Ms;
    let category = query
        .category
        .as_deref()
        .and_then(ProjectCategory::from_code);
    let filtered = filter_projects_by_category(&state.projects, category);
    let projects: Vec<ProjectView> = filtered
        .iter()
        .map(|p| ProjectView::from_project(p, lang))
        .collect();

    let tmpl = ProjectsTemplate {
        lang_code: lang.as_code(),
        is_ms,
        active_nav: "projects",
        request_path: "/projects".to_owned(),
        page_title: if is_ms {
            "Projek".to_owned()
        } else {
            "Projects".to_owned()
        },
        page_description: pick(&state.profile.bio, lang),
        category_chips: build_category_chips(lang, category),
        projects,
    };

    render_html(&tmpl)
}

/// `GET /partials/projects` — HTMX partial returning filtered project cards.
async fn projects_partial(
    Query(query): Query<ProjectsQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let category = query
        .category
        .as_deref()
        .and_then(ProjectCategory::from_code);
    let filtered = filter_projects_by_category(&state.projects, category);
    let projects: Vec<ProjectView> = filtered
        .iter()
        .map(|p| ProjectView::from_project(p, lang))
        .collect();

    let tmpl = ProjectCardsPartial {
        is_ms: lang == Lang::Ms,
        projects,
    };

    render_html(&tmpl)
}

/// `GET /resume` — SSR Interactive & Printable Resume page.
async fn resume_page(
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let tmpl = ResumeTemplate::from_resume(&state.resume, lang);
    render_html(&tmpl)
}

/// `GET /contact` — SSR Contact page with Telegram, Email, GitHub & form.
async fn contact_page(
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let is_ms = lang == Lang::Ms;
    let tmpl = ContactTemplate {
        lang_code: lang.as_code(),
        is_ms,
        active_nav: "contact",
        request_path: "/contact".to_owned(),
        page_title: if is_ms {
            "Hubungi".to_owned()
        } else {
            "Contact".to_owned()
        },
        page_description: pick(&state.profile.bio, lang),
        email: state.profile.email.clone(),
        telegram: state.profile.telegram.clone(),
        telegram_url: state.profile.telegram_url.clone(),
        github: state.profile.github.clone(),
    };

    render_html(&tmpl)
}

/// `GET /lang/{code}` — sets `lang` cookie and redirects safely to `next`.
async fn switch_lang(Path(code): Path<String>, Query(query): Query<SwitchLangQuery>) -> Response {
    let lang = if code == "ms" { Lang::Ms } else { Lang::En };
    let next = query
        .next
        .filter(|p| p.starts_with('/') && !p.starts_with("//"))
        .unwrap_or_else(|| "/".to_owned());

    let cookie_val = format!(
        "lang={}; Path=/; Max-Age=31536000; SameSite=Lax",
        lang.as_code()
    );

    let mut response = Redirect::to(&next).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie_val) {
        response.headers_mut().insert(header::SET_COOKIE, val);
    }
    response
}

/// `GET /healthz` — liveness/readiness probe. Always returns HTTP 200.
async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

/// `GET /api/profile` — bilingual site profile. Supports `?lang=en|ms`.
async fn profile(
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let lang = lang_from_request(query.lang.as_deref(), &headers);

    Json(serde_json::json!({
        "lang": lang.as_code(),
        "name": pick(&state.profile.name, lang),
        "role": pick(&state.profile.role, lang),
        "location": pick(&state.profile.location, lang),
        "bio": pick(&state.profile.bio, lang),
        "email": state.profile.email,
        "telegram": state.profile.telegram,
        "telegram_url": state.profile.telegram_url,
        "github": state.profile.github,
    }))
}

/// `GET /api/projects` — bilingual project list with optional category filter.
async fn projects(
    Query(query): Query<ProjectsQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let lang = lang_from_request(query.lang.as_deref(), &headers);
    let category = query
        .category
        .as_deref()
        .and_then(ProjectCategory::from_code);
    let filtered = filter_projects_by_category(&state.projects, category);

    if category.is_none() && query.category.is_some() {
        warn!("Unknown project category requested; returning all projects");
    }

    let items: Vec<serde_json::Value> = filtered
        .iter()
        .map(|project| {
            serde_json::json!({
                "id": project.id,
                "title": pick(&project.title, lang),
                "description": pick(&project.description, lang),
                "category": match project.category {
                    ProjectCategory::All => "all",
                    ProjectCategory::CloudInfra => "cloud-infra",
                    ProjectCategory::Rust => "rust",
                    ProjectCategory::AiData => "ai-data",
                    ProjectCategory::Web => "web",
                },
                "role": pick(&project.role, lang),
                "stack": project.stack,
                "live_link": project.live_link,
                "repo_link": project.repo_link,
                "metrics": project.metrics,
            })
        })
        .collect();

    Json(serde_json::json!({
        "lang": lang.as_code(),
        "count": items.len(),
        "projects": items,
    }))
}
