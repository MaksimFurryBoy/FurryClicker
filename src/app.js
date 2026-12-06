/* FurryAutoClicker — логика интерфейса */

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const appWindow = window.__TAURI__.window.getCurrentWindow();

const $ = (id) => document.getElementById(id);
const N = (v, d = 0) => {
  const n = Number(String(v).replace(",", "."));
  return Number.isFinite(n) ? n : d;
};
const fmt = (n, digits = 0) =>
  n.toLocaleString("ru-RU", { minimumFractionDigits: digits, maximumFractionDigits: digits });
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

let cfg = null;
let live = { running: false, paused: false, count: 0, elapsedMs: 0, message: "Готов к работе" };
let capture = null;
let logLines = [];
let profiles = [];

/* ---------------- мелочи интерфейса ---------------- */

function toast(text) {
  const el = $("toast");
  el.textContent = text;
  el.classList.add("show");
  clearTimeout(el._t);
  el._t = setTimeout(() => el.classList.remove("show"), 1600);
}

function addLog(text) {
  const stamp = new Date().toTimeString().slice(0, 8);
  logLines.push(`<span style="color:var(--muted)">${stamp}</span> ${text}`);
  if (logLines.length > 200) logLines.shift();
  const box = $("logList");
  if (box) {
    box.innerHTML = logLines.join("<br>");
    box.scrollTop = box.scrollHeight;
  }
}

function openModal(id) {
  document.querySelectorAll(".modal.open").forEach((m) => m.classList.remove("open"));
  $(id).classList.add("open");
}
function closeModals() {
  document.querySelectorAll(".modal.open").forEach((m) => m.classList.remove("open"));
}

/* ---------------- конфиг ---------------- */

async function commit(partial, rerender = true) {
  cfg = Object.assign({}, cfg, partial);
  try {
    cfg = await invoke("set_config", { cfg });
  } catch (e) {
    toast("Не удалось сохранить настройки");
  }
  if (rerender) renderConfig();
  else renderDerived();
}

function seg(segEl, value) {
  if (!segEl) return;
  segEl.querySelectorAll("button").forEach((b) => {
    const on = b.dataset.val === String(value);
    b.classList.toggle("on", on);
    b.classList.toggle("lit", on);
  });
}

/* ---------------- слайдеры ---------------- */

const sliderCfg = {
  holdSlider: { max: 100, key: "holdPercent" },
  spreadSlider: { max: 90, key: "spreadPercent" },
};

function sliderVisual(id, value, max) {
  const box = $(id);
  const pct = Math.max(0, Math.min(1, value / max)) * 100;
  box.querySelector(".fill").style.width = pct + "%";
  box.querySelector(".knob").style.left = pct + "%";
}

function initSliders() {
  Object.entries(sliderCfg).forEach(([id, { max, key }]) => {
    const box = $(id);
    const move = (ev) => {
      const r = box.getBoundingClientRect();
      const x = Math.max(0, Math.min(1, (ev.clientX - r.left) / r.width));
      const val = Math.round(x * max);
      sliderVisual(id, val, max);
      commit({ [key]: val }, false);
    };
    box.addEventListener("pointerdown", (ev) => {
      box.setPointerCapture(ev.pointerId);
      move(ev);
      const onMove = (e2) => move(e2);
      const onUp = () => {
        box.removeEventListener("pointermove", onMove);
        box.removeEventListener("pointerup", onUp);
        renderConfig();
      };
      box.addEventListener("pointermove", onMove);
      box.addEventListener("pointerup", onUp);
    });
  });
}

/* ---------------- отрисовка ---------------- */

