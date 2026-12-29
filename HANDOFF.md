# FloresOps Torrent — Project Handoff

## Project Info
- **Project Name:** FloresOps Torrent
- **Repo:** https://github.com/timothydaveflores-cloud/floresops-torrent
- **Current Version / Milestone:** v0.2 — Live progress stats + olive/charcoal/amber UI theme
- **Language / Stack:** Rust (Axum, librqbit, reqwest, tokio, tower-http) + HTML/CSS/JS frontend
- **Platform:** Windows only

## Collaboration Rules
- **Builder:** Vibe coder (prefers strict step-by-step / baby steps, one command at a time)
- **AI Assistant:** DeepSeek (append any other LLM that helps here, e.g. DeepSeek, Claude, ChatGPT)
- **Git Workflow:** Commit and push to GitHub at every milestone, and update this `HANDOFF.md`
- **Log Order:** Newest milestone logs go at the top right below this section; older logs get pushed down.

## Roadmap / Agenda
- [ ] **Choose download/save location** (currently hardcoded to `./downloads`; add folder picker / custom save path)
- [ ] Search across public indexers
- [ ] Library persistence (SQLite) & metadata/posters
- [ ] FFmpeg transcoding for non-browser-native codecs (MKV/x265/etc.)
- [ ] Tauri `.exe` desktop packaging (optional later)

---

## Milestone Logs (Newest First)

### v0.2 — Live Progress Stats + Olive/Charcoal/Amber UI Theme
- **Status:** Working (commit/push after save)
- **What works:**
  - Progress bar and stats now update live (e.g. `55.8% • 68.8 MB / 123.3 MB`) using `/rqbit/torrents?with_stats=true` with fallback `/rqbit/torrents/{id}/stats/v1`.
  - State tag (`LIVE`, etc.) normalized from `librqbit` state object/string.
  - Redesigned UI theme: olive green (`#7f9650`), charcoal/near-black neutrals (`#0b0d0a`, `#151912`), muted sand/off-white metadata (`#dedac9`, `#9b9888`), high-contrast amber/rust accent (`#e67a35`) for START button, Play buttons, and status tags.
- **Fixes:**
  - `0.0 B / 0.0 B • unknown` progress fixed in `static/app.js` by requesting stats and normalizing state values.
- **Known Issues / Next Up:**
  - Save location is still fixed to `./downloads` — needs custom folder selection (on Agenda)
  - Clear `./downloads` before re-adding same torrent if `allow_overwrite=false` hits `os error 80`

### v0.1 — Working Torrent Downloader + Browser Streamer
- **Status:** Working & pushed (`d0e8697`, handoff pushed `a9286fc`)
- **Architecture:** 
  - UI + Axum server: `http://127.0.0.1:3001`
  - `librqbit` built-in HTTP API: `http://127.0.0.1:3002` (proxied via `/rqbit/*`)
  - Downloads folder: `./downloads` (gitignored)
- **What works:** Paste magnet → fetch metadata → list files → click **▶ Play** to stream/seek video in browser (tested with Sintel).
- **Bugs & Fixes:**
  1. `api_log_lines_stream` not found → enabled `tracing-subscriber-utils` feature on `librqbit`.
  2. `librqbit` 9.1 API mismatches → `Api::new` takes 3 args (`session, None, None`); removed `Debug` format on `ApiAddTorrentResponse`.
  3. Rust compiler ICE → `cargo clean -p floresops-torrent`.
  4. `make_http_api_and_run` expected `MaybeDualstackSocket` → added `librqbit-dualstack-sockets` and used `DualstackTcpListener::bind_tcp`.
  5. `os error 80` (file exists) when re-adding Sintel → deleted leftover `./downloads` folder.
  6. Play button opened `/stream/undefined` → file IDs are list indices; updated `static/app.js` to use `idx` from `.map((f, idx) => ...)`.