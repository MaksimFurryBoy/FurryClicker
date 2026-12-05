//! Движок: поток кликов, поток горячих клавиш и рассылка состояния в интерфейс.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::config::Config;
use crate::state::AppState;
use crate::win32;

/// Точная пауза: спим грубо, добиваем коротким ожиданием.
fn sleep_ms(ms: f64) {
    if ms <= 0.0 {
        return;
    }
    let total = Duration::from_secs_f64(ms / 1000.0);
    let deadline = Instant::now() + total;
    loop {
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        let left = deadline - now;
        if left > Duration::from_millis(2) {
            std::thread::sleep(left - Duration::from_millis(1));
        } else {
            std::hint::spin_loop();
        }
    }
}

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        Self(seed | 1)
    }
    fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / ((1u64 << 53) as f64)
    }
    /// -1.0 ..= 1.0
    fn signed(&mut self) -> f64 {
        self.next_f64() * 2.0 - 1.0
    }
}

/// Окно кликера держим в кэше: спрашивать у WebView на каждом тике слишком дорого.
fn cached_window(app: &AppHandle, _st: &AppState) -> Option<tauri::WebviewWindow> {
    static HANDLE: std::sync::OnceLock<tauri::WebviewWindow> = std::sync::OnceLock::new();
    if let Some(w) = HANDLE.get() {
        return Some(w.clone());
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = HANDLE.set(w.clone());
        return Some(w);
    }
    None
}

fn emit(app: &AppHandle, st: &AppState) {
    let payload = st.snapshot();
    let _ = app.emit("furryfox://state", payload);
}

fn inside(x: i32, y: i32, z: &crate::config::Zone) -> bool {
    x >= z.x && x <= z.x + z.w && y >= z.y && y <= z.y + z.h
}

fn do_click(cfg: &Config, hold_ms: f64) {
    if cfg.input_type == "keyboard" {
        win32::key_down(cfg.key_vk);
        if hold_ms > 0.0 {
            sleep_ms(hold_ms);
        }
        win32::key_up(cfg.key_vk);
    } else {
        win32::mouse_down(&cfg.button);
        if hold_ms > 0.0 {
            sleep_ms(hold_ms);
        }
        win32::mouse_up(&cfg.button);
    }
}

