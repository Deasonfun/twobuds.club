[two buds]
https://twobuds.club/

Two buds tv based on: https://github.com/Fortyseven/ChannelSurf

## Rust + HTMX Rewrite

This branch replaces the Express/jQuery implementation with a Rust (`axum`) backend and HTMX-driven pages/fragments.

### Run

```bash
cargo run
```

The server listens on `http://0.0.0.0:3000` by default (override with `PORT`).

### Routes

- `GET /` — main Two Buds TV page (HTMX)
- `GET /getclips` — JSON array of video clip paths from `public/content/video/twobuds/`
- `GET /tv/interstitial` — HTMX fragment for the static snow transition (auto-advances to `/tv/next` after 750ms)
- `GET /tv/next` — HTMX fragment for the next shuffled clip with a random start timestamp and duration
- `GET /cubetime` — Cubetime page (HTMX)
- `GET /cubetime/play` — HTMX fragment that loads and plays the Cubetime video and audio
