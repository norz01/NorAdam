# NorAdam

Personal biodata, portfolio, and resume website for **Muhammad Nor Adam bin Ainoor (Nor Adam / `norz`)** — built with **Full-Stack Rust** (`Axum` + `Askama` SSR + `HTMX`) and **Google Material Design 3 (M3)**.

## Highlights

- **Full-Stack Rust SSR + JSON APIs**: Single binary serving Server-Side Rendered pages (`/`, `/projects`, `/resume`, `/contact`), HTMX partial filters (`/partials/projects`), and JSON endpoints (`/api/profile`, `/api/projects`, `/api/contact`, `/healthz`).
- **Google Material Design 3**: Deep Maroon (`#8B1E3F`) tonal seed with Light & Dark color roles, Navigation Rail on desktop, Bottom Navigation Bar on mobile, M3 Filter Chips, Snackbars, and `@media print` resume styling.
- **Bilingual (EN / BM Malaysia)**: Live language toggle (`/lang/en`, `/lang/ms`) persisted via cookie with natural Malaysian Bahasa Melayu copy.
- **Rust Contact Handler**: Server-side validation, honeypot spam guard, in-memory per-IP rate limiting, local JSONL logging (`data/inquiries.jsonl`), and optional Telegram Bot notification forwarding.

## Quick Start (Local Development)

### Fish shell (CachyOS / Fedora)

```fish
git clone https://github.com/norz01/NorAdam.git
cd NorAdam
cargo run
```

Open `http://127.0.0.1:3000`.

### Optional Environment Variables

| Variable | Purpose | Default |
|---|---|---|
| `PORT` | HTTP listen port | `3000` |
| `TELEGRAM_BOT_TOKEN` | Forward contact form submissions to Telegram | *(unset — logs locally)* |
| `TELEGRAM_CHAT_ID` | Destination Telegram chat ID | *(unset)* |
| `NORADAM_INQUIRIES_PATH` | Path for local JSONL inquiry log | `data/inquiries.jsonl` |

## Verification Commands

```fish
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Deploy with Docker / Podman (Proxmox LXC + Cloudflare Tunnel)

```fish
podman build -t noradam:latest .
podman run -d --name noradam -p 3000:3000 \
  -e PORT=3000 \
  -v ./data:/app/data \
  noradam:latest
```

Point your Cloudflare Tunnel ingress rule to `http://127.0.0.1:3000`.

## Contact

- **Telegram**: [@Norz_a](https://t.me/Norz_a)
- **Email**: `muhammadnoradamainoor@gmail.com`
- **GitHub**: [github.com/norz01](https://github.com/norz01)
