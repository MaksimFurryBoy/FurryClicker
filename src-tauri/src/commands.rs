//! Команды, которые вызывает интерфейс.

use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::config::{Config, Settings};
use crate::state::AppState;
use crate::win32;

type Res<T> = Result<T, String>;

#[tauri::command]
pub fn get_config(st: State<'_, AppState>) -> Config {
    st.config()
}

#[tauri::command]
pub fn set_config(st: State<'_, AppState>, cfg: Config) -> Config {
    let clean = cfg.sanitize();
    {
        let mut s = st.settings.lock().unwrap();
        s.current = clean.clone();
    }
    st.save();
    clean
}

#[tauri::command]
pub fn get_state(st: State<'_, AppState>) -> serde_json::Value {
    st.snapshot()
}

#[tauri::command]
pub fn start(st: State<'_, AppState>) {
    st.start();
}

#[tauri::command]
pub fn pause(st: State<'_, AppState>) {
    st.pause();
}

#[tauri::command]
pub fn resume(st: State<'_, AppState>) {
    st.resume();
}

#[tauri::command]
pub fn stop(st: State<'_, AppState>) {
    st.stop("");
}

#[tauri::command]
pub fn toggle(st: State<'_, AppState>) {
    let running = st.runtime.lock().unwrap().running;
    if running {
        st.stop("");
    } else {
        st.start();
    }
}

#[tauri::command]
pub fn reset_counter(st: State<'_, AppState>) {
    let mut rt = st.runtime.lock().unwrap();
    rt.count = 0;
    rt.started = Some(std::time::Instant::now());
}

#[tauri::command]
pub fn list_profiles(st: State<'_, AppState>) -> Vec<String> {
    st.settings.lock().unwrap().profiles.clone()
}

#[tauri::command]
pub fn save_profile(st: State<'_, AppState>, name: String) -> Res<Vec<String>> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Имя профиля пустое".into());
    }
    let list = {
        let mut s = st.settings.lock().unwrap();
        let mut cfg = s.current.clone();
        cfg.profile = name.clone();
        s.saved.insert(name.clone(), cfg);
        if !s.profiles.contains(&name) {
            s.profiles.push(name.clone());
            s.profiles.sort();
        }
        s.current.profile = name;
        s.profiles.clone()
    };
    st.save();
    Ok(list)
}

#[tauri::command]
pub fn load_profile(st: State<'_, AppState>, name: String) -> Res<Config> {
    let mut s = st.settings.lock().unwrap();
    let cfg = s
        .saved
        .get(&name)
        .cloned()
        .ok_or_else(|| format!("Профиль «{name}» не найден"))?;
    let mut cfg = cfg;
    cfg.profile = name;
    s.current = cfg.clone();
    drop(s);
    st.save();
    Ok(cfg)
}

#[tauri::command]
pub fn delete_profile(st: State<'_, AppState>, name: String) -> Res<Vec<String>> {
    if name == "Основной" {
        return Err("Профиль «Основной» удалить нельзя".into());
    }
    let list = {
        let mut s = st.settings.lock().unwrap();
        s.saved.remove(&name);
        s.profiles.retain(|p| p != &name);
        s.profiles.clone()
    };
    st.save();
    Ok(list)
}

#[tauri::command]
pub fn rename_profile(st: State<'_, AppState>, from: String, to: String) -> Res<Vec<String>> {
    let to = to.trim().to_string();
    if to.is_empty() {
        return Err("Имя профиля пустое".into());
    }
    let list = {
        let mut s = st.settings.lock().unwrap();
        let cfg = s
            .saved
            .remove(&from)
            .ok_or_else(|| format!("Профиль «{from}» не найден"))?;
        let mut cfg = cfg;
        cfg.profile = to.clone();
        s.saved.insert(to.clone(), cfg);
        s.profiles.retain(|p| p != &from);
        if !s.profiles.contains(&to) {
            s.profiles.push(to.clone());
        }
        s.profiles.sort();
        s.current.profile = to;
        s.profiles.clone()
    };
    st.save();
    Ok(list)
}

#[tauri::command]
pub fn import_settings(st: State<'_, AppState>, json: String) -> Res<Config> {
    let settings: Settings =
        serde_json::from_str(&json).map_err(|e| format!("Не удалось прочитать настройки: {e}"))?;
    let cfg = settings.current.clone().sanitize();
    {
        let mut s = st.settings.lock().unwrap();
        *s = settings;
        s.current = cfg.clone();
    }
    st.save();
    Ok(cfg)
}

#[tauri::command]
pub fn export_settings(st: State<'_, AppState>) -> String {
    let s = st.settings.lock().unwrap().clone();
    serde_json::to_string_pretty(&s).unwrap_or_default()
}

#[tauri::command]
pub fn key_label(vk: u32) -> String {
    win32::vk_label(vk)
}

#[tauri::command]
pub fn vk_from_code(code: String) -> Option<u32> {
    win32::vk_from_code(&code)
}

#[tauri::command]
pub fn cursor_position() -> (i32, i32) {
    win32::cursor_pos()
}

#[tauri::command]
pub fn screen_size() -> (i32, i32) {
    win32::screen_size()
}

