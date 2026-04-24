#![cfg(feature = "web-server")]

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use tauri::{AppHandle, Manager};

use crate::{
    event_bridge::WebEventBus,
    pty::{self, PtyStartArgs, PtyState},
    settings,
};

#[derive(Clone)]
struct WebServerState {
    app: AppHandle,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebServerConfig {
    pub bind: String,
}

impl WebServerConfig {
    pub fn from_env() -> Option<Self> {
        let bind = std::env::var("EMDASH_WEB_SERVER_BIND").ok()?;
        let bind = bind.trim();
        if bind.is_empty() {
            return None;
        }
        Some(Self {
            bind: bind.to_string(),
        })
    }
}

pub fn launch(app: AppHandle, config: WebServerConfig) {
    let state = WebServerState { app: app.clone() };
    let router = Router::new()
        .route("/health", get(health))
        .route("/rpc/:name", post(rpc_dispatch))
        .route("/ws", get(ws_upgrade))
        .with_state(state);

    tauri::async_runtime::spawn(async move {
        let listener = match tokio::net::TcpListener::bind(&config.bind).await {
            Ok(listener) => listener,
            Err(err) => {
                eprintln!("emdash web server bind failed on {}: {}", config.bind, err);
                return;
            }
        };

        if let Ok(addr) = listener.local_addr() {
            println!("emdash web server listening on {addr}");
        }

        if let Err(err) = axum::serve(listener, router).await {
            eprintln!("emdash web server failed: {}", err);
        }
    });
}

async fn health(State(state): State<WebServerState>) -> Json<Value> {
    Json(json!({
      "ok": true,
      "appVersion": state.app.package_info().version.to_string(),
      "runtimeVersion": format!("tauri-{}", tauri::VERSION),
    }))
}

async fn rpc_dispatch(
    Path(name): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<WebServerState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    match dispatch_command(&state.app, &name, body, &query) {
        Ok(value) => (StatusCode::OK, Json(value)).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
    }
}

fn dispatch_command(
    app: &AppHandle,
    name: &str,
    body: Value,
    query: &HashMap<String, String>,
) -> Result<Value, String> {
    match name {
        "app_get_version" => Ok(Value::String(app.package_info().version.to_string())),
        "app_get_platform" => Ok(Value::String(if cfg!(target_os = "macos") {
            "darwin".to_string()
        } else if cfg!(target_os = "windows") {
            "win32".to_string()
        } else {
            "linux".to_string()
        })),
        "app_get_runtime_version" => Ok(Value::String(format!("tauri-{}", tauri::VERSION))),
        "settings_get" => Ok(json!({
          "success": true,
          "settings": settings::load_settings(app)
        })),
        "settings_update" => {
            let settings_patch = body
                .get("settings")
                .cloned()
                .unwrap_or_else(|| body.clone());
            Ok(json!({
              "success": true,
              "settings": settings::update_settings(app, settings_patch)
            }))
        }
        "pty_start" => {
            let state = app.state::<PtyState>();
            let args_value = body.get("args").cloned().unwrap_or(body);
            let args: PtyStartArgs =
                serde_json::from_value(args_value).map_err(|err| err.to_string())?;
            let scope = query
                .get("scope")
                .cloned()
                .unwrap_or_else(|| "web".to_string());
            pty::pty_start_for_scope(app.clone(), &state, scope, args)
        }
        "pty_input" => {
            let state = app.state::<PtyState>();
            let id = required_string(&body, "id")?;
            let data = required_string(&body, "data")?;
            pty::pty_input_for_state(&state, id, data)?;
            Ok(json!({ "success": true }))
        }
        "pty_resize" => {
            let state = app.state::<PtyState>();
            let id = required_string(&body, "id")?;
            let cols = required_u16(&body, "cols")?;
            let rows = required_u16(&body, "rows")?;
            pty::pty_resize_for_state(&state, id, cols, rows)?;
            Ok(json!({ "success": true }))
        }
        "pty_kill" => {
            let state = app.state::<PtyState>();
            let id = required_string(&body, "id")?;
            pty::pty_kill_for_state(&state, id)?;
            Ok(json!({ "success": true }))
        }
        "pty_snapshot_get" => {
            let id = required_string(&body, "id")?;
            pty::pty_snapshot_get(app.clone(), id)
        }
        "pty_snapshot_save" => {
            let id = required_string(&body, "id")?;
            let payload = body
                .get("payload")
                .cloned()
                .ok_or_else(|| "Missing payload".to_string())?;
            let payload = serde_json::from_value(payload).map_err(|err| err.to_string())?;
            pty::pty_snapshot_save(app.clone(), id, payload)
        }
        "pty_snapshot_clear" => {
            let id = required_string(&body, "id")?;
            pty::pty_snapshot_clear(app.clone(), id)
        }
        "terminal_get_theme" => pty::terminal_get_theme(),
        other => Err(format!("Unsupported RPC command: {other}")),
    }
}

fn required_string(body: &Value, key: &str) -> Result<String, String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(|value| value.to_string())
        .ok_or_else(|| format!("Missing string field: {key}"))
}

fn required_u16(body: &Value, key: &str) -> Result<u16, String> {
    body.get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| format!("Missing integer field: {key}"))
}

async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<WebServerState>,
) -> impl IntoResponse {
    let scope = query
        .get("scope")
        .cloned()
        .unwrap_or_else(|| "web".to_string());
    ws.on_upgrade(move |socket| handle_socket(socket, state.app, scope))
}

async fn handle_socket(socket: WebSocket, app: AppHandle, scope: String) {
    let bus = match app.try_state::<WebEventBus>() {
        Some(bus) => bus,
        None => return,
    };

    let mut receiver = bus.subscribe();
    let (mut sender, mut inbound) = socket.split();

    let inbound_task = tauri::async_runtime::spawn(async move {
        while let Some(Ok(message)) = inbound.next().await {
            match message {
                Message::Close(_) => break,
                Message::Ping(_) | Message::Pong(_) | Message::Text(_) | Message::Binary(_) => {}
            }
        }
    });

    loop {
        match receiver.recv().await {
            Ok(event) if event.scope == "global" || event.scope == scope => {
                let text = match serde_json::to_string(&event) {
                    Ok(text) => text,
                    Err(_) => continue,
                };
                if sender.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
            Ok(_) => {}
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
        }
    }

    inbound_task.abort();
}