function renderConfig() {
  if (!cfg) return;

  document.documentElement.setAttribute("data-theme", cfg.theme === "light" ? "light" : "dark");
  $("th-dark").classList.toggle("on", cfg.theme !== "light");
  $("th-light").classList.toggle("on", cfg.theme === "light");

  const isMs = cfg.speedMode === "ms";
  seg(document.querySelector('[data-seg="speedMode"]'), isMs ? "ms" : "cps");
  $("rateRow").style.display = isMs ? "none" : "flex";
  $("intervalRow").style.display = isMs ? "flex" : "none";
  $("speedValue").value = trimNum(cfg.cps);
  $("speedUnit").value = cfg.rateUnit || "second";
  $("periodWrap").style.display = !isMs && cfg.rateUnit === "custom" ? "flex" : "none";
  $("speedPeriod").value = trimNum(cfg.ratePeriod);
  $("intervalValue").value = trimNum(cfg.intervalMs);
  $("speedHint").textContent = isMs
    ? "интервал между кликами, в миллисекундах"
    : "сколько кликов за выбранное время";

  seg(document.querySelector('[data-seg="hotkeyMode"]'), cfg.hotkeyMode);
  $("hotkeyCap").textContent = cfg.hotkeyLabel;
  $("hotkeyView").textContent = cfg.hotkeyLabel;

  seg(document.querySelector('[data-seg="inputType"]'), cfg.inputType);
  const isMouse = cfg.inputType !== "keyboard";
  $("mouseRow").style.display = isMouse ? "flex" : "none";
  $("keyboardRow").style.display = isMouse ? "none" : "flex";
  $("inputHint").textContent = isMouse ? "Мышь: ЛКМ, СКМ или ПКМ" : `Клавиатура: ${cfg.keyLabel}`;
  seg(document.querySelector('[data-seg="button"]'), cfg.button);
  seg(document.querySelector('[data-seg="doubleClick"]'), cfg.doubleClick ? "on" : "off");
  $("keyCap").textContent = cfg.keyLabel;

  $("cardLimit").classList.toggle("is-off", !cfg.limitEnabled);
  seg(document.querySelector('[data-seg="limitEnabled"]'), cfg.limitEnabled ? "on" : "off");
  seg(document.querySelector('[data-seg="limitKind"]'), cfg.limitKind);
  $("limitValue").value = trimNum(cfg.limitValue);

  seg(document.querySelector('[data-seg="holdMode"]'), cfg.holdMode);
  $("holdPercent").value = trimNum(cfg.holdPercent);
  sliderVisual("holdSlider", cfg.holdPercent, 100);

  $("cardSpread").classList.toggle("is-off", !cfg.spreadEnabled);
  seg(document.querySelector('[data-seg="spreadEnabled"]'), cfg.spreadEnabled ? "on" : "off");
  $("spreadPercent").value = trimNum(cfg.spreadPercent);
  sliderVisual("spreadSlider", cfg.spreadPercent, 90);

  $("cornerChip").classList.toggle("on", cfg.cornerEnabled);
  $("zonesChip").classList.toggle("on", cfg.zonesEnabled);
  $("pointsChip").classList.toggle("on", cfg.pointsEnabled);
  $("zonesCount").textContent = cfg.zones.length;
  $("pointsCount").textContent = cfg.points.length;
  $("profileName").textContent = cfg.profile;
  $("statusProfile").textContent = cfg.profile;
  $("legendProfile").textContent = `профиль «${cfg.profile}»`;

  seg(document.querySelector('[data-seg="cornerEnabled"]'), cfg.cornerEnabled ? "on" : "off");
  seg(document.querySelector('[data-seg="zonesEnabled"]'), cfg.zonesEnabled ? "on" : "off");
  seg(document.querySelector('[data-seg="pointsEnabled"]'), cfg.pointsEnabled ? "on" : "off");
  seg(document.querySelector('[data-seg="stopAtEnd"]'), cfg.stopAtEnd ? "on" : "off");
  seg(document.querySelector('[data-seg="alwaysOnTop"]'), cfg.alwaysOnTop ? "on" : "off");
  seg(document.querySelector('[data-seg="themeUi"]'), cfg.theme);
  $("cornerTL").value = cfg.cornerTl;
  $("cornerTR").value = cfg.cornerTr;
  $("cornerBL").value = cfg.cornerBl;
  $("cornerBR").value = cfg.cornerBr;

  renderZones();
  renderPoints();
  renderLegend();
  renderDerived();
  renderCat();
}

