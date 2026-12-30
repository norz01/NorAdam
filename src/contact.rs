#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    Form,
};
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use tokio::io::AsyncWriteExt;
use tracing::{info, warn};

use crate::i18n::{resolve_lang, Lang};
use crate::routes::AppState;

/// Optional Telegram Bot credentials used to forward contact form inquiries.
#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub token: String,
    pub chat_id: String,
}

#[cfg(not(target_arch = "wasm32"))]
const RATE_WINDOW: Duration = Duration::from_secs(600);
#[cfg(not(target_arch = "wasm32"))]
const MAX_REQUESTS_PER_WINDOW: usize = 5;

/// In-memory sliding-window rate limiter keyed by client IP / header.
///
/// On Cloudflare Workers (`wasm32`), edge WAF rate limiting handles request throttling
/// because Worker isolates are ephemeral.
#[derive(Debug, Clone, Default)]
pub struct RateLimiter {
    #[cfg(not(target_arch = "wasm32"))]
    buckets: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
}

impl RateLimiter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record an attempt for `key` and return `true` if allowed, `false` if rate-limited.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn check_and_record(&self, key: &str) -> bool {
        let now = Instant::now();
        let mut map = self.buckets.lock().expect("rate limiter mutex poisoned");
        let entry = map.entry(key.to_owned()).or_default();
        entry.retain(|&ts| now.duration_since(ts) < RATE_WINDOW);
        if entry.len() >= MAX_REQUESTS_PER_WINDOW {
            return false;
        }
        entry.push(now);
        true
    }

    #[cfg(target_arch = "wasm32")]
    pub fn check_and_record(&self, _key: &str) -> bool {
        true
    }
}

/// Incoming form payload from `POST /api/contact`.
#[derive(Debug, Deserialize)]
pub struct ContactForm {
    pub name: String,
    pub contact: String,
    pub message: String,
    #[serde(default)]
    pub lang: Option<String>,
    /// Hidden honeypot field; legitimate users leave this empty.
    #[serde(default)]
    pub website: String,
}

#[derive(Debug, Serialize)]
struct StoredInquiry {
    timestamp_unix: u64,
    name: String,
    contact: String,
    message: String,
    lang: String,
}

fn client_key(headers: &HeaderMap) -> String {
    for header_name in ["cf-connecting-ip", "x-forwarded-for", "x-real-ip"] {
        if let Some(val) = headers.get(header_name).and_then(|v| v.to_str().ok()) {
            if let Some(first) = val
                .split(',')
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return first.to_owned();
            }
        }
    }
    "local".to_owned()
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("application/json"))
}

fn feedback_response(status: StatusCode, ok: bool, message: &str, as_json: bool) -> Response {
    if as_json {
        return (
            status,
            Json(serde_json::json!({
                "ok": ok,
                "message": message,
            })),
        )
            .into_response();
    }

    let (class, icon) = if ok {
        ("md-alert md-alert--success", "check_circle")
    } else {
        ("md-alert md-alert--error", "error")
    };

    let escaped = escape_html(message);
    let html = format!(
        r#"<div class="{class}" role="status"><span class="material-symbols-outlined">{icon}</span><div>{escaped}</div></div>"#
    );
    (status, Html(html)).into_response()
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(not(target_arch = "wasm32"))]
async fn append_inquiry_jsonl(path: &Path, inquiry: &StoredInquiry) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let mut line = serde_json::to_string(inquiry)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    line.push('\n');

    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await?;
    file.write_all(line.as_bytes()).await
}

#[cfg(not(target_arch = "wasm32"))]
async fn forward_to_telegram(cfg: &TelegramConfig, inquiry: &StoredInquiry) {
    let text = format!(
        "New NorAdam Website Inquiry\nName: {}\nContact: {}\nLang: {}\n\n{}",
        inquiry.name, inquiry.contact, inquiry.lang, inquiry.message
    );
    let url = format!("https://api.telegram.org/bot{}/sendMessage", cfg.token);
    let client = reqwest::Client::new();
    match client
        .post(url)
        .json(&serde_json::json!({
            "chat_id": cfg.chat_id,
            "text": text,
        }))
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            info!("Forwarded inquiry to Telegram Bot");
        }
        Ok(resp) => {
            warn!(status = %resp.status(), "Telegram Bot webhook returned non-success status");
        }
        Err(err) => {
            warn!(error = %err, "Failed to forward inquiry to Telegram Bot");
        }
    }
}

