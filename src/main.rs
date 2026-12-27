mod views;
mod wiki;
mod zork;

use std::{
    env,
    fs,
    net::SocketAddr,
    path::Path,
    sync::{Arc, Mutex},
};

use axum::{
    extract::{Form, Query, State},
    http::{HeaderMap, HeaderValue},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use serde::Deserialize;
use tower_http::services::ServeDir;

const CLIP_FOLDER: &str = "public/content/video/twobuds";
const CLIP_URL_PREFIX: &str = "/content/video/twobuds/";

#[derive(Clone)]
struct AppState {
    playlist: Arc<Mutex<PlaylistState>>,
    zork: Arc<zork::ZorkManager>,
}

struct PlaylistState {
    known_clips: Vec<String>,
    queue: Vec<String>,
    pos: usize,
    rng: StdRng,
}

impl PlaylistState {
    fn new(clips: Vec<String>) -> Self {
        let mut rng = StdRng::from_os_rng();
        let mut queue = clips.clone();
        queue.shuffle(&mut rng);
        Self {
            known_clips: clips,
            queue,
            pos: 0,
            rng,
        }
    }

    fn sync_clips(&mut self, fresh_clips: Vec<String>) {
        if fresh_clips != self.known_clips {
            self.known_clips = fresh_clips.clone();
            self.queue = fresh_clips;
            self.queue.shuffle(&mut self.rng);
            self.pos = 0;
        }
    }

    fn next_clip(&mut self, fresh_clips: Vec<String>) -> Option<String> {
        self.sync_clips(fresh_clips);
        if self.known_clips.is_empty() {
            return None;
        }
        if self.queue.is_empty() || self.pos >= self.queue.len() {
            self.queue = self.known_clips.clone();
            self.queue.shuffle(&mut self.rng);
            self.pos = 0;
        }
        let clip = self.queue[self.pos].clone();
        self.pos += 1;
        Some(clip)
    }

    fn random_duration_secs(&mut self) -> u32 {
        self.rng.random_range(20..=30)
    }
}

fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn load_clips(folder: &str) -> Vec<String> {
    let path = Path::new(folder);
    let Ok(entries) = fs::read_dir(path) else {
        eprintln!("Warning: could not read clip directory '{folder}'");
        return Vec::new();
    };

    let mut clips: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let file_type = entry.file_type().ok()?;
            if !file_type.is_file() {
                return None;
            }
            let name = entry.file_name().into_string().ok()?;
            if name.starts_with('.') {
                return None;
            }
            Some(format!("{CLIP_URL_PREFIX}{}", percent_encode_segment(&name)))
        })
        .collect();

    clips.sort();
    clips
}

async fn index() -> Html<String> {
    Html(views::index_page())
}

async fn get_clips() -> Json<Vec<String>> {
    println!("Getting data...");
    Json(load_clips(CLIP_FOLDER))
}

async fn tv_interstitial() -> Html<String> {
    Html(views::interstitial_fragment())
}

#[derive(Deserialize)]
struct NextClipQuery {
    theater: Option<bool>,
}

async fn tv_next(
    State(state): State<AppState>,
    Query(query): Query<NextClipQuery>,
) -> Html<String> {
    let theater = query.theater.unwrap_or(false);
    let fresh_clips = load_clips(CLIP_FOLDER);
    let next = {
        let mut playlist = state.playlist.lock().expect("playlist mutex poisoned");
        playlist
            .next_clip(fresh_clips)
            .map(|clip| (clip, playlist.random_duration_secs()))
    };

    match next {
        Some((clip, duration_secs)) => Html(views::clip_fragment(&clip, duration_secs, theater)),
        None => Html(views::empty_clips_fragment()),
    }
}

#[derive(Deserialize)]
struct TheaterQuery {
    active: Option<bool>,
}

async fn tv_theater_toggle(Query(query): Query<TheaterQuery>) -> Html<String> {
    let active = query.active.unwrap_or(false);
    Html(views::theater_toggle_button(active))
}

#[derive(Deserialize)]
struct WikiExecForm {
    cmd: String,
    cwd: Option<String>,
    sid: Option<String>,
}

#[derive(Deserialize)]
struct WikiCompleteQuery {
    cwd: Option<String>,
    cmd: Option<String>,
    prefix: Option<String>,
}

async fn wiki_complete(Query(q): Query<WikiCompleteQuery>) -> Json<Vec<String>> {
    let cwd = q.cwd.unwrap_or_default();
    let cmd = q.cmd.unwrap_or_default().to_uppercase();
    let prefix = q.prefix.unwrap_or_default();
    let dirs_only = cmd == "CD";
    let files_only = matches!(cmd.as_str(), "OPEN" | "CAT" | "TYPE" | "READ");
    Json(wiki::complete_entries(&cwd, &prefix, dirs_only, files_only))
}

async fn wiki_page() -> Html<String> {
    let sid: u64 = rand::rng().random();
    Html(views::wiki_page(&format!("{sid:016x}")))
}

async fn wiki_overlay() -> Html<String> {
    let sid: u64 = rand::rng().random();
    Html(views::wiki_overlay_fragment(&format!("{sid:016x}")))
}