function intervalMs() {
  if (!cfg) return 50;
  if (cfg.speedMode === "ms") return Math.max(0.5, cfg.intervalMs);
  const period =
    cfg.rateUnit === "minute" ? 60000 :
    cfg.rateUnit === "hour" ? 3600000 :
    cfg.rateUnit === "custom" ? Math.max(0.01, cfg.ratePeriod) * 1000 : 1000;
  return Math.max(0.5, period / Math.max(0.0001, cfg.cps));
}

function renderDerived() {
  const interval = intervalMs();
  const perSec = 1000 / interval;

  $("speedNote").textContent = `${fmt(interval, interval < 10 ? 1 : 0)} мс`;
  $("intervalNote").textContent = `${fmt(perSec, perSec < 100 ? 1 : 0)} /с`;

  const holdMs = (interval * cfg.holdPercent) / 100;
  $("holdNote").textContent = cfg.holdMode === "hold"
    ? `${fmt(holdMs, holdMs < 10 ? 2 : 0)} мс`
    : "не задаётся";
  $("spreadNote").textContent = cfg.spreadEnabled ? `±${fmt(cfg.spreadPercent, 0)}%` : "выключен";

  $("limitNote").textContent = cfg.limitKind === "time"
    ? `≈ ${fmt(cfg.limitValue, 0)} сек`
    : `≈ ${fmt(cfg.limitValue / Math.max(0.01, perSec), 1)} сек`;

  $("cpsView").textContent = fmt(perSec, perSec < 100 ? 1 : 0);
  renderLegend();
}

function trimNum(v) {
  const n = Number(v);
  if (!Number.isFinite(n)) return "0";
  return String(Math.round(n * 100) / 100);
}

function renderLegend() {
  const btnName = { left: "ЛКМ", middle: "СКМ", right: "ПКМ" }[cfg.button] || "ЛКМ";
  $("legendClick").textContent = cfg.inputType === "keyboard" ? cfg.keyLabel : btnName;
  $("legendHold").textContent =
    cfg.holdMode === "hold" ? `зажатие ${fmt(cfg.holdPercent, 0)}%` : "клик";
}

function renderZones() {
  const box = $("zonesList");
  if (!cfg.zones.length) {
    box.innerHTML = '<div class="empty">Зон пока нет — нажмите «Добавить зону» и обведите область на экране.</div>';
    return;
  }
  const names = { stop: "Стоп", pause: "Пауза", start: "Старт" };
  box.innerHTML = cfg.zones
    .map(
      (z, i) => `
    <div class="item">
      <span class="num">${i + 1}</span>
      <span class="grow">${z.w}×${z.h} · x${z.x}, y${z.y}</span>
      <select data-zone-action="${i}" style="background:var(--sunken);border:1px solid var(--line);border-radius:8px;height:26px;padding:0 8px;font-size:11.5px;font-weight:700">
        ${["stop", "pause", "start"]
          .map((k) => `<option value="${k}" ${z.action === k ? "selected" : ""}>${names[k]}</option>`)
          .join("")}
      </select>
      <button class="del" data-del-zone="${i}" title="Удалить">✕</button>
    </div>`
    )
    .join("");
}

function renderPoints() {
  const box = $("pointsList");
  if (!cfg.points.length) {
    box.innerHTML = '<div class="empty">Точек пока нет — нажмите «Начать выбор» и отметьте места на экране.</div>';
    return;
  }
  box.innerHTML = cfg.points
    .map(
      (p, i) => `
    <div class="item">
      <span class="num">${i + 1}</span>
      <span class="grow">x ${p.x}, y ${p.y}</span>
      <button class="del" data-del-point="${i}" title="Удалить">✕</button>
    </div>`
    )
    .join("");
}

/* ---------------- кот ---------------- */

const cat = $("cat");
const catImgs = Array.from(document.querySelectorAll(".cat-img"));
let catPressed = false;
let catTimer = null;
const PRESS_MS = 2500;

