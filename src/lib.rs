pub mod contact;
pub mod data;
pub mod i18n;
pub mod routes;
pub mod templates;

#[cfg(target_arch = "wasm32")]
mod worker_entry;

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Once;

use axum::Router;
#[cfg(not(target_arch = "wasm32"))]
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::contact::{RateLimiter, TelegramConfig};
use crate::data::ResumeData;
use crate::routes::{build_router, AppState};

#[cfg(not(target_arch = "wasm32"))]
static TRACING_INIT: Once = Once::new();

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
fn env_telegram_config() -> Option<TelegramConfig> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN").ok()?;
    let chat_id = std::env::var("TELEGRAM_CHAT_ID").ok()?;
    if token.trim().is_empty() || chat_id.trim().is_empty() {
        return None;
    }
    Some(TelegramConfig { token, chat_id })
}

/// Build the fully configured native Axum router with tracing and state.
#[cfg(not(target_arch = "wasm32"))]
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
        telegram: env_telegram_config(),
    };

    build_router(state)
}

/// Build the Axum router for Cloudflare Workers (`wasm32`) with optional Telegram secrets.
#[cfg(target_arch = "wasm32")]
pub fn build_worker_router(telegram: Option<TelegramConfig>) -> Router {
    let resume = ResumeData::verified();
    let profile = resume.profile.clone();
    let projects = crate::data::all_projects();

    let state = AppState {
        profile,
        resume,
        projects,
        rate_limiter: RateLimiter::new(),
        telegram,
    };

    build_router(state)
}
