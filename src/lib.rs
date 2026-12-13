pub mod contact;
pub mod data;
pub mod i18n;
pub mod routes;
pub mod templates;

use std::sync::Once;

use axum::Router;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::contact::RateLimiter;
use crate::data::ResumeData;
use crate::routes::{build_router, AppState};

static TRACING_INIT: Once = Once::new();

/// Initialize the global tracing subscriber exactly once. Safe to call from
/// multiple threads (e.g. parallel integration tests).
fn init_tracing() {
    TRACING_INIT.call_once(|| {
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
            )
            .with(tracing_subscriber::fmt::layer())
            .init();
    });
}

/// Build the fully configured Axum router with tracing and state.
pub fn build_app() -> Router {
    init_tracing();

    let resume = ResumeData::verified();
    let profile = resume.profile.clone();
    let projects = crate::data::all_projects();

    let state = AppState {
        profile,
        resume,
        projects,
        rate_limiter: RateLimiter::new(),
    };

    build_router(state)
}