function catBase() {
  return live.running ? "run" : "idle";
}

function renderCat() {
  const kind = catPressed ? "wink" : catBase();
  catImgs.forEach((img) => img.classList.toggle("show", img.dataset.kind === kind));
}

function pressCat() {
  catPressed = true;
  cat.classList.add("pressed");
  renderCat();
  clearTimeout(catTimer);
  catTimer = setTimeout(() => {
    catPressed = false;
    cat.classList.remove("pressed");
    renderCat();
  }, PRESS_MS);
}

cat.addEventListener("click", pressCat);

/* ---------------- живое состояние ---------------- */

function renderLive() {
  const running = live.running;
  const active = running && !live.paused;

  $("panel").classList.toggle("running", active);
  $("power").classList.toggle("on", running);
  $("state").textContent = live.paused ? "пауза" : running ? "работает" : "выкл";

  $("say").innerHTML = active
    ? "Кот кликает — <b>можно переключиться на другое окно</b>"
    : live.paused
    ? "Кот прилёг — <b>пауза</b>"
    : "Кот спит — кликер выключен";

  $("count").textContent = fmt(live.count);
  $("startBtn").querySelector("span").textContent = running
    ? live.paused
      ? "Продолжить"
      : "Пауза"
    : "Запустить";

  $("statusMsg").textContent = live.message || "Готов к работе";
  $("statusElapsed").textContent = running ? `прошло ${fmt(live.elapsedMs / 1000, 1)} с` : "";

  renderCat();
}

async function pollState() {
  try {
    live = await invoke("get_state");
    renderLive();
  } catch (e) {}
}

async function pollCursor() {
  try {
    const [x, y] = await invoke("cursor_position");
    $("statusCursor").textContent = `${x}, ${y}`;
  } catch (e) {}
}

/* ---------------- действия ---------------- */

async function start() {
  try {
    if (live.running) {
      if (live.paused) await invoke("resume");
      else await invoke("pause");
    } else {
      await invoke("start");
      addLog("<b>старт</b> кликер включён");
    }
    await pollState();
  } catch (e) {
    toast("Не удалось запустить кликер");
  }
}

async function stop() {
  try {
    await invoke("stop");
    addLog("<b>стоп</b> кликер остановлен");
    await pollState();
  } catch (e) {}
}

async function toggle() {
  try {
    await invoke("toggle");
    await pollState();
  } catch (e) {}
}

/* ---------------- захват клавиш ---------------- */

function beginCapture(kind) {
  capture = kind;
  const field = kind === "hotkey" ? $("hotkeyField") : $("keyField");
  field.classList.add("capturing");
  const cap = kind === "hotkey" ? $("hotkeyCap") : $("keyCap");
  cap.textContent = "…";
}

function endCapture() {
  $("hotkeyField").classList.remove("capturing");
  $("keyField").classList.remove("capturing");
  capture = null;
}

window.addEventListener("keydown", async (ev) => {
  if (capture) {
    ev.preventDefault();
    ev.stopPropagation();
    if (ev.key === "Escape") {
      endCapture();
      renderConfig();
      return;
    }
    const kind = capture;
    endCapture();
    const vk = await invoke("vk_from_code", { code: ev.code });
    if (!vk) {
      toast("Эту клавишу нельзя назначить");
      renderConfig();
      return;
    }
    const label = await invoke("key_label", { vk });
    if (kind === "hotkey") {
      await commit({ hotkeyVk: vk, hotkeyLabel: label });
      addLog(`<b>хоткей</b> теперь ${label}`);
    } else {
      await commit({ keyVk: vk, keyLabel: label });
    }
    return;
  }

  if (ev.key === "Escape") {
    if (document.querySelector(".modal.open")) {
      closeModals();
      return;
    }
    if (live.running) stop();
  }
  if (ev.key.toLowerCase() === "t" && document.activeElement.tagName !== "INPUT") {
    commit({ theme: cfg.theme === "dark" ? "light" : "dark" });
  }
});

