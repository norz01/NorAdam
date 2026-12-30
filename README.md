# NorAdam

Personal biodata, portfolio, and resume website for **Muhammad Nor Adam bin Ainoor (Nor Adam / `norz`)** — built with **Full-Stack Rust** (`Axum` + `Askama` SSR + `HTMX`) and **Google Material Design 3 (M3)**, ready for **Cloudflare Workers (Free Tier WASM)** as well as native Linux / Docker deployment.

## Highlights

- **Cloudflare Workers Free Tier Ready (`workers-rs` + Axum)**: Compiles directly to `wasm32-unknown-unknown` with `#[event(fetch)]`, embedded M3 CSS/JS assets, and edge Telegram Bot notifications.
- **Full-Stack Rust SSR + JSON APIs**: Serves Server-Side Rendered pages (`/`, `/projects`, `/resume`, `/contact`), HTMX partial filters (`/partials/projects`), and JSON endpoints (`/api/profile`, `/api/projects`, `/api/contact`, `/healthz`).
- **Google Material Design 3**: Deep Maroon (`#8B1E3F`) tonal seed with Light & Dark color roles, Navigation Rail on desktop, Bottom Navigation Bar on mobile, M3 Filter Chips, Snackbars, and `@media print` resume styling.
- **Bilingual (EN / BM Malaysia)**: Live language toggle (`/lang/en`, `/lang/ms`) persisted via cookie with natural Malaysian Bahasa Melayu copy.
- **Rust Contact Handler**: Server-side validation, honeypot spam guard, Telegram Bot forwarding (via `worker::Fetch` on Workers or `reqwest` on native), plus per-IP rate limiting and JSONL logging on native.

## Deploy to Cloudflare Workers (Free Tier)

### Prerequisites (Fish shell on CachyOS / Fedora)

```fish
rustup target add wasm32-unknown-unknown
cargo install worker-build
```

### Local Edge Preview & Deploy

```fish
npx wrangler login
npx wrangler dev
npx wrangler deploy
```

### Optional: Telegram Notifications on Contact Form

```fish
npx wrangler secret put TELEGRAM_BOT_TOKEN
npx wrangler secret put TELEGRAM_CHAT_ID
```

*(Recommended: add a free Cloudflare WAF Rate Limiting rule on `POST /api/contact` in the Cloudflare Dashboard.)*

## Local Native Development (Cargo)

```fish
cargo run
```

Open `http://127.0.0.1:3000`.

## Verification Commands

```fish
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --lib --target wasm32-unknown-unknown --release
```

## Contact

- **Telegram**: [@Norz_a](https://t.me/Norz_a)
- **Email**: `muhammadnoradamainoor@gmail.com`
- **GitHub**: [github.com/norz01](https://github.com/norz01)
