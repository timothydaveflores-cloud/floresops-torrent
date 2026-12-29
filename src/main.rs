use axum::{
    body::Body,
    extract::{Path, Request, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{any, get, post},
    Json, Router,
};
use librqbit::{AddTorrent, AddTorrentOptions, Api, Session};
use librqbit_dualstack_sockets::{BindOpts, TcpListener as DualstackTcpListener};
use serde::Deserialize;
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    #[allow(dead_code)]
    session: Arc<Session>,
    api: Api,
    client: reqwest::Client,
}

#[derive(Deserialize)]
struct AddTorrentRequest {
    magnet: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let output_dir = PathBuf::from("./downloads");
    std::fs::create_dir_all(&output_dir)?;

    let session = Session::new(output_dir).await?;
    let api = Api::new(session.clone(), None, None);

    // Start librqbit's built-in HTTP API on 127.0.0.1:3002
    let rqbit_addr = SocketAddr::from(([127, 0, 0, 1], 3002));
    let rqbit_listener = DualstackTcpListener::bind_tcp(rqbit_addr, BindOpts::default())?;
    let http_api = librqbit::http_api::HttpApi::new(api.clone(), None);
    tokio::spawn(async move {
        if let Err(e) = http_api.make_http_api_and_run(rqbit_listener, None).await {
            tracing::error!("rqbit http api error: {e}");
        }
    });
    tracing::info!("rqbit API listening on http://{}", rqbit_addr);

    let state = AppState {
        session,
        api,
        client: reqwest::Client::new(),
    };

    let app = Router::new()
        .route("/api/add", post(add_torrent))
        .route("/api/list", get(list_torrents))
        .route("/rqbit/{*path}", any(proxy_rqbit))
        .with_state(state)
        .fallback_service(ServeDir::new("static"));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    tracing::info!("FloresOps Torrent UI listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn add_torrent(
    State(state): State<AppState>,
    Json(req): Json<AddTorrentRequest>,
) -> impl IntoResponse {
    let add = AddTorrent::from_url(&req.magnet);
    match state
        .api
        .api_add_torrent(add, Some(AddTorrentOptions::default()))
        .await
    {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })).into_response(),
    }
}

async fn list_torrents(State(state): State<AppState>) -> impl IntoResponse {
    let list = state.api.api_torrent_list();
    Json(list)
}

async fn proxy_rqbit(
    State(state): State<AppState>,
    Path(path): Path<String>,
    req: Request,
) -> Response {
    let url = format!("http://127.0.0.1:3002/{}", path);

    let mut rb = state.client.request(req.method().clone(), &url);
    if let Some(range) = req.headers().get(header::RANGE) {
        rb = rb.header(header::RANGE, range);
    }

    match rb.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            let mut builder = Response::builder().status(status);

            for h in [
                header::CONTENT_TYPE,
                header::CONTENT_LENGTH,
                header::CONTENT_RANGE,
                header::ACCEPT_RANGES,
                header::CACHE_CONTROL,
            ] {
                if let Some(v) = resp.headers().get(&h) {
                    builder = builder.header(h, v);
                }
            }

            let stream = resp.bytes_stream();
            builder
                .body(Body::from_stream(stream))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        Err(e) => (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}