/* ---------------- сегменты ---------------- */

const SEG_MAP = {
  speedMode: (v) => {
    if (v === "ms") return { speedMode: "ms", intervalMs: intervalMs() };
    return { speedMode: "rate", cps: Math.max(0.001, 1000 / intervalMs()) };
  },
  hotkeyMode: (v) => ({ hotkeyMode: v }),
  inputType: (v) => ({ inputType: v }),
  button: (v) => ({ button: v }),
  doubleClick: (v) => ({ doubleClick: v === "on" }),
  limitEnabled: (v) => ({ limitEnabled: v === "on" }),
  limitKind: (v) => ({ limitKind: v }),
  holdMode: (v) => ({ holdMode: v }),
  spreadEnabled: (v) => ({ spreadEnabled: v === "on" }),
  cornerEnabled: (v) => ({ cornerEnabled: v === "on" }),
  zonesEnabled: (v) => ({ zonesEnabled: v === "on" }),
  pointsEnabled: (v) => ({ pointsEnabled: v === "on" }),
  stopAtEnd: (v) => ({ stopAtEnd: v === "on" }),
  alwaysOnTop: (v) => ({ alwaysOnTop: v === "on" }),
  themeUi: (v) => ({ theme: v }),
};

document.querySelectorAll(".seg[data-seg]").forEach((el) => {
  const name = el.dataset.seg;
  if (!SEG_MAP[name]) return;
  el.querySelectorAll("button").forEach((b) => {
    b.addEventListener("click", () => {
      commit(SEG_MAP[name](b.dataset.val));
      if (name === "alwaysOnTop") invoke("set_always_on_top", { value: b.dataset.val === "on" });
      if (name === "themeUi") addLog(`<b>тема</b> ${b.dataset.val === "dark" ? "тёмная" : "светлая"}`);
    });
  });
});

/* ---------------- поля ---------------- */

function onNumber(id, fn) {
  const el = $(id);
  el.addEventListener("change", fn);
  el.addEventListener("blur", fn);
}

onNumber("speedValue", () => {
  commit({ cps: Math.max(0.001, Math.min(1000000, N($("speedValue").value, cfg.cps))) });
});
onNumber("intervalValue", () => {
  commit({ intervalMs: Math.max(0.5, Math.min(3600000, N($("intervalValue").value, cfg.intervalMs))) });
});
onNumber("speedPeriod", () => {
  commit({ ratePeriod: Math.max(0.01, Math.min(86400, N($("speedPeriod").value, cfg.ratePeriod))) });
});
$("speedUnit").addEventListener("change", () => commit({ rateUnit: $("speedUnit").value }));

onNumber("limitValue", () => {
  const v = Math.max(1, Math.round(N($("limitValue").value, cfg.limitValue)));
  commit({ limitValue: v });
});

onNumber("holdPercent", () => {
  const v = Math.max(0, Math.min(100, N($("holdPercent").value, cfg.holdPercent)));
  commit({ holdPercent: v });
});

onNumber("spreadPercent", () => {
  const v = Math.max(0, Math.min(90, N($("spreadPercent").value, cfg.spreadPercent)));
  commit({ spreadPercent: v });
});

["cornerTL", "cornerTR", "cornerBL", "cornerBR"].forEach((id, i) => {
  onNumber(id, () => {
    const key = ["cornerTl", "cornerTr", "cornerBl", "cornerBr"][i];
    commit({ [key]: Math.max(0, Math.round(N($(id).value, cfg[key]))) }, false);
  });
});

/* ---------------- кнопки ---------------- */

$("startBtn").addEventListener("click", start);
$("stopBtn").addEventListener("click", stop);
$("power").addEventListener("click", toggle);
$("hotkeyEdit").addEventListener("click", () => beginCapture("hotkey"));
$("hotkeyField").addEventListener("click", () => beginCapture("hotkey"));
$("keyEdit").addEventListener("click", () => beginCapture("key"));
$("keyField").addEventListener("click", () => beginCapture("key"));

