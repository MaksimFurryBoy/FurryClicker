//! Модель настроек приложения. Всё, что видно в интерфейсе, живёт здесь.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Zone {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// "stop" | "pause" | "start"
    pub action: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClickPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub speed_mode: String, // "rate" | "ms"
    pub cps: f64,           // кликов за период
    pub interval_ms: f64,
    pub rate_unit: String,  // "second" | "minute" | "hour" | "custom"
    pub rate_period: f64,   // секунды, для "custom"

    pub input_type: String, // "mouse" | "keyboard"
    pub button: String,     // "left" | "right" | "middle"
    pub key_vk: u32,
    pub key_label: String,
    pub double_click: bool,

    pub hold_mode: String, // "click" | "hold"
    pub hold_percent: f64,

    pub hotkey_vk: u32,
    pub hotkey_label: String,
    pub hotkey_mode: String, // "toggle" | "hold"

    pub limit_enabled: bool,
    pub limit_kind: String, // "clicks" | "time"
    pub limit_value: f64,

    pub spread_enabled: bool,
    pub spread_percent: f64,

    pub corner_enabled: bool,
    pub corner_tl: i32,
    pub corner_tr: i32,
    pub corner_bl: i32,
    pub corner_br: i32,

    pub zones_enabled: bool,
    pub zones: Vec<Zone>,

    pub points_enabled: bool,
    pub points: Vec<ClickPoint>,
    pub stop_at_end: bool,

    pub theme: String, // "dark" | "light"
    pub always_on_top: bool,
    pub profile: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            speed_mode: "rate".into(),
            cps: 20.0,
            interval_ms: 50.0,
            rate_unit: "second".into(),
            rate_period: 1.0,

            input_type: "mouse".into(),
            button: "left".into(),
            key_vk: 0x45,
            key_label: "E".into(),
            double_click: false,

            hold_mode: "click".into(),
            hold_percent: 1.0,

            hotkey_vk: 0x73, // F4
            hotkey_label: "F4".into(),
            hotkey_mode: "toggle".into(),

            limit_enabled: false,
            limit_kind: "clicks".into(),
            limit_value: 1000.0,

            spread_enabled: false,
            spread_percent: 0.0,

            corner_enabled: false,
            corner_tl: 50,
            corner_tr: 40,
            corner_bl: 50,
            corner_br: 40,

            zones_enabled: false,
            zones: Vec::new(),

            points_enabled: false,
            points: Vec::new(),
            stop_at_end: false,

            theme: "dark".into(),
            always_on_top: false,
            profile: "Основной".into(),
        }
    }
}

impl Config {
    /// Приводим значения к безопасным пределам.
    pub fn sanitize(mut self) -> Self {
        self.cps = self.cps.clamp(0.001, 1_000_000.0);
        self.interval_ms = self.interval_ms.clamp(0.5, 3_600_000.0);
        self.rate_period = self.rate_period.clamp(0.01, 86_400.0);
        if !matches!(self.rate_unit.as_str(), "second" | "minute" | "hour" | "custom") {
            self.rate_unit = "second".into();
        }
        self.hold_percent = self.hold_percent.clamp(0.0, 100.0);
        self.spread_percent = self.spread_percent.clamp(0.0, 90.0);
        self.limit_value = self.limit_value.clamp(0.0, 100_000_000.0);
        if self.speed_mode != "ms" {
            self.speed_mode = "rate".into();
        }
        if self.input_type != "keyboard" {
            self.input_type = "mouse".into();
        }
        if !matches!(self.button.as_str(), "left" | "right" | "middle") {
            self.button = "left".into();
        }
        if self.hold_mode != "hold" {
            self.hold_mode = "click".into();
        }
        if self.hotkey_mode != "hold" {
            self.hotkey_mode = "toggle".into();
        }
        if self.limit_kind != "time" {
            self.limit_kind = "clicks".into();
        }
        if self.theme != "light" {
            self.theme = "dark".into();
        }
        if self.hotkey_vk == 0 {
            self.hotkey_vk = 0x73;
            self.hotkey_label = "F4".into();
        }
        self
    }

    /// Период «за N кликов», в миллисекундах.
    pub fn period_ms(&self) -> f64 {
        match self.rate_unit.as_str() {
            "minute" => 60_000.0,
            "hour" => 3_600_000.0,
            "custom" => self.rate_period.max(0.01) * 1000.0,
            _ => 1000.0,
        }
    }

    pub fn interval(&self) -> f64 {
        if self.speed_mode == "ms" {
            self.interval_ms
        } else {
            self.period_ms() / self.cps.max(0.0001)
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub current: Config,
    pub profiles: Vec<String>,
    pub saved: std::collections::BTreeMap<String, Config>,
}

impl Default for Settings {
    fn default() -> Self {
        let current = Config::default();
        let mut saved = std::collections::BTreeMap::new();
        saved.insert("Основной".to_string(), current.clone());
        Self {
            current,
            profiles: vec!["Основной".to_string()],
            saved,
        }
    }
}
