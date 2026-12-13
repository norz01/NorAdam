use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use serde_json::Value;
use tower::ServiceExt;

use noradam::build_app;

async fn request(app: &axum::Router, uri: &str) -> Response {
    let req = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("valid request");
    app.clone()
        .oneshot(req)
        .await
        .expect("request should not fail")
}

async fn json_body(app: &axum::Router, uri: &str) -> Value {
    let response = request(app, uri).await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "unexpected status for {}",
        uri
    );
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("valid JSON body")
}

#[tokio::test]
async fn healthz_returns_ok() {
    let app = build_app();
    let response = request(&app, "/healthz").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value.get("status").and_then(|v| v.as_str()), Some("ok"));
}

#[tokio::test]
async fn profile_english_default() {
    let app = build_app();
    let body = json_body(&app, "/api/profile").await;
    assert_eq!(body.get("lang").and_then(|v| v.as_str()), Some("en"));
    assert_eq!(
        body.get("name").and_then(|v| v.as_str()),
        Some("Muhammad Nor Adam bin Ainoor")
    );
    assert_eq!(
        body.get("email").and_then(|v| v.as_str()),
        Some("muhammadnoradamainoor@gmail.com")
    );
    assert_eq!(
        body.get("telegram").and_then(|v| v.as_str()),
        Some("@Norz_a")
    );
}

#[tokio::test]
async fn profile_malaysian() {
    let app = build_app();
    let body = json_body(&app, "/api/profile?lang=ms").await;
    assert_eq!(body.get("lang").and_then(|v| v.as_str()), Some("ms"));
    assert_eq!(
        body.get("role").and_then(|v| v.as_str()),
        Some("Jurutera Cloud & Full-Stack Rust")
    );
    assert_eq!(
        body.get("location").and_then(|v| v.as_str()),
        Some("Besut, Terengganu, Malaysia")
    );
}

#[tokio::test]
async fn profile_invalid_lang_falls_back_to_english() {
    let app = build_app();
    let body = json_body(&app, "/api/profile?lang=fr").await;
    assert_eq!(body.get("lang").and_then(|v| v.as_str()), Some("en"));
    assert_eq!(
        body.get("name").and_then(|v| v.as_str()),
        Some("Muhammad Nor Adam bin Ainoor")
    );
}

#[tokio::test]
async fn profile_invalid_cookie_falls_back_to_english() {
    let app = build_app();
    let req = Request::builder()
        .uri("/api/profile")
        .header("cookie", "lang=fr; theme=dark")
        .body(Body::empty())
        .expect("valid request");
    let response = app
        .clone()
        .oneshot(req)
        .await
        .expect("request should not fail");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value.get("lang").and_then(|v| v.as_str()), Some("en"));
}

#[tokio::test]
async fn projects_all() {
    let app = build_app();
    let body = json_body(&app, "/api/projects").await;
    let count = body.get("count").and_then(|v| v.as_u64()).unwrap();
    assert!(count > 0, "should return at least one project");
    assert_eq!(body.get("lang").and_then(|v| v.as_str()), Some("en"));
    let projects = body.get("projects").and_then(|v| v.as_array()).unwrap();
    assert!(!projects.is_empty());
}

#[tokio::test]
async fn projects_category_filter() {
    let app = build_app();
    let body = json_body(&app, "/api/projects?category=rust&lang=en").await;
    let projects = body.get("projects").and_then(|v| v.as_array()).unwrap();
    assert!(!projects.is_empty());
    for project in projects {
        let cat = project.get("category").and_then(|v| v.as_str()).unwrap();
        assert_eq!(cat, "rust");
    }
}

#[tokio::test]
async fn projects_category_ms() {
    let app = build_app();
    let body = json_body(&app, "/api/projects?category=cloud-infra&lang=ms").await;
    let projects = body.get("projects").and_then(|v| v.as_array()).unwrap();
    assert!(!projects.is_empty());
    assert_eq!(body.get("lang").and_then(|v| v.as_str()), Some("ms"));
}

#[tokio::test]
async fn projects_invalid_category_returns_all() {
    let app = build_app();
    let all = json_body(&app, "/api/projects").await;
    let all_count = all.get("count").and_then(|v| v.as_u64()).unwrap();

    let body = json_body(&app, "/api/projects?category=unknown").await;
    let count = body.get("count").and_then(|v| v.as_u64()).unwrap();
    assert_eq!(count, all_count, "invalid category returns all projects");
}