$("winMin").addEventListener("click", () => appWindow.minimize());
$("winMax").addEventListener("click", () => appWindow.toggleMaximize());
$("winClose").addEventListener("click", () => appWindow.close());

$("th-dark").addEventListener("click", () => commit({ theme: "dark" }));
$("th-light").addEventListener("click", () => commit({ theme: "light" }));

document.querySelectorAll("[data-close]").forEach((b) => b.addEventListener("click", closeModals));
document.querySelectorAll(".modal").forEach((m) =>
  m.addEventListener("mousedown", (e) => {
    if (e.target === m) closeModals();
  })
);

$("settingsBtn").addEventListener("click", () => openModal("mSettings"));
function startSpotTest(delayMs = 5000, pos = null) {
  invoke("test_click", { delayMs, x: pos ? pos.x : null, y: pos ? pos.y : null });
  toast("Кликну 3 раза через " + Math.round(delayMs / 1000) + " с — откройте нужное окно");
  addLog(`<b>проверка</b> клики через ${Math.round(delayMs / 1000)} с`);
}
$("spotBtn").addEventListener("click", () => startSpotTest());
if (window.__quickTest) {
  startSpotTest(5000, window.__quickTest);
}
$("logBtn").addEventListener("click", () => openModal("mLog"));
$("zonesBtn").addEventListener("click", () => openModal("mZones"));
$("zonesChip").addEventListener("click", () => openModal("mZones"));
$("pointsBtn").addEventListener("click", () => openModal("mPoints"));
$("pointsChip").addEventListener("click", () => openModal("mPoints"));
$("cornerChip").addEventListener("click", () => openModal("mCorner"));
$("profilesBtn").addEventListener("click", openProfiles);
$("profileChip").addEventListener("click", openProfiles);

$("clearLog").addEventListener("click", () => {
  logLines = [];
  $("logList").innerHTML = "";
});

/* ---------------- зоны и точки ---------------- */

$("addZoneBtn").addEventListener("click", async () => {
  closeModals();
  try {
    await invoke("open_overlay", { mode: "zone" });
  } catch (e) {
    toast("Не удалось открыть выбор области");
  }
});

$("pickPointsBtn").addEventListener("click", async () => {
  closeModals();
  try {
    await invoke("open_overlay", { mode: "points" });
  } catch (e) {
    toast("Не удалось открыть выбор точек");
  }
});

document.addEventListener("click", async (e) => {
  const delZone = e.target.closest("[data-del-zone]");
  if (delZone) {
    const zones = cfg.zones.slice();
    zones.splice(Number(delZone.dataset.delZone), 1);
    commit({ zones });
    return;
  }
  const delPoint = e.target.closest("[data-del-point]");
  if (delPoint) {
    const points = cfg.points.slice();
    points.splice(Number(delPoint.dataset.delPoint), 1);
    commit({ points });
  }
});

document.addEventListener("change", async (e) => {
  const sel = e.target.closest("[data-zone-action]");
  if (sel) {
    const i = Number(sel.dataset.zoneAction);
    const zones = cfg.zones.map((z, idx) => (idx === i ? { ...z, action: sel.value } : z));
    commit({ zones });
  }
});

$("clearZones").addEventListener("click", () => commit({ zones: [] }));
$("clearPoints").addEventListener("click", () => commit({ points: [] }));

listen("furryfox://overlay", async (ev) => {
  const { mode, payload } = ev.payload;
  if (mode === "zone" && payload && payload.w > 4 && payload.h > 4) {
    const zones = cfg.zones.concat([
      {
        id: Date.now(),
        x: Math.round(payload.x),
        y: Math.round(payload.y),
        w: Math.round(payload.w),
        h: Math.round(payload.h),
        action: "pause",
      },
    ]);
    await commit({ zones, zonesEnabled: true });
    addLog(`<b>зона</b> ${Math.round(payload.w)}×${Math.round(payload.h)} добавлена`);
    openModal("mZones");
  }
  if (mode === "points" && Array.isArray(payload?.points) && payload.points.length) {
    const points = cfg.points.concat(
      payload.points.map((p) => ({ x: Math.round(p.x), y: Math.round(p.y) }))
    );
    await commit({ points, pointsEnabled: true });
    addLog(`<b>точки</b> добавлено ${payload.points.length}`);
    openModal("mPoints");
  }
});

