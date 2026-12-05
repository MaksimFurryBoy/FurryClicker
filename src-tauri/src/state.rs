//! Общее состояние: настройки на диске + текущий ран-тайм кликера.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::config::{Config, Settings};

pub struct Runtime {
    pub running: bool,
    pub paused: bool,
    pub count: u64,
    pub started: Option<Instant>,
    pub message: String,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            running: false,
            paused: false,
            count: 0,
            started: None,
            message: "Готов к работе".into(),
        }
    }
}

pub struct Picker {
    pub mode: String,
    pub anchor: Option<(i32, i32)>,
    pub points: Vec<(i32, i32)>,
}

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Mutex<Settings>>,
    pub runtime: Arc<Mutex<Runtime>>,
    pub path: Arc<Mutex<PathBuf>>,
    pub picker: Arc<Mutex<Option<Picker>>>,
}

impl AppState {
    pub fn new(config_dir: PathBuf) -> Self {
        let path = config_dir.join("settings.json");
        let settings = std::fs::read_to_string(&path)
            .ok()
            .map(|raw| raw.trim_start_matches('\u{feff}').to_string())
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .unwrap_or_default();

        Self {
            settings: Arc::new(Mutex::new(settings)),
            runtime: Arc::new(Mutex::new(Runtime::default())),
            path: Arc::new(Mutex::new(path)),
            picker: Arc::new(Mutex::new(None)),
        }
    }

    pub fn config(&self) -> Config {
        self.settings.lock().unwrap().current.clone()
    }

    pub fn save(&self) {
        let settings = self.settings.lock().unwrap().clone();
        let path = self.path.lock().unwrap().clone();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(raw) = serde_json::to_string_pretty(&settings) {
            let _ = std::fs::write(path, raw);
        }
    }

    pub fn start(&self) {
        let mut rt = self.runtime.lock().unwrap();
        if !rt.running {
            rt.count = 0;
            rt.started = Some(Instant::now());
        }
        rt.running = true;
        rt.paused = false;
        rt.message = "Кликает…".into();
    }

    pub fn pause(&self) {
        let mut rt = self.runtime.lock().unwrap();
        rt.paused = true;
        rt.message = "Пауза".into();
    }

    pub fn resume(&self) {
        let mut rt = self.runtime.lock().unwrap();
        if rt.running {
            rt.paused = false;
            rt.message = "Кликает…".into();
        }
    }

    pub fn stop(&self, reason: &str) {
        let mut rt = self.runtime.lock().unwrap();
        rt.running = false;
        rt.paused = false;
        rt.started = None;
        rt.message = if reason.is_empty() {
            "Готов к работе".into()
        } else {
            reason.to_string()
        };
    }

    /// Заметка в статус-баре, не меняющая состояние запуска.
    pub fn note(&self, msg: &str) {
        if msg.is_empty() {
            return;
        }
        let mut rt = self.runtime.lock().unwrap();
        if rt.running && !rt.paused {
            rt.message = msg.to_string();
        }
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let rt = self.runtime.lock().unwrap();
        let elapsed = rt
            .started
            .map(|s| s.elapsed().as_millis() as u64)
            .unwrap_or(0);
        serde_json::json!({
            "running": rt.running,
            "paused": rt.paused,
            "count": rt.count,
            "elapsedMs": elapsed,
            "message": rt.message,
        })
    }
}