#[cfg(target_arch = "wasm32")]
async fn forward_to_telegram(cfg: &TelegramConfig, inquiry: &StoredInquiry) {
    let text = format!(
        "New NorAdam Website Inquiry\nName: {}\nContact: {}\nLang: {}\n\n{}",
        inquiry.name, inquiry.contact, inquiry.lang, inquiry.message
    );
    let url = format!("https://api.telegram.org/bot{}/sendMessage", cfg.token);
    let payload = serde_json::json!({
        "chat_id": cfg.chat_id,
        "text": text,
    })
    .to_string();

    let headers = worker::Headers::new();
    let _ = headers.set("content-type", "application/json");

    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post)
        .with_headers(headers)
        .with_body(Some(payload.into()));

    match worker::Request::new_with_init(&url, &init) {
        Ok(req) => match worker::Fetch::Request(req).send().await {
            Ok(resp) if (200..300).contains(&resp.status_code()) => {
                info!("Forwarded inquiry to Telegram Bot from Cloudflare Worker");
            }
            Ok(resp) => {
                warn!(
                    status = resp.status_code(),
                    "Telegram Bot webhook returned non-success status"
                );
            }
            Err(err) => {
                warn!(error = ?err, "Failed to forward inquiry to Telegram Bot");
            }
        },
        Err(err) => {
            warn!(error = ?err, "Failed to construct Telegram Bot request");
        }
    }
}

/// `POST /api/contact` — validates, rate-limits, persists (native), and forwards to Telegram if configured.
#[cfg_attr(target_arch = "wasm32", worker::send)]
pub async fn submit_contact(
    headers: HeaderMap,
    State(state): State<AppState>,
    Form(form): Form<ContactForm>,
) -> Response {
    let lang = resolve_lang(
        form.lang.as_deref(),
        headers.get(header::COOKIE).and_then(|v| v.to_str().ok()),
    );
    let as_json = wants_json(&headers);

    // Silent drop if hidden honeypot field was populated by a bot.
    if !form.website.trim().is_empty() {
        let msg = match lang {
            Lang::En => "Message received. Thank you for reaching out.",
            Lang::Ms => "Mesej diterima. Terima kasih kerana menghubungi saya.",
        };
        return feedback_response(StatusCode::OK, true, msg, as_json);
    }

    let key = client_key(&headers);
    if !state.rate_limiter.check_and_record(&key) {
        let msg = match lang {
            Lang::En => "Too many messages sent recently. Please try again in a few minutes or message @Norz_a on Telegram.",
            Lang::Ms => "Terlalu banyak mesej dihantar dalam masa singkat. Sila cuba lagi sebentar nanti atau terus chat @Norz_a di Telegram.",
        };
        return feedback_response(StatusCode::TOO_MANY_REQUESTS, false, msg, as_json);
    }

    let name = form.name.trim();
    let contact = form.contact.trim();
    let message = form.message.trim();

    if name.is_empty() || name.chars().count() > 100 {
        let msg = match lang {
            Lang::En => "Please enter a valid name (1–100 characters).",
            Lang::Ms => "Sila masukkan nama yang sah (1–100 aksara).",
        };
        return feedback_response(StatusCode::BAD_REQUEST, false, msg, as_json);
    }

    if contact.chars().count() < 3 || contact.chars().count() > 140 {
        let msg = match lang {
            Lang::En => "Please provide a valid email address or Telegram handle.",
            Lang::Ms => "Sila masukkan alamat email atau username Telegram yang sah.",
        };
        return feedback_response(StatusCode::BAD_REQUEST, false, msg, as_json);
    }

    if message.chars().count() < 5 || message.chars().count() > 2000 {
        let msg = match lang {
            Lang::En => "Please write a message between 5 and 2,000 characters.",
            Lang::Ms => "Sila tulis mesej antara 5 hingga 2,000 aksara.",
        };
        return feedback_response(StatusCode::BAD_REQUEST, false, msg, as_json);
    }

    #[cfg(not(target_arch = "wasm32"))]
    let timestamp_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    #[cfg(target_arch = "wasm32")]
    let timestamp_unix = worker::Date::now().as_millis() / 1000;

    let inquiry = StoredInquiry {
        timestamp_unix,
        name: name.to_owned(),
        contact: contact.to_owned(),
        message: message.to_owned(),
        lang: lang.as_code().to_owned(),
    };

    #[cfg(not(target_arch = "wasm32"))]
    {
        let log_path: PathBuf = std::env::var("NORADAM_INQUIRIES_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data/inquiries.jsonl"));

        if let Err(err) = append_inquiry_jsonl(&log_path, &inquiry).await {
            warn!(error = %err, "Failed to persist inquiry locally");
        }
    }

    if let Some(cfg) = state.telegram.as_ref() {
        forward_to_telegram(cfg, &inquiry).await;
    }

    info!(sender = %inquiry.name, "Accepted contact inquiry");

    let msg = match lang {
        Lang::En => "Thanks! Your message has been received. For an even faster reply, feel free to ping @Norz_a on Telegram.",
        Lang::Ms => "Terima kasih! Mesej anda telah diterima. Untuk balasan lebih pantas, boleh terus ping @Norz_a di Telegram.",
    };
    feedback_response(StatusCode::OK, true, msg, as_json)
}