async fn text_body(app: &axum::Router, uri: &str) -> String {
    let response = request(app, uri).await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "unexpected status for {uri}"
    );
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    String::from_utf8(bytes.to_vec()).expect("valid utf8 html")
}

#[tokio::test]
async fn ssr_home_renders_en_and_ms() {
    let app = build_app();
    let en = text_body(&app, "/").await;
    assert!(en.contains("Muhammad Nor Adam bin Ainoor"));
    assert!(en.contains("@Norz_a"));
    assert!(en.contains("muhammadnoradamainoor@gmail.com"));
    assert!(!en.contains("adamainoor24@gmail.com"));

    let ms = text_body(&app, "/?lang=ms").await;
    assert!(ms.contains("Biodata &amp; Bidang Fokus"));
    assert!(ms.contains("Projek Pilihan"));
}

#[tokio::test]
async fn ssr_projects_and_htmx_partial_filter() {
    let app = build_app();
    let page = text_body(&app, "/projects").await;
    assert!(page.contains("hx-get=\"/partials/projects"));

    let rust_partial = text_body(&app, "/partials/projects?category=rust&lang=en").await;
    assert!(rust_partial.contains("MCRustLauncher"));
    assert!(rust_partial.contains("9router-rust"));
}

#[tokio::test]
async fn ssr_resume_and_contact_render() {
    let app = build_app();
    let resume = text_body(&app, "/resume?lang=ms").await;
    assert!(resume.contains("Cetak / Simpan PDF"));
    assert!(resume.contains("TVETMARA Besut"));
    assert!(resume.contains("RunCloud"));

    let contact = text_body(&app, "/contact?lang=en").await;
    assert!(contact.contains("hx-post=\"/api/contact\""));
    assert!(contact.contains("@Norz_a"));
    assert!(contact.contains("muhammadnoradamainoor@gmail.com"));
}

#[tokio::test]
async fn switch_lang_sets_cookie_and_redirects_safely() {
    let app = build_app();
    let response = request(&app, "/lang/ms?next=/resume").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok()),
        Some("/resume")
    );
    let cookie = response
        .headers()
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(cookie.contains("lang=ms"));

    // Open redirect attempt must fall back to "/"
    let unsafe_resp = request(&app, "/lang/en?next=//evil.example").await;
    assert_eq!(
        unsafe_resp
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok()),
        Some("/")
    );
}

async fn post_contact(app: &axum::Router, ip: &str, body: &str) -> Response {
    let req = Request::builder()
        .method("POST")
        .uri("/api/contact")
        .header("content-type", "application/x-www-form-urlencoded")
        .header("cf-connecting-ip", ip)
        .body(Body::from(body.to_owned()))
        .expect("valid post request");
    app.clone()
        .oneshot(req)
        .await
        .expect("post request should not fail")
}

#[tokio::test]
async fn contact_valid_submission_succeeds_in_ms() {
    let app = build_app();
    let resp = post_contact(
        &app,
        "203.0.113.10",
        "name=Ali&contact=%40ali_dev&message=Assalamualaikum+nak+bincang+projek+Rust&lang=ms",
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("read body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(html.contains("md-alert--success"));
    assert!(html.contains("Terima kasih"));
}

#[tokio::test]
async fn contact_rejects_short_message_with_400() {
    let app = build_app();
    let resp = post_contact(
        &app,
        "203.0.113.11",
        "name=Ali&contact=ali%40example.com&message=hi&lang=en",
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("read body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(html.contains("md-alert--error"));
}

#[tokio::test]
async fn contact_honeypot_silently_accepts() {
    let app = build_app();
    let resp = post_contact(
        &app,
        "203.0.113.12",
        "name=Bot&contact=bot%40spam.invalid&message=spam&website=https://spam.invalid&lang=en",
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn contact_rate_limits_excess_bursts() {
    let app = build_app();
    let ip = "203.0.113.99";
    for _ in 0..5 {
        let resp = post_contact(
            &app,
            ip,
            "name=Tester&contact=test%40example.com&message=Hello+world+testing+burst&lang=en",
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
    }
    let blocked = post_contact(
        &app,
        ip,
        "name=Tester&contact=test%40example.com&message=Sixth+message+blocked&lang=en",
    )
    .await;
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}