#[tauri::command]
pub fn set_always_on_top(app: AppHandle, value: bool) -> Res<()> {
    if let Some(win) = app.get_webview_window("main") {
        win.set_always_on_top(value).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- полноэкранный выбор зон и точек ----------

#[tauri::command]
pub fn open_overlay(app: AppHandle, st: State<'_, AppState>, mode: String) -> Res<()> {
    if let Some(old) = app.get_webview_window("overlay") {
        let _ = old.close();
    }

    let (sw, sh) = crate::win32::screen_size();
    let w = 440.0;
    let h = 124.0;

    let url = format!("overlay.html?mode={mode}");
    let win = WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App(url.into()))
        .title("FurryAutoClicker — выбор области")
        .inner_size(w, h)
        .position(((sw as f64 - w) / 2.0).max(0.0), (sh as f64 - h - 90.0).max(0.0))
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(true)
        .resizable(false)
        .build()
        .map_err(|e| e.to_string())?;

    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    win.set_focus().map_err(|e| e.to_string())?;

    {
        let mut slot = st.picker.lock().unwrap();
        *slot = Some(crate::state::Picker {
            mode: mode.clone(),
            anchor: None,
            points: Vec::new(),
        });
    }

    let app2 = app.clone();
    let st2 = st.inner().clone();
    std::thread::spawn(move || picker_loop(app2, st2));
    Ok(())
}

fn close_picker(app: &AppHandle, st: &AppState) {
    *st.picker.lock().unwrap() = None;
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}

fn picker_loop(app: AppHandle, st: AppState) {
    use std::time::Duration;
    let mut space_prev = true; // пробел мог быть зажат при открытии
    let mut enter_prev = true;
    loop {
        std::thread::sleep(Duration::from_millis(25));
        if st.picker.lock().unwrap().is_none() {
            return;
        }
        if win32::is_down(0x1B) {
            close_picker(&app, &st);
            return;
        }
        let space = win32::is_down(0x20);
        let enter = win32::is_down(0x0D);

        if space && !space_prev {
            let (x, y) = win32::cursor_pos();
            let (mode, done, payload) = {
                let mut slot = st.picker.lock().unwrap();
                match slot.as_mut() {
                    Some(p) if p.mode == "points" => {
                        p.points.push((x, y));
                        let pts: Vec<serde_json::Value> = p
                            .points
                            .iter()
                            .map(|(px, py)| serde_json::json!({ "x": px, "y": py }))
                            .collect();
                        (p.mode.clone(), false, serde_json::json!({ "points": pts }))
                    }
                    Some(p) => match p.anchor {
                        None => {
                            p.anchor = Some((x, y));
                            ("zone".to_string(), false, serde_json::json!({}))
                        }
                        Some((ax, ay)) => {
                            let x1 = ax.min(x);
                            let y1 = ay.min(y);
                            let w = (x - ax).abs();
                            let h = (y - ay).abs();
                            if w < 5 || h < 5 {
                                p.anchor = None;
                                ("zone".to_string(), false, serde_json::json!({}))
                            } else {
                                (
                                    "zone".to_string(),
                                    true,
                                    serde_json::json!({ "x": x1, "y": y1, "w": w, "h": h }),
                                )
                            }
                        }
                    },
                    None => ("zone".to_string(), false, serde_json::json!({})),
                }
            };

            if done {
                let _ = app.emit(
                    "furryfox://overlay",
                    serde_json::json!({ "mode": mode, "payload": payload }),
                );
                close_picker(&app, &st);
                return;
            }

            let state = {
                let slot = st.picker.lock().unwrap();
                match slot.as_ref() {
                    Some(p) => serde_json::json!({
                        "anchor": p.anchor.is_some(),
                        "points": p.points.len(),
                        "mode": p.mode,
                    }),
                    None => serde_json::json!({}),
                }
            };
            let _ = app.emit("furryfox://picker", state);
        }

        if enter && !enter_prev {
            let payload = {
                let slot = st.picker.lock().unwrap();
                match slot.as_ref() {
                    Some(p) if p.mode == "points" && !p.points.is_empty() => {
                        let pts: Vec<serde_json::Value> = p
                            .points
                            .iter()
                            .map(|(px, py)| serde_json::json!({ "x": px, "y": py }))
                            .collect();
                        Some(serde_json::json!(pts))
                    }
                    _ => None,
                }
            };
            if let Some(pts) = payload {
                let _ = app.emit(
                    "furryfox://overlay",
                    serde_json::json!({ "mode": "points", "payload": { "points": pts } }),
                );
            }
            close_picker(&app, &st);
            return;
        }

        space_prev = space;
        enter_prev = enter;
    }
}
#[tauri::command]
pub fn overlay_commit(app: AppHandle, mode: String, payload: serde_json::Value) {
    let _ = app.emit("furryfox://overlay", serde_json::json!({ "mode": mode, "payload": payload }));
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}

#[tauri::command]
pub fn overlay_cancel(app: AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}


/// Проверка кликов: ждём N секунд и трижды кликаем в позиции курсора.
#[tauri::command]
pub fn test_click(st: State<'_, AppState>, delay_ms: u64, x: Option<i32>, y: Option<i32>) {
    let st = st.inner().clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        let cfg = st.config();
        for i in 0..3 {
            let (cx, cy) = win32::cursor_pos();
            let tx = x.unwrap_or(cx);
            let ty = y.unwrap_or(cy);
            if cfg.input_type == "keyboard" {
                win32::key_down(cfg.key_vk);
                std::thread::sleep(std::time::Duration::from_millis(30));
                win32::key_up(cfg.key_vk);
            } else {
                win32::mouse_down_at(tx, ty, &cfg.button);
                std::thread::sleep(std::time::Duration::from_millis(30));
                win32::mouse_up_at(tx, ty, &cfg.button);
            }
            st.note(&format!("Проверка: клик {}/3 → {tx}, {ty}", i + 1));
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        st.note("Проверка завершена — если клики не сработали, проверьте окно под курсором");
    });
}