/* ---------------- профили ---------------- */

async function openProfiles() {
  await refreshProfiles();
  openModal("mProfiles");
}

async function refreshProfiles() {
  profiles = await invoke("list_profiles");
  $("profilesList").innerHTML = profiles
    .map(
      (name) => `
    <div class="item">
      <span class="num">${name === cfg.profile ? "✓" : ""}</span>
      <span class="grow">${esc(name)}</span>
      <button class="btn" style="height:26px;font-size:11px" data-load="${esc(name)}">Загрузить</button>
      <button class="del" data-del-profile="${esc(name)}" title="Удалить">✕</button>
    </div>`
    )
    .join("");
}

$("saveProfileBtn").addEventListener("click", async () => {
  const name = $("newProfileName").value.trim();
  if (!name) {
    toast("Введите название профиля");
    return;
  }
  try {
    profiles = await invoke("save_profile", { name });
    cfg = await invoke("get_config");
    $("newProfileName").value = "";
    renderConfig();
    await refreshProfiles();
    addLog(`<b>профиль</b> сохранён «${esc(name)}»`);
    toast("Профиль сохранён");
  } catch (e) {
    toast(String(e));
  }
});

document.addEventListener("click", async (e) => {
  const load = e.target.closest("[data-load]");
  if (load) {
    cfg = await invoke("load_profile", { name: load.dataset.load });
    renderConfig();
    await refreshProfiles();
    addLog(`<b>профиль</b> загружен «${esc(cfg.profile)}»`);
    toast("Профиль загружен");
    return;
  }
  const del = e.target.closest("[data-del-profile]");
  if (del) {
    try {
      profiles = await invoke("delete_profile", { name: del.dataset.delProfile });
      await refreshProfiles();
    } catch (err) {
      toast(String(err));
    }
  }
});

/* ---------------- сброс ---------------- */

$("resetAll").addEventListener("click", async () => {
  const fresh = {
    speedMode: "rate",
    cps: 20,
    intervalMs: 50,
    rateUnit: "second",
    ratePeriod: 1,
    inputType: "mouse",
    button: "left",
    keyVk: 69,
    keyLabel: "E",
    doubleClick: false,
    holdMode: "click",
    holdPercent: 1,
    hotkeyVk: 115,
    hotkeyLabel: "F4",
    hotkeyMode: "toggle",
    limitEnabled: false,
    limitKind: "clicks",
    limitValue: 1000,
    spreadEnabled: false,
    spreadPercent: 0,
    cornerEnabled: false,
    cornerTl: 50,
    cornerTr: 40,
    cornerBl: 50,
    cornerBr: 40,
    zonesEnabled: false,
    zones: [],
    pointsEnabled: false,
    points: [],
    stopAtEnd: false,
    theme: cfg.theme,
    alwaysOnTop: false,
    profile: "Основной",
  };
  cfg = await invoke("set_config", { cfg: fresh });
  renderConfig();
  toast("Настройки сброшены");
  addLog("<b>сброс</b> настройки по умолчанию");
});

/* ---------------- старт ---------------- */

async function boot() {
  cfg = await invoke("get_config");

  try {
    live = await invoke("get_state");
  } catch (e) {}

  try {
    const [w, h] = await invoke("screen_size");
    $("screenSize").textContent = `${w} × ${h} px`;
  } catch (e) {}

  initSliders();
  renderConfig();
  renderLive();

  addLog("FurryAutoClicker запущен");
  addLog(`<b>профиль</b> «${esc(cfg.profile)}»`);

  setInterval(pollState, 120);
  setInterval(pollCursor, 400);

  if (cfg.alwaysOnTop) invoke("set_always_on_top", { value: true });
}

boot();