async fn wiki_exec(
    State(state): State<AppState>,
    Form(form): Form<WikiExecForm>,
) -> impl IntoResponse {
    let cwd = form.cwd.unwrap_or_default();
    let sid = form.sid.unwrap_or_default();
    let trimmed = form.cmd.trim();

    // Handle active Zork session
    if state.zork.is_active(&sid) {
        let upper = trimmed.to_uppercase();
        if upper == "CLS" || upper == "CLEAR" {
            let html = views::wiki_exec_fragment("", &cwd, "ZORK>", true);
            return (HeaderMap::new(), Html(html));
        }
        if upper == "EXIT ZORK" || upper == "/EXIT" {
            state.zork.stop(&sid);
            let out = wiki::render_zork_echo(trimmed, "RETURNING TO CIA DATA SYSTEM...");
            let prompt = wiki::format_prompt(&cwd);
            let html = views::wiki_exec_fragment(&out, &cwd, &prompt, false);
            return (HeaderMap::new(), Html(html));
        }
        if let Some((text, exited)) = state.zork.step(&sid, trimmed) {
            let out = wiki::render_zork_echo(trimmed, &text);
            let prompt = if exited {
                wiki::format_prompt(&cwd)
            } else {
                "ZORK>".to_string()
            };
            let html = views::wiki_exec_fragment(&out, &cwd, &prompt, false);
            return (HeaderMap::new(), Html(html));
        }
    }

    // Secret Easter egg: typing 115 launches the Zombies shooter right inside the CRT screen!
    if trimmed == "115" {
        let prompt_echo = wiki::format_prompt(&cwd);
        let out = wiki::render_prompt_echo(
            &prompt_echo,
            trimmed,
            "ELEMENT 115 DETECTED // LAUNCHING SIMULATION ON CRT...",
            false,
        );
        let html = format!(
            "{}{}",
            views::wiki_exec_fragment(&out, &cwd, &prompt_echo, false),
            views::game_crt_fragment()
        );
        return (HeaderMap::new(), Html(html));
    }

    // SNAKE.EXE: launches the phosphor snake game right inside the CRT screen!
    if trimmed.eq_ignore_ascii_case("snake") {
        let prompt_echo = wiki::format_prompt(&cwd);
        let out = wiki::render_prompt_echo(
            &prompt_echo,
            trimmed,
            "SNAKE.EXE LOADED // INITIALIZING PHOSPHOR GRID...",
            false,
        );
        let html = format!(
            "{}{}",
            views::wiki_exec_fragment(&out, &cwd, &prompt_echo, false),
            views::snake_crt_fragment()
        );
        return (HeaderMap::new(), Html(html));
    }

    // Secret Easter egg: typing ZORK launches the game!
    if trimmed.eq_ignore_ascii_case("zork") && !sid.is_empty() {
        let prompt_echo = wiki::format_prompt(&cwd);
        match state.zork.start(&sid) {
            Ok(intro) => {
                let banner = format!("{intro}\n\n(TYPE 'QUIT' THEN 'Y' OR 'EXIT ZORK' TO RETURN TO THE ARCHIVE)");
                let out = wiki::render_prompt_echo(&prompt_echo, trimmed, &banner, false);
                let html = views::wiki_exec_fragment(&out, &cwd, "ZORK>", false);
                return (HeaderMap::new(), Html(html));
            }
            Err(err) => {
                let out = wiki::render_prompt_echo(&prompt_echo, trimmed, &err, true);
                let html = views::wiki_exec_fragment(&out, &cwd, &prompt_echo, false);
                return (HeaderMap::new(), Html(html));
            }
        }
    }

    let res = wiki::execute_command(&form.cmd, &cwd);
    let mut headers = HeaderMap::new();
    if res.redirect_home {
        headers.insert("HX-Redirect", HeaderValue::from_static("/"));
    }
    let prompt = wiki::format_prompt(&res.new_cwd);
    let html = views::wiki_exec_fragment(&res.output_html, &res.new_cwd, &prompt, res.clear_screen);
    (headers, Html(html))
}

async fn game_page() -> Html<String> {
    Html(views::game_page())
}

async fn cubetime() -> Html<String> {
    Html(views::cubetime_page())
}

async fn cubetime_play() -> Html<String> {
    Html(views::cubetime_media_fragment())
}

#[tokio::main]
async fn main() {
    let clips = load_clips(CLIP_FOLDER);
    println!("{clips:?}");

    let state = AppState {
        playlist: Arc::new(Mutex::new(PlaylistState::new(clips))),
        zork: Arc::new(zork::ZorkManager::new()),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/getclips", get(get_clips))
        .route("/tv/interstitial", get(tv_interstitial))
        .route("/tv/next", get(tv_next))
        .route("/tv/theater/toggle", get(tv_theater_toggle))
        .route("/wiki", get(wiki_page))
        .route("/wiki/", get(wiki_page))
        .route("/wiki/overlay", get(wiki_overlay))
        .route("/wiki/exec", post(wiki_exec))
        .route("/wiki/complete", get(wiki_complete))
        .route("/game", get(game_page))
        .route("/game/", get(game_page))
        .route("/cubetime", get(cubetime))
        .route("/cubetime/", get(cubetime))
        .route("/cubetime/play", get(cubetime_play))
        .fallback_service(ServeDir::new("public"))
        .with_state(state);

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    println!("listening on http://{addr}...");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    axum::serve(listener, app).await.expect("server error");
}