pub fn spawn(app: AppHandle, st: AppState) {
    // --- рассылка состояния в UI ---
    {
        let app = app.clone();
        let st = st.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(60));
            emit(&app, &st);
        });
    }

    // --- горячие клавиши ---
    {
        let st = st.clone();
        std::thread::spawn(move || {
            let mut prev_down = false;
            loop {
                std::thread::sleep(Duration::from_millis(12));
                let cfg = st.config();
                let running = st.runtime.lock().unwrap().running;
                let paused = st.runtime.lock().unwrap().paused;

                let down = win32::pressed_once(cfg.hotkey_vk);
                let esc = win32::is_down(0x1B);

                if esc && running {
                    st.stop("Остановлено клавишей Esc");
                    prev_down = down;
                    continue;
                }

                if cfg.hotkey_mode == "hold" {
                    if down && !running {
                        st.start();
                    } else if !down && running {
                        st.stop("");
                    }
                } else if down && !prev_down {
                    if running {
                        st.stop("");
                    } else {
                        st.start();
                    }
                }
                let _ = paused;
                prev_down = down;
            }
        });
    }

    // --- кликер ---
    std::thread::spawn(move || {
        win32::set_timer_resolution();
        let mut rng = Rng::new();
        let mut point_idx = 0usize;

        loop {
            let (running, paused) = {
                let rt = st.runtime.lock().unwrap();
                (rt.running, rt.paused)
            };

            if !running {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }

            let cfg = st.config();
            let (cx, cy) = win32::cursor_pos();

            // внутри своего окна не кликаем: иначе кликер будет нажимать сам себе
            let our_pid = std::process::id();
            let blocked = if win32::foreground_pid() == our_pid {
                true
            } else {
                match cached_window(&app, &st) {
                Some(win) => {
                    let focused = win.is_focused().unwrap_or(false);
                    let inside = match (win.outer_position(), win.outer_size()) {
                        (Ok(pos), Ok(size)) => {
                            cx >= pos.x
                                && cx < pos.x + size.width as i32
                                && cy >= pos.y
                                && cy < pos.y + size.height as i32
                        }
                        _ => false,
                    };
                    focused || inside
                }
                None => false,
                }
            };
            if blocked {
                st.note("Окно кликера активно — клики пропускаются");
                std::thread::sleep(Duration::from_millis(30));
                continue;
            }

            // зоны: работают и на паузе (зона "старт" возвращает к работе)
            if cfg.zones_enabled {
                if let Some(zone) = cfg.zones.iter().find(|z| inside(cx, cy, z)) {
                    match zone.action.as_str() {
                        "stop" => {
                            st.stop("Курсор в зоне остановки");
                            continue;
                        }
                        "pause" => {
                            if !paused {
                                st.pause();
                            }
                        }
                        "start" => {
                            if paused {
                                st.resume();
                            }
                        }
                        _ => {}
                    }
                }
            }

            let (paused_now, count, elapsed) = {
                let rt = st.runtime.lock().unwrap();
                (
                    rt.paused,
                    rt.count,
                    rt.started.map(|s| s.elapsed().as_millis() as f64).unwrap_or(0.0),
                )
            };
            if paused_now {
                std::thread::sleep(Duration::from_millis(15));
                continue;
            }

            // лимиты
            if cfg.limit_enabled {
                if cfg.limit_kind == "clicks" && count as f64 >= cfg.limit_value {
                    st.stop("Достигнут лимит кликов");
                    continue;
                }
                if cfg.limit_kind == "time" && elapsed >= cfg.limit_value * 1000.0 {
                    st.stop("Истёк лимит времени");
                    continue;
                }
            }

            // остановка в углу экрана
            if cfg.corner_enabled {
                let (w, h) = win32::screen_size();
                let near = (cx <= cfg.corner_tl && cy <= cfg.corner_tl)
                    || (cx >= w - cfg.corner_tr && cy <= cfg.corner_tr)
                    || (cx <= cfg.corner_bl && cy >= h - cfg.corner_bl)
                    || (cx >= w - cfg.corner_br && cy >= h - cfg.corner_br);
                if near {
                    st.pause();
                    continue;
                }
            }

            // интервал с разбросом
            let mut interval = cfg.interval();
            if cfg.spread_enabled && cfg.spread_percent > 0.0 {
                interval *= 1.0 + rng.signed() * cfg.spread_percent / 100.0;
            }
            let interval = interval.clamp(0.5, 3_600_000.0);

            // точки клика
            if cfg.points_enabled && !cfg.points.is_empty() {
                let p = cfg.points[point_idx % cfg.points.len()].clone();
                win32::set_cursor(p.x, p.y);
                point_idx = point_idx.wrapping_add(1);
            }

            let t0 = Instant::now();

            let hold_ms = if cfg.hold_mode == "hold" {
                (interval * cfg.hold_percent / 100.0).max(0.3)
            } else {
                0.0
            };

            let mut clicks = 0u64;
            do_click(&cfg, hold_ms);
            clicks += 1;

            if cfg.double_click {
                sleep_ms((35.0f64).min(interval * 0.4));
                do_click(&cfg, hold_ms);
                clicks += 1;
            }

            {
                let mut rt = st.runtime.lock().unwrap();
                rt.count += clicks;
                if rt.running && !rt.paused {
                    rt.message = "Кликает…".into();
                }
            }

            // «остановиться в конце» для точек
            if cfg.points_enabled
                && !cfg.points.is_empty()
                && cfg.stop_at_end
                && point_idx % cfg.points.len() == 0
            {
                st.stop("Прошёл все точки");
                continue;
            }

            let spent = t0.elapsed().as_secs_f64() * 1000.0;
            if interval > spent {
                sleep_ms(interval - spent);
            }
        }
    });
}
