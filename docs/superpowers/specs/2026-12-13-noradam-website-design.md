# NorAdam Personal Website — Design Specification

Date: 2026-12-13
Owner: Muhammad Nor Adam bin Ainoor (Nor Adam / `norz`)
Repository: `https://github.com/norz01/NorAdam.git`

## 1. Intent & Why

Build a fast, credible, shareable personal website covering Nor Adam's biodata, portfolio, resume, and technical profile. The site is designed for a general audience (recruiters, lecturers, collaborators, clients, and peers) with one primary goal: **make visitors genuinely interested in his real engineering work and compel them to reach out via Telegram or Email**.

## 2. Goals, Non-Goals & Anti-Goals

### Goals
- **Full-Stack Rust Core**: Single-binary Rust web application using **Axum + Askama + Tokio + Serde** serving SSR HTML pages, HTMX fragments, and JSON APIs (`/api/profile`, `/api/projects`, `/api/contact`, `/healthz`).
- **Google Material Design 3 (M3)**: Authentic M3 visual system built with clean CSS tokens (color roles, tonal elevation surfaces, M3 typography scale, rounded corner tokens, filter chips, state layers, responsive Navigation Rail on desktop + Navigation Bar on mobile, Light & Dark mode).
- **Bilingual (EN / BM Malaysia)**: Live language toggle (`English` / `Bahasa Melayu`) persisted via cookie and URL query (`?lang=en|ms`), using natural Malaysian Bahasa Melayu (keeping standard English tech terms as-is, zero Indonesian lexical drift).
- **Concrete Proof of Work**: Highlight real, verifiable work — TVETMARA Besut FYP Dashboard, MCRustLauncher (Dioxus 0.7), 9router-rust, Proxmox VE / Tesla T4 GPU Homelab, WSMB 2026 Silver Medal, iCompEx 2026 Bronze Medal, RunCloud Advanced & 6x Cisco certifications, and UNION IV.
- **Effortless Contact Conversion**: Prominent Email (`muhammadnoradamainoor@gmail.com`) and Telegram (`@Norz_a`) actions on every key section, plus an interactive Axum-powered quick message form with optional Telegram Bot webhook delivery.
- **Printable Resume**: Dedicated `/resume` view with `@media print` styling for clean browser PDF export.

### Non-Goals
- No external database dependency (PostgreSQL/MongoDB) for portfolio content; structured typed Rust data keeps deployment self-contained.
- No CMS admin panel or user login system.
- No exposure of private identifiers (matrix number, old email `adamainoor24@gmail.com`, phone number, or home street address).

### Anti-Goals
- **Zero AI-Slop Copy**: No generic buzzwords ("passionate tech enthusiast", "cutting-edge", "leveraging", "delve into", "testament to"). Every description cites concrete tools, roles, and outcomes.
- **Zero Generic Dark-Neon Template Aesthetics**: Must read unmistakably as tactile, modern Google Material Design 3.

## 3. Architecture & Approaches Considered

1. **Axum SSR + Askama Templates + Material Design 3 CSS + HTMX/light JS** *(Selected)*
   - Fast SSR first paint, zero WASM payload overhead, clean SEO, single-binary Proxmox LXC / Cloudflare Tunnel deployment, and ideal separation for crafting crisp M3 CSS/HTML with OpenCode (`antislop-ui`).
2. **Dioxus 0.7 Fullstack (SSR + WASM) + M3 CSS** *(Not selected)*
   - Shares stack with `MCRustLauncher`, but introduces WASM bundle overhead, `dx` CLI/target setup, and slower iteration for a content-forward portfolio.
3. **Axum API + SvelteKit Frontend** *(Not selected)*
   - Dual toolchain (Node + Cargo) adds build complexity and feels less unified as a full-stack Rust project.

## 4. Information Architecture & Pages

