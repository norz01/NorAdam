use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::Json,
    routing::get,
    Router,
};
use serde::Deserialize;
use tracing::warn;

use crate::data::{filter_projects_by_category, ResumeData, SiteProfile};
use crate::i18n::{resolve_lang, Lang};

/// Application state shared across handlers.
#[derive(Clone)]
pub struct AppState {
    pub profile: SiteProfile,
    pub resume: ResumeData,
    pub projects: Vec<crate::data::Project>,
}

/// Query parameters for language-aware endpoints.
#[derive(Debug, Deserialize)]
pub struct LangQuery {
    pub lang: Option<String>,
}

/// Query parameters for the projects list endpoint.
#[derive(Debug, Deserialize)]
pub struct ProjectsQuery {
    pub lang: Option<String>,
    pub category: Option<String>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/api/profile", get(profile))
        .route("/api/projects", get(projects))
        .with_state(state)
}

/// `GET /healthz` — liveness/readiness probe. Always returns HTTP 200.
async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

/// `GET /api/profile` — bilingual site profile. Supports `?lang=en|ms`.
/// Invalid or missing `lang` safely defaults to English.
async fn profile(
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let lang = resolve_lang(
        query.lang.as_deref(),
        headers.get("cookie").and_then(|v| v.to_str().ok()),
    );

    let profile = match lang {
        Lang::En => serde_json::json!({
            "lang": "en",
            "name": state.profile.name.en,
            "role": state.profile.role.en,
            "location": state.profile.location.en,
            "bio": state.profile.bio.en,
            "email": state.profile.email,
            "telegram": state.profile.telegram,
            "telegram_url": state.profile.telegram_url,
            "github": state.profile.github,
        }),
        Lang::Ms => serde_json::json!({
            "lang": "ms",
            "name": state.profile.name.ms,
            "role": state.profile.role.ms,
            "location": state.profile.location.ms,
            "bio": state.profile.bio.ms,
            "email": state.profile.email,
            "telegram": state.profile.telegram,
            "telegram_url": state.profile.telegram_url,
            "github": state.profile.github,
        }),
    };

    Json(profile)
}

/// `GET /api/projects` — bilingual project list with optional category filter.
/// Supports `?lang=en|ms` and `?category=cloud-infra|rust|ai-data|web`.
/// Invalid category gracefully returns all projects (HTTP 200).
async fn projects(
    Query(query): Query<ProjectsQuery>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let lang = resolve_lang(
        query.lang.as_deref(),
        headers.get("cookie").and_then(|v| v.to_str().ok()),
    );

    let category = query
        .category
        .as_deref()
        .and_then(crate::data::ProjectCategory::from_code);

    let filtered = filter_projects_by_category(&state.projects, category);

    if category.is_none() && query.category.is_some() {
        warn!("Unknown project category requested; returning all projects");
    }

    let items: Vec<serde_json::Value> = filtered
        .iter()
        .map(|project| {
            let (title, description, role) = match lang {
                Lang::En => (&project.title.en, &project.description.en, &project.role.en),
                Lang::Ms => (&project.title.ms, &project.description.ms, &project.role.ms),
            };
            serde_json::json!({
                "id": project.id,
                "title": title,
                "description": description,
                "category": match project.category {
                    crate::data::ProjectCategory::All => "all",
                    crate::data::ProjectCategory::CloudInfra => "cloud-infra",
                    crate::data::ProjectCategory::Rust => "rust",
                    crate::data::ProjectCategory::AiData => "ai-data",
                    crate::data::ProjectCategory::Web => "web",
                },
                "role": role,
                "stack": project.stack,
                "live_link": project.live_link,
                "repo_link": project.repo_link,
                "metrics": project.metrics,
            })
        })
        .collect();

    Json(serde_json::json!({
        "lang": match lang {
            Lang::En => "en",
            Lang::Ms => "ms",
        },
        "count": items.len(),
        "projects": items,
    }))
}
