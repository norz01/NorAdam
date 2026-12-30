use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Result};

use crate::build_worker_router;
use crate::contact::TelegramConfig;

fn read_telegram_config(env: &Env) -> Option<TelegramConfig> {
    let token = env
        .secret("TELEGRAM_BOT_TOKEN")
        .or_else(|_| env.var("TELEGRAM_BOT_TOKEN"))
        .ok()?
        .to_string();
    let chat_id = env
        .secret("TELEGRAM_CHAT_ID")
        .or_else(|_| env.var("TELEGRAM_CHAT_ID"))
        .ok()?
        .to_string();

    if token.trim().is_empty() || chat_id.trim().is_empty() {
        return None;
    }

    Some(TelegramConfig { token, chat_id })
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> Result<http::Response<axum::body::Body>> {
    console_error_panic_hook::set_once();

    let telegram = read_telegram_config(&env);
    let mut router = build_worker_router(telegram);
    Ok(router.call(req).await?)
}