- `/` — **Home / Overview**:
  - M3 Hero surface with name, role, location (Besut, Terengganu, Malaysia), verified credential chips (WSMB 2026 Silver, iCompEx 2026 Bronze, RunCloud Advanced), and primary CTAs (Telegram, Email, Resume).
  - Quick BioData & Focus Areas cards (Cloud & Homelab, Full-Stack Rust, AI/ML Systems, Web Platforms).
  - Featured Projects preview (top 4) with link to full portfolio.
  - Contact strip.
- `/projects` — **Portfolio**:
  - HTMX-powered M3 Filter Chips (`All`, `Cloud & Infra`, `Rust`, `AI & Data`, `Web`) hitting `/partials/projects?category=...&lang=...`.
  - Project cards with architecture tags, role, concrete metrics/outcomes, and live/repo links where public.
- `/resume` — **Interactive & Printable Resume**:
  - Education (TVETMARA Besut, Diploma Teknologi Komputer — Komputasi Awan, expected July 2027).
  - Achievements (WSMB 2026 Silver Medal — Cloud Computing; iCompEx 2026 Bronze Medal — *SMARTGUARD AI-IOT*).
  - Certifications (RunCloud Certified Professional Cloud Practitioner Advanced; 6x Cisco Networking Academy).
  - Experience & Leadership (FYP Group Leader; Account Executive at UNION IV Multi-Service Solutions).
  - Technical Skills grouped cleanly by domain.
  - Print / Save PDF button with clean `@media print` layout.
- `/contact` — **Contact Hub**:
  - Direct M3 cards for Telegram (`@Norz_a`), Email (`muhammadnoradamainoor@gmail.com` with one-click copy), and GitHub (`norz01`).
  - Quick Message Form (`POST /api/contact`) with server-side Rust validation, basic rate limiting, honeypot spam trap, and optional Telegram Bot notification (`TELEGRAM_BOT_TOKEN` + `TELEGRAM_CHAT_ID`) with graceful local JSONL fallback.

## 5. Visual Design Decisions (Material Design 3)

- **Color Seed (Default Proposal)**: Deep Maroon (`#8B1E3F`) tonal palette (matching Nor Adam's existing `Resume_NorAdam_v2.pdf` identity) across M3 Light and Dark color roles.
- **Typography**: `Plus Jakarta Sans` (display/headings), `Inter` or `Roboto` (body), `JetBrains Mono` (tech chips/code badges).
- **Avatar**: Clean M3 monogram emblem (`NA`) by default, easily swappable with a real photo at `static/img/avatar.webp` (no AI-generated face).
- **Accessibility & Responsiveness**: Semantic HTML, keyboard-accessible controls, WCAG AA contrast in both Light and Dark themes, mobile-first layout with M3 Bottom Navigation Bar (`< 768px`) and Navigation Rail (`>= 768px`).

## 6. Phased Delivery & GitHub Workflow

- **Phase 1**: Install Rust toolchain (`rustup`), scaffold `NorAdam` Axum + Askama project, bilingual data layer (`en`/`ms`), core routes, unit tests → commit & push to `norz01/NorAdam`.
- **Phase 2**: Build Material Design 3 CSS token system, responsive layouts, all pages (`/`, `/projects`, `/resume`, `/contact`), theme switcher, HTMX filtering via OpenCode (`antislop-ui`, `antislop-copywriting`) → commit & push.
- **Phase 3**: Implement `POST /api/contact` (validation, rate limit, Telegram Bot webhook + fallback), print stylesheet, `Dockerfile` + `README.md`, `cargo clippy -- -D warnings`, `cargo test`, browser verification, anti-slop audit → commit & push.

## 7. Open Constraints / Builder Calls

- **Rust Toolchain**: Will install `rustup` in this sandbox VM during Phase 1 so `cargo check`, `cargo test`, and `cargo clippy` run locally.
- **GitHub Push Credentials**: No SSH key or GitHub token is currently configured in this VM; pushing to `https://github.com/norz01/NorAdam.git` requires a GitHub Personal Access Token (PAT) with `repo` scope once ready to push.
