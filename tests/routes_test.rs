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
