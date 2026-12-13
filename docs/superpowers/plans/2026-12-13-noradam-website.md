# NorAdam Personal Website Implementation Plan

> **For agentic workers:** Execute task-by-task using OpenCode (`opencode v2.4.2` with `antislop` skills) and local Rust verification (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and verify the bilingual (EN/BM Malaysia) full-stack Rust personal website for Muhammad Nor Adam bin Ainoor (Nor Adam / `norz`) using Axum SSR, Askama templates, HTMX, and Google Material Design 3 CSS, delivered in 3 clean Git phases targeting `https://github.com/norz01/NorAdam.git`.

**Architecture:** Single-binary Rust web server (`Axum 0.8` + `Askama` + `Tokio` + `Serde`) serving SSR HTML pages, HTMX partial fragments, and JSON APIs (`/api/profile`, `/api/projects`, `/api/contact`, `/healthz`). All portfolio/resume data is strongly typed in Rust with compile-time bilingual support (`Lang::En` / `Lang::Ms`), paired with a hand-crafted Google Material Design 3 CSS token system (`Deep Maroon #8B1E3F` seed, Light & Dark mode, Navigation Rail + Mobile Bottom Bar, `@media print` resume).

**Tech Stack:** Rust (stable, edition 2021), Axum 0.8, Askama 0.12+, Tokio, Tower-HTTP, Serde, Reqwest (for optional Telegram Bot webhook), Tracing, Material Design 3 CSS, HTMX 2.x, OpenCode `v2.4.2`.

**Spec:** `docs/superpowers/specs/2026-12-13-noradam-website-design.md`

## Global Constraints
- Public contact channels ONLY: Email `muhammadnoradamainoor@gmail.com`, Telegram `@Norz_a` (`https://t.me/Norz_a`), GitHub `https://github.com/norz01`.
- Never expose old email (`adamainoor24@gmail.com`), matrix number (`DFK240714`), phone number, or home street address.
- Natural Malaysian Bahasa Melayu (preserve English tech terms like `server`, `cloud`, `dashboard`, `deploy`, `backend`, `link`, `file`; zero Indonesian drift).
- Zero AI-slop copywriting (`antislop-copywriting`) and zero generic neon-dark template aesthetics (`antislop-ui`).
- All Rust code must pass `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
- No `.unwrap()` in production request handlers; use typed errors and `Result`.

## Review Focus
1. **Invalid or unknown `lang` query/cookie value** (e.g. `?lang=fr` or malformed cookie) -> must cleanly default to `Lang::En` without panicking.
2. **Invalid project category filter** (e.g. `/partials/projects?category=unknown`) -> must gracefully return all projects or empty state with HTTP 200.
3. **Contact form empty/oversized/malformed fields or honeypot filled** -> must return HTTP 400 (or silent 200 honeypot drop) with clear localized EN/BM feedback, never 500.
4. **Rapid contact form spam from same client** -> in-memory rate limiter rejects excess bursts with HTTP 429 and localized message.
5. **Missing `TELEGRAM_BOT_TOKEN` / `TELEGRAM_CHAT_ID` env vars** -> `POST /api/contact` must still succeed by logging submission to local JSONL (`data/inquiries.jsonl`) without failing.

---

### Phase 1: Foundation, Rust Core & Typed Bilingual Data Layer

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `README.md`
- Create: `src/main.rs`, `src/lib.rs`, `src/i18n.rs`, `src/data.rs`, `src/routes.rs`
- Create: `tests/routes_test.rs`

**Interfaces:**
- Produces: `Lang` enum (`En`, `Ms`, `from_query_and_cookie`), `SiteProfile`, `Project`, `ProjectCategory`, `ResumeData`, `build_router(state: AppState) -> Router`.

- [ ] **Step 1:** Install Rust toolchain (`rustup` stable with `clippy` and `rustfmt`) in `$HOME/.cargo` & `$HOME/.rustup`.
- [ ] **Step 2:** Initialize Git repository (`main` branch, `origin https://github.com/norz01/NorAdam.git`) and commit initial docs/README.
- [ ] **Step 3:** Create `Cargo.toml` and core Rust modules (`src/i18n.rs`, `src/data.rs`, `src/routes.rs`, `src/lib.rs`, `src/main.rs`) with full verified bilingual EN/BM profile, projects, education, achievements, certifications, skills, and JSON APIs (`/healthz`, `/api/profile`, `/api/projects`).
- [ ] **Step 4:** Write integration tests in `tests/routes_test.rs` covering `/healthz`, `/api/profile`, `/api/projects`, `?lang=ms`, `?lang=invalid`, and category filtering.
- [ ] **Step 5:** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
- [ ] **Step 6:** Commit Phase 1 (`feat: initialize Axum full-stack Rust core and bilingual data layer`).

---

### Phase 2: Google Material Design 3 UI & Full SSR Pages (via OpenCode)

**Files:**
- Create: `static/css/m3.css`, `static/js/app.js`
- Create: `templates/base.html`, `templates/home.html`, `templates/projects.html`, `templates/partials/project_cards.html`, `templates/resume.html`, `templates/contact.html`
- Modify: `src/routes.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `Lang`, `SiteProfile`, `Project`, `ResumeData` from Phase 1.
- Produces: SSR routes `/`, `/projects`, `/partials/projects`, `/resume`, `/contact`, static file serving `/static/*`, language toggle cookie endpoint `/lang/:code`.

- [ ] **Step 1:** Invoke OpenCode (`opencode run` with `antislop-ui` and `antislop-copywriting`) to craft the Google Material Design 3 CSS token system (`static/css/m3.css` with Deep Maroon `#8B1E3F` Light & Dark roles, M3 typography, tonal surfaces, Navigation Rail + Mobile Bottom Bar, `@media print` resume styles) and `static/js/app.js` (theme toggle, copy-to-clipboard, subtle M3 ripple/state).
- [ ] **Step 2:** Build Askama SSR templates (`base.html`, `home.html`, `projects.html`, `partials/project_cards.html`, `resume.html`, `contact.html`) wired cleanly into `src/routes.rs` with zero AI-slop copy and full EN/BM support.
- [ ] **Step 3:** Expand `tests/routes_test.rs` to assert HTTP 200 and key localized content on `/`, `/projects`, `/partials/projects`, `/resume`, `/contact`, and `/lang/ms`.
- [ ] **Step 4:** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
- [ ] **Step 5:** Commit Phase 2 (`feat: add Material Design 3 UI, bilingual SSR pages, and HTMX filtering`).

---

### Phase 3: Contact Backend, Deployment & Final Verification

**Files:**
- Create: `src/contact.rs`, `Dockerfile`, `.dockerignore`
- Modify: `src/routes.rs`, `src/lib.rs`, `README.md`, `tests/routes_test.rs`

**Interfaces:**
- Produces: `POST /api/contact` (JSON or HTMX HTML partial), `ContactSubmission`, `RateLimiter`, optional Telegram Bot webhook forwarder + JSONL fallback.

- [ ] **Step 1:** Implement `src/contact.rs` with strict validation (name, email, message length, honeypot), per-IP in-memory rate limiter, local JSONL persistence, and optional Telegram Bot API notification.
- [ ] **Step 2:** Wire `POST /api/contact` into `src/routes.rs` returning localized HTMX M3 snackbar/card feedback (or JSON if `Accept: application/json`).
- [ ] **Step 3:** Add tests in `tests/routes_test.rs` for valid submission, invalid input (400), honeypot silent drop, and rate limiting (429).
- [ ] **Step 4:** Add multi-stage `Dockerfile`, `.dockerignore`, and comprehensive `README.md` (local dev, Fish shell commands, Proxmox LXC + Cloudflare Tunnel deployment).
- [ ] **Step 5:** Run full verification suite (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, start live server and curl/verify rendered pages in EN & BM, run anti-slop copy audit).
- [ ] **Step 6:** Commit Phase 3 (`feat: add Rust contact handler, Docker deploy config, and final verification`).
