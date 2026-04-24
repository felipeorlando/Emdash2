use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebEvent {
    pub scope: String,
    pub event: String,
    pub payload: Value,
}

#[derive(Clone)]
pub struct WebEventBus {
    sender: Arc<tokio::sync::broadcast::Sender<WebEvent>>,
}

impl Default for WebEventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl WebEventBus {
    pub fn new() -> Self {
        let (sender, _) = tokio::sync::broadcast::channel(512);
        Self {
            sender: Arc::new(sender),
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<WebEvent> {
        self.sender.subscribe()
    }

    pub fn publish(&self, event: WebEvent) {
        let _ = self.sender.send(event);
    }
}

fn publish_to_web(app: &AppHandle, event: WebEvent) {
    if let Some(bus) = app.try_state::<WebEventBus>() {
        bus.publish(event);
    }
}

pub fn emit_global(app: &AppHandle, event: &str, payload: Value) {
    let _ = app.emit(event, payload.clone());
    publish_to_web(
        app,
        WebEvent {
            scope: "global".to_string(),
            event: event.to_string(),
            payload,
        },
    );
}

pub fn emit_window(app: &AppHandle, label: &str, event: &str, payload: Value) {
    let _ = app.emit_to(label, event, payload.clone());
    publish_to_web(
        app,
        WebEvent {
            scope: label.to_string(),
            event: event.to_string(),
            payload,
        },
    );
}
