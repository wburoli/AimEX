use crate::logo::{get_logo_data_uri, get_logo_svg};

pub fn render_html_page() -> String {
    HTML_PAGE
        .replace("__AIMEX_LOGO_SVG__", &get_logo_svg(28))
        .replace("__AIMEX_FAVICON__", &get_logo_data_uri())
}

const HTML_PAGE: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<meta name="theme-color" content="#070b14">
<link rel="icon" type="image/png" href="__AIMEX_FAVICON__">
<title>AimEX — Studio Control Center</title>
<style>
:root {
    --bg: #070b14;
    --panel: rgba(15, 23, 40, .82);
    --panel-solid: #0f1728;
    --panel-alt: rgba(24, 37, 60, .55);
    --border: rgba(160, 200, 255, .11);
    --border-bright: rgba(125, 200, 255, .28);
    --text: #edf5ff;
    --muted: #8497b0;
    --blue: #56c2ff;
    --cyan: #48e5e2;
    --purple: #a78bfa;
    --green: #34d399;
    --red: #fb7185;
    --yellow: #fbbf24;
    --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    --font: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, sans-serif;
}

* { box-sizing: border-box; margin: 0; padding: 0; }

body {
    min-height: 100vh;
    color: var(--text);
    font-family: var(--font);
    font-size: 13px;
    background:
        radial-gradient(ellipse at 12% 0%, rgba(56, 189, 248, .16), transparent 40%),
        radial-gradient(ellipse at 92% 10%, rgba(167, 139, 250, .13), transparent 36%),
        radial-gradient(ellipse at 50% 100%, rgba(52, 211, 153, .06), transparent 42%),
        var(--bg);
}

button, input { font: inherit; }
button { cursor: pointer; }

.app {
    min-height: 100vh;
    display: grid;
    grid-template-columns: 248px minmax(0, 1fr);
}

.sidebar {
    position: sticky;
    top: 0;
    height: 100vh;
    padding: 24px 16px;
    display: flex;
    flex-direction: column;
    background: rgba(7, 12, 23, .85);
    border-right: 1px solid var(--border);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    z-index: 10;
}

.brand {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 8px 30px;
}

.brand-icon {
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border-radius: 11px;
    border: 1px solid rgba(255, 255, 255, .2);
    background: #0a0a0a;
    box-shadow: 0 4px 18px rgba(0, 0, 0, .45);
    flex-shrink: 0;
}

.brand-name { font-size: 14px; font-weight: 800; letter-spacing: 1.4px; }
.brand-sub { color: var(--muted); font: 9px var(--mono); letter-spacing: 1.8px; margin-top: 4px; }
.nav-label { padding: 0 12px; margin-bottom: 10px; color: #60748e; font: 10px var(--mono); letter-spacing: 1.6px; }

.nav-item {
    width: 100%;
    height: 46px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px;
    margin-bottom: 6px;
    border: 1px solid transparent;
    border-radius: 11px;
    background: transparent;
    color: #93a6be;
    text-align: left;
    font-size: 12px;
    font-weight: 600;
    transition: .18s ease;
}

.nav-item:hover {
    color: var(--text);
    background: rgba(86, 194, 255, .08);
    border-color: var(--border);
}

.nav-item.active {
    color: #bae6fd;
    border-color: rgba(86, 194, 255, .24);
    background: linear-gradient(110deg, rgba(56, 189, 248, .18), rgba(167, 139, 250, .08));
    box-shadow: inset 3px 0 0 var(--blue), 0 6px 20px rgba(0, 0, 0, .18);
}

.sidebar-bottom { margin-top: auto; }
.connection-card {
    padding: 14px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgba(255, 255, 255, .025);
}
.connection-title { color: var(--muted); font: 9px var(--mono); letter-spacing: 1px; margin-bottom: 10px; }
.connection-status { display: flex; align-items: center; gap: 8px; color: #dcecff; font-size: 11px; font-weight: 600; }

.dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    display: inline-block;
    background: var(--green);
    box-shadow: 0 0 10px var(--green);
    flex-shrink: 0;
}

.version { padding: 16px 4px 0; color: #526780; font: 9px var(--mono); letter-spacing: 1px; }

.main {
    width: 100%;
    max-width: 1780px;
    margin: 0 auto;
    padding: 32px clamp(20px, 3vw, 48px) 34px;
    min-width: 0;
}

.topbar {
    position: relative;
    isolation: isolate;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 20px 22px;
    margin-bottom: 22px;
    border: 1px solid rgba(153, 195, 239, .15);
    border-radius: 18px;
    background: linear-gradient(120deg, rgba(19, 34, 55, .92), rgba(12, 21, 37, .90));
    box-shadow: 0 16px 42px rgba(0, 0, 0, .20), inset 0 1px 0 rgba(255, 255, 255, .035);
    overflow: hidden;
}

.eyebrow { color: #70e8e0; font: 10px var(--mono); letter-spacing: 2.2px; margin-bottom: 8px; }
h1 { font-size: clamp(25px, 3vw, 35px); font-weight: 800; letter-spacing: -1.25px; }
.subtitle { color: #9aacc3; font-size: 12px; margin-top: 6px; line-height: 1.55; }
.top-actions { display: flex; align-items: center; justify-content: flex-end; gap: 9px; flex-wrap: wrap; }

.chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    padding: 9px 13px;
    color: #c7d8eb;
    font: 11px var(--mono);
    background: rgba(4, 11, 21, .42);
    border: 1px solid rgba(153, 195, 239, .14);
    border-radius: 11px;
}

.status-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    padding: 9px 13px;
    border: 1px solid rgba(251, 191, 36, .25);
    border-radius: 11px;
    color: var(--yellow);
    background: rgba(255, 209, 102, .075);
    font: 10px var(--mono);
    letter-spacing: 1px;
}
.status-pill .dot { background: var(--yellow); box-shadow: 0 0 10px var(--yellow); }

.btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 42px;
    padding: 0 16px;
    border: 1px solid transparent;
    border-radius: 11px;
    color: #051320;
    font-size: 11px;
    font-weight: 800;
    letter-spacing: .75px;
    transition: .18s;
}

.btn-primary {
    color: #041321;
    background: linear-gradient(115deg, #a1e6ff, #55c5fa 58%, #47b5ed);
    box-shadow: 0 7px 24px rgba(56, 189, 248, .20), inset 0 1px 0 rgba(255, 255, 255, .45);
}
.btn-primary:hover { transform: translateY(-2px); box-shadow: 0 10px 28px rgba(56, 189, 248, .32); }
.btn-stop { color: white; background: linear-gradient(115deg, #fb7185, #e11d48); box-shadow: 0 7px 24px rgba(244, 63, 94, .16); }
.btn-ghost {
    color: #d0deee;
    background: rgba(255, 255, 255, .045);
    border: 1px solid rgba(151, 190, 230, .16);
    min-height: 32px;
    padding: 0 11px;
    font-size: 10px;
}
.btn-ghost:hover { color: white; border-color: rgba(105, 208, 255, .38); background: rgba(56, 189, 248, .12); }
.btn-warn { color: #090d16; background: linear-gradient(115deg, #fcd34d, #f59e0b); min-height: 30px; padding: 0 11px; font-size: 10px; }
.btn:disabled { opacity: .55; cursor: not-allowed; }

.page-section { display: none; }
.page-section.active { display: block; }

.metrics { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 15px; margin-bottom: 20px; }
.metric {
    position: relative;
    overflow: hidden;
    padding: 19px 20px;
    min-width: 0;
    border: 1px solid rgba(153, 192, 233, .14);
    border-radius: 16px;
    background: linear-gradient(145deg, rgba(22, 36, 59, .94), rgba(10, 19, 34, .94));
    transition: .18s;
}
.metric:hover { border-color: rgba(105, 208, 255, .34); transform: translateY(-2px); }
.metric-head { color: #91a7c1; font: 9px var(--mono); letter-spacing: 1.15px; }
.metric-value { margin-top: 14px; color: var(--metric-color); font: 26px var(--mono); font-weight: 700; letter-spacing: -.5px; overflow-wrap: anywhere; }
.metric-foot { margin-top: 5px; color: #8195ae; font-size: 10px; }

.workspace { display: grid; grid-template-columns: minmax(0, 1.12fr) minmax(340px, .88fr); gap: 18px; align-items: start; }
.column { display: flex; flex-direction: column; gap: 18px; min-width: 0; }
.card {
    min-width: 0;
    padding: 21px;
    border: 1px solid rgba(153, 192, 233, .14);
    border-radius: 17px;
    background: linear-gradient(145deg, rgba(17, 30, 50, .94), rgba(10, 18, 32, .94));
    box-shadow: 0 14px 36px rgba(0, 0, 0, .19);
}
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 18px; }
.card-title { display: flex; align-items: center; gap: 8px; color: #edf6ff; font-size: 13px; font-weight: 700; }
.card-subtitle { color: #8b9fb8; font-size: 10px; margin-top: 4px; }
.live-tag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 9px;
    border: 1px solid rgba(52, 211, 153, .22);
    border-radius: 8px;
    background: rgba(52, 211, 153, .08);
    color: var(--green);
    font: 9px var(--mono);
    letter-spacing: 1px;
}

.preview-frame {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 320px;
    overflow: hidden;
    border: 1px solid rgba(118, 190, 240, .20);
    border-radius: 14px;
    background:
        linear-gradient(rgba(105, 160, 210, .045) 1px, transparent 1px),
        linear-gradient(90deg, rgba(105, 160, 210, .045) 1px, transparent 1px),
        #050a13;
    background-size: 24px 24px;
}
.preview-frame img { display: block; width: 100%; max-height: 520px; min-height: 310px; object-fit: contain; position: relative; z-index: 1; cursor: crosshair; }
.preview-placeholder { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; color: #7891ad; font-size: 11px; z-index: 2; pointer-events: none; }
.preview-overlay { position: absolute; z-index: 3; top: 12px; left: 12px; right: 12px; display: flex; justify-content: space-between; gap: 8px; pointer-events: none; flex-wrap: wrap; }
.overlay-group { display: flex; gap: 6px; }
.overlay-label { padding: 6px 9px; border: 1px solid rgba(139, 193, 237, .22); border-radius: 7px; background: rgba(4, 11, 21, .82); color: #c7e2fb; font: 9px var(--mono); letter-spacing: .8px; }
.preview-bottom { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 10px; margin-top: 12px; color: #8b9eb6; font: 10px var(--mono); }
.preview-bottom strong { color: #5de2ae; font-weight: 600; }

.setting-group { margin-bottom: 21px; }
.setting-group:last-child { margin-bottom: 0; }
.setting-label { display: flex; justify-content: space-between; align-items: center; gap: 10px; margin-bottom: 8px; color: #d9e6f5; font-size: 11px; font-weight: 600; }
.setting-value { padding: 4px 8px; border: 1px solid rgba(105, 208, 255, .24); border-radius: 7px; color: #b9e8ff; background: rgba(56, 189, 248, .105); font: 10px var(--mono); }

input[type=range] { appearance: none; width: 100%; height: 7px; border-radius: 10px; outline: none; background: linear-gradient(90deg, var(--blue) 0%, #263347 0%); cursor: pointer; }
input[type=range]::-webkit-slider-thumb { appearance: none; width: 17px; height: 17px; border: 3px solid #69d0ff; border-radius: 50%; background: #f0f9ff; box-shadow: 0 0 16px rgba(86, 194, 255, .38); }
.range-limits { display: flex; justify-content: space-between; margin-top: 6px; color: #758ba6; font: 9px var(--mono); }

.segmented { display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: 8px; }
.seg-btn { min-height: 37px; padding: 9px 10px; border: 1px solid rgba(151, 190, 230, .15); border-radius: 10px; background: rgba(255, 255, 255, .035); color: #a9bad0; font-size: 11px; font-weight: 600; transition: .16s ease; }
.seg-btn.active { color: #e8f7ff; border-color: rgba(105, 208, 255, .46); background: linear-gradient(110deg, rgba(56, 189, 248, .18), rgba(139, 92, 246, .10)); }

.input-row { display: flex; gap: 8px; align-items: stretch; }
.select-input { flex: 1; min-width: 0; min-height: 38px; padding: 9px 11px; border: 1px solid rgba(143, 187, 232, .22); border-radius: 10px; background: #0a1423; color: #eff7ff; font-size: 11px; font-weight: 600; outline: none; cursor: pointer; }

.color-display { display: flex; align-items: center; gap: 12px; padding: 12px; margin-bottom: 16px; border: 1px solid rgba(151, 190, 230, .16); border-radius: 13px; background: rgba(255, 255, 255, .03); }
.color-swatch { width: 44px; height: 44px; flex-shrink: 0; border: 2px solid rgba(255, 255, 255, .24); border-radius: 11px; background: #ff0000; }
.color-info { flex: 1; min-width: 0; }
.color-info small { display: block; color: var(--muted); font-size: 9px; letter-spacing: 1px; margin-bottom: 4px; }
.hex-input-row { display: flex; align-items: center; gap: 6px; }
.hex-input { width: 96px; padding: 5px 8px; border: 1px solid rgba(143, 187, 232, .22); border-radius: 10px; background: #0a1423; color: #eff7ff; font: 12px var(--mono); text-transform: uppercase; outline: none; }
input[type=color] { width: 44px; height: 44px; padding: 3px; border: 1px solid var(--border-bright); border-radius: 11px; background: #132136; cursor: pointer; flex-shrink: 0; }
.presets { display: flex; gap: 9px; flex-wrap: wrap; }
.preset { width: 30px; height: 30px; border: 2px solid rgba(255, 255, 255, .16); border-radius: 10px; transition: .15s; }
.preset:hover { transform: scale(1.12); border-color: white; }

.info-row { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 11px 0; border-bottom: 1px solid rgba(151, 190, 230, .10); font-size: 11px; }
.info-row:last-child { border: 0; padding-bottom: 0; }
.info-row span { color: #9aadc3; }
.info-row strong { color: #e4effc; font: 10px var(--mono); text-align: right; overflow-wrap: anywhere; }

.footer { display: flex; justify-content: space-between; flex-wrap: wrap; gap: 10px; margin-top: 24px; padding-top: 16px; border-top: 1px solid rgba(151, 190, 230, .12); color: #7389a4; font: 9px var(--mono); letter-spacing: .6px; }
.toast { position: fixed; right: 24px; bottom: 24px; z-index: 2000; padding: 11px 16px; border: 1px solid rgba(105, 208, 255, .32); border-radius: 12px; color: #e5f3ff; background: rgba(12, 27, 46, .94); font-size: 11px; opacity: 0; transform: translateY(10px); transition: .2s; pointer-events: none; }
.toast.show { opacity: 1; transform: translateY(0); }

.cfg-tabs { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 16px; padding: 6px; border-radius: 14px; background: rgba(10, 17, 30, .78); border: 1px solid var(--border); }
.cfg-tab { flex: 1 1 140px; min-height: 40px; padding: 8px 14px; border: 1px solid transparent; border-radius: 10px; background: transparent; color: var(--muted); font-size: 12px; font-weight: 700; transition: .16s ease; }
.cfg-tab.active { color: #e4f6ff; background: linear-gradient(110deg, rgba(56, 189, 248, .22), rgba(167, 139, 250, .14)); border-color: rgba(105, 208, 255, .32); }
.cfg-panel { display: none; }
.cfg-panel.active { display: block; }

@media (max-width: 1100px) {
    .app { grid-template-columns: 74px minmax(0, 1fr); }
    .sidebar { align-items: center; padding: 20px 10px; }
    .brand-text, .nav-label, .nav-item span, .sidebar-bottom { display: none; }
    .nav-item { justify-content: center; width: 46px; height: 46px; padding: 0; }
    .workspace { grid-template-columns: 1fr; }
}
@media (max-width: 760px) {
    .metrics { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .topbar { flex-direction: column; align-items: flex-start; }
}
</style>
</head>
<body>

<div class="app">
    <aside class="sidebar">
        <div class="brand">
            <div class="brand-icon">__AIMEX_LOGO_SVG__</div>
            <div class="brand-text">
                <div class="brand-name">AimEX</div>
                <div class="brand-sub">RUST NATIVE STUDIO</div>
            </div>
        </div>

        <div class="nav-label">WORKSPACE</div>

        <button class="nav-item active" data-page="dashboard" onclick="switchPage('dashboard')">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/></svg>
            <span>Dashboard</span>
        </button>

        <button class="nav-item" data-page="sensor" onclick="switchPage('sensor')">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><circle cx="12" cy="12" r="3"/></svg>
            <span>Live Sensor</span>
        </button>

        <button class="nav-item" data-page="config" onclick="switchPage('config')">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/></svg>
            <span>Configuration</span>
        </button>

        <div class="sidebar-bottom">
            <div class="connection-card">
                <div class="connection-title">SYSTEM CONNECTION</div>
                <div class="connection-status">
                    <span class="dot" id="sidebarDot"></span>
                    <span id="connectionText">Connecting...</span>
                </div>
            </div>
            <div class="version">AimEX STUDIO // V3.0</div>
        </div>
    </aside>

    <main class="main">
        <header class="topbar">
            <div>
                <div class="eyebrow" id="pageEyebrow">SYSTEM OVERVIEW / 01</div>
                <h1 id="pageTitle">Dashboard</h1>
                <p class="subtitle" id="pageSubtitle">Live preview, resource telemetry, and instant scanner control.</p>
            </div>

            <div class="top-actions">
                <div class="chip clock-chip" id="clock">00:00:00</div>
                <div class="chip" id="resourceBadge">0.0 MB | 0.00 ms</div>

                <div class="status-pill" id="statusPill">
                    <span class="dot"></span>
                    <span id="statusText">STANDBY</span>
                </div>

                <button class="btn btn-primary" id="toggleBtn" onclick="toggleRunning()">
                    START SCANNER
                </button>
            </div>
        </header>

        <div id="sharedPreviewCard" class="card" style="display:none">
            <div class="card-head">
                <div>
                    <div class="card-title">Live Sensor Preview</div>
                    <div class="card-subtitle">Click anywhere on the preview image to sample a target color</div>
                </div>
                <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                    <button class="btn btn-ghost" id="maskModeBtn" onclick="togglePreviewMode()">MASK VIEW</button>
                    <button class="btn btn-ghost" id="pauseStreamBtn" onclick="togglePreviewStream()">PAUSE STREAM</button>
                    <div class="live-tag"><span class="dot" id="previewLiveDot"></span> <span id="previewTagText">LIVE</span></div>
                </div>
            </div>

            <div class="preview-frame">
                <img id="streamImg" src="/video_feed" alt="Live sensor feed" onload="previewLoaded()" onerror="previewError()" onclick="sampleColorFromPreview(event)">
                <canvas id="sampleCanvas" style="display:none"></canvas>

                <div class="preview-placeholder" id="previewPlaceholder">
                    <span>Waiting for sensor feed...</span>
                </div>

                <div class="preview-overlay">
                    <div class="overlay-group">
                        <div class="overlay-label" id="previewState">STANDBY</div>
                        <div class="overlay-label" id="previewFpsBadge">0.0 FPS</div>
                    </div>
                    <div class="overlay-group">
                        <div class="overlay-label" id="previewTargetBadge">TARGET: None</div>
                        <div class="overlay-label">CLICK FEED TO PICK COLOR</div>
                    </div>
                </div>
            </div>

            <div class="preview-bottom">
                <span>STREAM: <strong id="feedStatus">CONNECTING...</strong></span>
                <span id="previewColorBadge">ACTIVE COLOR: #FF0000</span>
            </div>
        </div>

        <section class="page-section active" id="dashboardPage">
            <section class="metrics">
                <div class="metric" style="--metric-color:#a78bfa">
                    <div class="metric-head">SCAN FREQUENCY</div>
                    <div class="metric-value" id="fpsStat">0.0</div>
                    <div class="metric-foot">Frames per second</div>
                </div>
                <div class="metric" style="--metric-color:#34d399">
                    <div class="metric-head">ENGINE STATUS</div>
                    <div class="metric-value" id="engineMetric">IDLE</div>
                    <div class="metric-foot">Processing state</div>
                </div>
                <div class="metric" style="--metric-color:#fbbf24">
                    <div class="metric-head">TARGET POSITION</div>
                    <div class="metric-value" id="targetMetric" style="font-size:18px">None</div>
                    <div class="metric-foot">Detected screen coords</div>
                </div>
                <div class="metric" style="--metric-color:#56c2ff">
                    <div class="metric-head">MEMORY / LATENCY</div>
                    <div class="metric-value" id="ramMetric" style="font-size:18px">0.0 MB</div>
                    <div class="metric-foot" id="latencyFoot">Frame time: 0.00 ms</div>
                </div>
            </section>

            <section class="workspace">
                <div class="column">
                    <div id="dashboardPreviewSlot"></div>
                </div>

                <div class="column">
                    <div class="card">
                        <div class="card-head">
                            <div>
                                <div class="card-title">System &amp; Detection Telemetry</div>
                                <div class="card-subtitle">Real-time host engine metrics</div>
                            </div>
                            <div class="live-tag"><span class="dot"></span> ONLINE</div>
                        </div>

                        <div class="info-row"><span>Backend connection</span><strong id="backendStatus">CONNECTING</strong></div>
                        <div class="info-row"><span>Detection state</span><strong id="detectionState">PAUSED</strong></div>
                        <div class="info-row"><span>Hold key state</span><strong id="holdKeyState">ALWAYS / OFF</strong></div>
                        <div class="info-row"><span>Auto-click</span><strong id="autoClickState">OFF</strong></div>
                        <div class="info-row"><span>Coordinates</span><strong id="targetCoordinates">None</strong></div>
                        <div class="info-row"><span>Active color</span><strong id="activeColor">#FF0000</strong></div>
                        <div class="info-row"><span>Scan frequency</span><strong id="scanFrequency">0.0 FPS</strong></div>
                        <div class="info-row"><span>Input / Capture</span><strong id="modeOverview">MOUSE_EVENT / 3D CENTER / FOV</strong></div>
                        <div class="info-row"><span>Compute / Capture</span><strong id="hardwareOverview">AUTO</strong></div>
                        <div class="info-row">
                            <span>Privilege Status</span>
                            <div style="display:flex;align-items:center;gap:8px">
                                <strong id="privilegeStatus">CHECKING</strong>
                                <button class="btn btn-warn" id="elevateBtn" style="display:none" onclick="elevateAdmin()">Elevate to Admin</button>
                            </div>
                        </div>
                        <div class="info-row"><span>Host RAM usage</span><strong id="hostRam">0.0 MB</strong></div>
                        <div class="info-row"><span>Config file</span><strong id="configPathVal">AppData\Roaming\Aimex\config.txt</strong></div>
                        <div class="info-row">
                            <span>Public tunnel URL</span>
                            <div style="display:flex;align-items:center;gap:8px;min-width:0">
                                <strong id="tunnelUrlVal" style="max-width:190px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">Connecting...</strong>
                                <button class="btn btn-ghost" id="copyTunnelBtn" style="display:none;min-height:26px;padding:0 9px" onclick="copyTunnelUrl()">COPY LINK</button>
                            </div>
                        </div>
                        <div class="info-row"><span>Preview state</span><strong id="dashboardFeedStatus">WAITING</strong></div>
                    </div>
                </div>
            </section>
        </section>

        <section class="page-section" id="sensorPage">
            <div id="sensorPreviewSlot"></div>

            <div class="metrics" style="margin-top:16px">
                <div class="metric" style="--metric-color:#a78bfa">
                    <div class="metric-head">SCAN FREQUENCY</div>
                    <div class="metric-value" id="sensorFps">0.0</div>
                    <div class="metric-foot">Frames per second</div>
                </div>
                <div class="metric" style="--metric-color:#34d399">
                    <div class="metric-head">SENSOR STATE</div>
                    <div class="metric-value" id="sensorState">IDLE</div>
                    <div class="metric-foot">Current processing state</div>
                </div>
                <div class="metric" style="--metric-color:#fbbf24">
                    <div class="metric-head">ACTIVE TARGET</div>
                    <div class="metric-value" id="sensorTarget" style="font-size:18px">None</div>
                    <div class="metric-foot">Detected centroid</div>
                </div>
                <div class="metric" style="--metric-color:#56c2ff">
                    <div class="metric-head">FRAME TIME</div>
                    <div class="metric-value" id="sensorFrameMs" style="font-size:20px">0.00 ms</div>
                    <div class="metric-foot">Capture + HSV pass</div>
                </div>
            </div>
        </section>

        <section class="page-section" id="configPage">
            <div class="cfg-tabs">
                <button class="cfg-tab active" data-ctab="color" onclick="switchConfigTab('color')">Color &amp; HSV</button>
                <button class="cfg-tab" data-ctab="aim" onclick="switchConfigTab('aim')">Aim &amp; Curves</button>
                <button class="cfg-tab" data-ctab="predict" onclick="switchConfigTab('predict')">Prediction &amp; Hardware</button>
                <button class="cfg-tab" data-ctab="trigger" onclick="switchConfigTab('trigger')">Trigger &amp; Keys</button>
                <button class="btn btn-ghost" style="min-height:40px" onclick="resetSettings()">RESET DEFAULTS</button>
            </div>

            <section class="workspace">
                <div class="column">
                    <div class="cfg-panel active" id="cfgPanelColor">
                        <div class="card">
                            <div class="card-head">
                                <div>
                                    <div class="card-title">Color Detection &amp; HSV Tolerances</div>
                                    <div class="card-subtitle">Select target color and fine-tune detection thresholds</div>
                                </div>
                            </div>

                            <div class="color-display">
                                <div class="color-swatch" id="colorSwatch"></div>
                                <div class="color-info">
                                    <small>SELECTED HEX</small>
                                    <div class="hex-input-row">
                                        <input type="text" class="hex-input" id="hexInput" maxlength="7" value="#FF0000" onkeydown="if(event.key==='Enter') applyHexInput()">
                                        <button class="btn btn-ghost" onclick="applyHexInput()">APPLY</button>
                                    </div>
                                </div>
                                <input type="color" id="colorPicker" value="#ff0000" title="Pick target color"
                                       oninput="updateColor(this.value, false)" onchange="updateColor(this.value, true)">
                            </div>

                            <div class="setting-label" style="margin-bottom:10px">
                                <span>QUICK PRESETS</span>
                                <span style="color:var(--muted);font-size:9px">INSTANT APPLY</span>
                            </div>

                            <div class="presets" style="margin-bottom:18px">
                                <button class="preset" style="background:#ff3030" title="Red" onclick="updateColor('#FF3030', true)"></button>
                                <button class="preset" style="background:#a855f7" title="Purple" onclick="updateColor('#A855F7', true)"></button>
                                <button class="preset" style="background:#eab308" title="Yellow" onclick="updateColor('#EAB308', true)"></button>
                                <button class="preset" style="background:#06b6d4" title="Cyan" onclick="updateColor('#06B6D4', true)"></button>
                                <button class="preset" style="background:#22c55e" title="Green" onclick="updateColor('#22C55E', true)"></button>
                                <button class="preset" style="background:#f97316" title="Orange" onclick="updateColor('#F97316', true)"></button>
                                <button class="preset" style="background:#ec4899" title="Magenta" onclick="updateColor('#EC4899', true)"></button>
                                <button class="preset" style="background:#ffffff" title="White" onclick="updateColor('#FFFFFF', true)"></button>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Hue Tolerance</span><span class="setting-value" id="hVal">12</span></div>
                                <input type="range" id="hue" min="3" max="40" value="12" oninput="sliderChanged('hue_tol', this, 'hVal')">
                                <div class="range-limits"><span>3</span><span>40</span></div>
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Minimum Saturation</span><span class="setting-value" id="sVal">90</span></div>
                                <input type="range" id="sat" min="10" max="255" value="90" oninput="sliderChanged('sat_min', this, 'sVal')">
                                <div class="range-limits"><span>10</span><span>255</span></div>
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Minimum Brightness</span><span class="setting-value" id="vVal">70</span></div>
                                <input type="range" id="val" min="10" max="255" value="70" oninput="sliderChanged('val_min', this, 'vVal')">
                                <div class="range-limits"><span>10</span><span>255</span></div>
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Minimum Target Area</span><span class="setting-value" id="areaVal">10 px²</span></div>
                                <input type="range" id="minArea" min="1" max="200" value="10" oninput="sliderChanged('min_area', this, 'areaVal', ' px²')">
                                <div class="range-limits"><span>1 px²</span><span>200 px²</span></div>
                            </div>
                        </div>
                    </div>

                    <div class="cfg-panel" id="cfgPanelAim">
                        <div class="card">
                            <div class="card-head">
                                <div>
                                    <div class="card-title">Aiming, Curves &amp; X/Y Axes</div>
                                    <div class="card-subtitle">Humanized Bezier S-curve, micro-tremor, and independent X/Y smoothing &amp; sensitivity</div>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Windows Input Method</span></div>
                                <div class="input-row">
                                    <select id="inputModeSelect" class="select-input" onchange="setInputMode(this.value)">
                                        <option value="mouse_event">mouse_event (Win32 Auto 3D / 2D)</option>
                                        <option value="sendinput">SendInput (Hardware Auto 3D / 2D)</option>
                                    </select>
                                    <button class="btn btn-primary" style="min-height:36px;padding:0 12px" onclick="testInputNow()">TEST INPUT NOW</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Aim Reference</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="anchorAutoBtn" onclick="setAnchor('auto')">Auto (3D / 2D)</button>
                                    <button class="seg-btn" id="anchorCenterBtn" onclick="setAnchor('center')">3D Center</button>
                                    <button class="seg-btn" id="anchorCursorBtn" onclick="setAnchor('cursor')">2D Cursor</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Movement Curve</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="curveScurveBtn" onclick="setAimCurve('scurve')">Bezier S-Curve (Humanized)</button>
                                    <button class="seg-btn" id="curveLinearBtn" onclick="setAimCurve('linear')">Linear (Classic)</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Micro-Tremor (Humanize)</span><span class="setting-value" id="jitVal">1 px</span></div>
                                <input type="range" id="humanizeJitter" min="0" max="5" value="1" oninput="sliderChanged('humanize_jitter', this, 'jitVal', ' px')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Horizontal Smoothing X</span><span class="setting-value" id="smoothXVal">2</span></div>
                                <input type="range" id="smoothingX" min="1" max="20" value="2" oninput="sliderChanged('smoothing_x', this, 'smoothXVal')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Vertical Smoothing Y</span><span class="setting-value" id="smoothYVal">2</span></div>
                                <input type="range" id="smoothingY" min="1" max="20" value="2" oninput="sliderChanged('smoothing_y', this, 'smoothYVal')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Horizontal Sensitivity X</span><span class="setting-value" id="sensXVal">100%</span></div>
                                <input type="range" id="sensX" min="20" max="375" value="100" oninput="sliderChanged('sens_x', this, 'sensXVal', '%')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Vertical Sensitivity Y</span><span class="setting-value" id="sensYVal">100%</span></div>
                                <input type="range" id="sensY" min="20" max="375" value="100" oninput="sliderChanged('sens_y', this, 'sensYVal', '%')">
                            </div>
                        </div>
                    </div>

                    <div class="cfg-panel" id="cfgPanelPredict">
                        <div class="card">
                            <div class="card-head">
                                <div>
                                    <div class="card-title">2D Kalman Filter &amp; DXGI Hardware</div>
                                    <div class="card-subtitle">Occlusion confidence decay, multi-thread scan, and DXGI capture</div>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>2D Kalman Motion Prediction</span></div>
                                <div class="segmented">
                                    <button class="seg-btn" id="predOffBtn" onclick="setPrediction(false)">OFF</button>
                                    <button class="seg-btn active" id="predOnBtn" onclick="setPrediction(true)">ON (Kalman Lead)</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Prediction Lead Time</span><span class="setting-value" id="predMsVal">45 ms</span></div>
                                <input type="range" id="predictionMs" min="0" max="150" value="45" oninput="sliderChanged('prediction_ms', this, 'predMsVal', ' ms')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Occlusion Confidence Decay</span><span class="setting-value" id="decayMsVal">85 ms</span></div>
                                <input type="range" id="kalmanDecayMs" min="0" max="200" value="85" oninput="sliderChanged('kalman_decay_ms', this, 'decayMsVal', ' ms')">
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Compute Accelerator</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="compAutoBtn" onclick="setComputeDevice('auto')">Auto (MT)</button>
                                    <button class="seg-btn" id="compGpuBtn" onclick="setComputeDevice('gpu')">Multi-Thread</button>
                                    <button class="seg-btn" id="compCpuBtn" onclick="setComputeDevice('cpu')">Single-Thread</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Screen Capture Backend</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="capAutoBtn" onclick="setCaptureBackend('auto')">Auto (DXGI / GDI)</button>
                                    <button class="seg-btn" id="capDxgiBtn" onclick="setCaptureBackend('dxgi')">DXGI (GPU)</button>
                                    <button class="seg-btn" id="capMssBtn" onclick="setCaptureBackend('mss')">GDI (BitBlt)</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Capture Area</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="areaFovBtn" onclick="setFullscreen(false)">Center FOV Box</button>
                                    <button class="seg-btn" id="areaFullBtn" onclick="setFullscreen(true)">Full Monitor</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Scan Cooldown</span><span class="setting-value" id="cdVal">20 ms</span></div>
                                <input type="range" id="cooldown" min="1" max="20" value="20" oninput="sliderChanged('move_cooldown_ms', this, 'cdVal', ' ms')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Center FOV Size</span><span class="setting-value" id="fovVal">300 px</span></div>
                                <input type="range" id="fov" min="100" max="1400" value="300" oninput="sliderChanged('scan_fov', this, 'fovVal', ' px')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Max Scan FPS</span><span class="setting-value" id="maxFpsVal">240 FPS</span></div>
                                <input type="range" id="maxFps" min="30" max="240" value="240" oninput="sliderChanged('target_fps', this, 'maxFpsVal', ' FPS')">
                            </div>
                        </div>
                    </div>

                    <div class="cfg-panel" id="cfgPanelTrigger">
                        <div class="card">
                            <div class="card-head">
                                <div>
                                    <div class="card-title">Targeting, Hold Key &amp; Trigger</div>
                                    <div class="card-subtitle">Precision aiming priority, offsets, deadzone, and auto-click</div>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Activation Key (Hold-to-Aim)</span></div>
                                <select id="activationKeySelect" class="select-input" style="width:100%" onchange="setActivationKey(this.value)">
                                    <option value="always">Always Active (When Scanner ON)</option>
                                    <option value="rmb">Hold Right Click (RMB)</option>
                                    <option value="lmb">Hold Left Click (LMB)</option>
                                    <option value="x1">Hold Mouse 4 (Side 1)</option>
                                    <option value="x2">Hold Mouse 5 (Side 2)</option>
                                    <option value="shift">Hold Shift Key</option>
                                    <option value="alt">Hold Alt Key</option>
                                </select>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Target Priority</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="prioClosestBtn" onclick="setTargetPriority('closest')">Closest to Crosshair</button>
                                    <button class="seg-btn" id="prioLargestBtn" onclick="setTargetPriority('largest')">Largest Target</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Aim Offset Y (-Up / +Down)</span><span class="setting-value" id="offYVal">0 px</span></div>
                                <input type="range" id="offsetY" min="-60" max="60" value="0" oninput="sliderChanged('aim_offset_y', this, 'offYVal', ' px')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Aim Offset X (-Left / +Right)</span><span class="setting-value" id="offXVal">0 px</span></div>
                                <input type="range" id="offsetX" min="-60" max="60" value="0" oninput="sliderChanged('aim_offset_x', this, 'offXVal', ' px')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Aim Deadzone (Snap Lock)</span><span class="setting-value" id="dzVal">2 px</span></div>
                                <input type="range" id="deadzone" min="0" max="25" value="2" oninput="sliderChanged('deadzone_px', this, 'dzVal', ' px')">
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Auto-Click on Lock</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="autoClickOffBtn" onclick="setAutoClick(false)">OFF</button>
                                    <button class="seg-btn" id="autoClickOnBtn" onclick="setAutoClick(true)">ON (Triggerbot)</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Auto-Shoot Mode</span></div>
                                <div class="segmented">
                                    <button class="seg-btn active" id="fireRapidBtn" onclick="setFireMode('rapid')">Rapid Tap (CPS)</button>
                                    <button class="seg-btn" id="fireHoldBtn" onclick="setFireMode('hold')">Constant Hold (Spray)</button>
                                </div>
                            </div>

                            <div class="setting-group">
                                <div class="setting-label"><span>Rapid Fire Interval (Lower = Faster)</span><span class="setting-value" id="fireRateVal">15 ms</span></div>
                                <input type="range" id="fireRateMs" min="5" max="250" value="15" oninput="sliderChanged('fire_rate_ms', this, 'fireRateVal', ' ms')">
                            </div>
                            <div class="setting-group">
                                <div class="setting-label"><span>Hitbox Edge Tolerance</span><span class="setting-value" id="trigPadVal">1 px</span></div>
                                <input type="range" id="triggerPadPx" min="0" max="8" value="1" oninput="sliderChanged('trigger_pad_px', this, 'trigPadVal', ' px')">
                            </div>
                        </div>
                    </div>
                </div>

                <div class="column">
                    <div id="configPreviewSlot"></div>
                </div>
            </section>
        </section>

        <footer class="footer">
            <span>AimEX // STUDIO CONTROL CENTER (RUST)</span>
            <span>LOW-OVERHEAD WEB INTERFACE // V3.0</span>
        </footer>
    </main>
</div>

<div class="toast" id="toast">Updated</div>

<script>
let isRunning = false;
let currentPage = 'dashboard';
let streamPaused = false;
let previewMode = 'normal';
let toastTimer = null;
let colorDebounce = null;
let sliderTimers = {};
let lastTarget = 'None';
let initialSynced = false;

const defaults = {
    hex: '#FF0000',
    hue_tol: 12, sat_min: 90, val_min: 70, min_area: 10,
    move_cooldown_ms: 20, scan_fov: 300, target_fps: 240,
    prediction_enabled: true, prediction_ms: 45, kalman_decay_ms: 85,
    compute_device: 'auto', capture_backend: 'auto',
    aim_curve: 'scurve', humanize_jitter: 1,
    smoothing: 2, smoothing_x: 2, smoothing_y: 2, sens_x: 100, sens_y: 100,
    input_mode: 'mouse_event', aim_anchor: 'auto',
    target_priority: 'closest', deadzone_px: 2, aim_offset_x: 0, aim_offset_y: 0,
    activation_key: 'always', auto_click: false, fire_mode: 'rapid', fire_rate_ms: 15,
    trigger_pad_px: 1, preview_mode: 'normal', scan_fullscreen: false
};

function switchConfigTab(tabName) {
    const map = { color: 'cfgPanelColor', aim: 'cfgPanelAim', predict: 'cfgPanelPredict', trigger: 'cfgPanelTrigger' };
    document.querySelectorAll('.cfg-tab').forEach(b => b.classList.toggle('active', b.dataset.ctab === tabName));
    document.querySelectorAll('.cfg-panel').forEach(p => p.classList.remove('active'));
    const el = document.getElementById(map[tabName]);
    if (el) el.classList.add('active');
}

function dockPreviewToPage(page) {
    const slotMap = { dashboard: 'dashboardPreviewSlot', sensor: 'sensorPreviewSlot', config: 'configPreviewSlot' };
    const slot = document.getElementById(slotMap[page]);
    const card = document.getElementById('sharedPreviewCard');
    if (card && slot) { slot.appendChild(card); card.style.display = 'block'; }
}

function switchPage(page) {
    currentPage = page;
    document.querySelectorAll('.page-section').forEach(s => s.classList.remove('active'));
    document.querySelectorAll('.nav-item').forEach(b => b.classList.toggle('active', b.dataset.page === page));
    const meta = {
        dashboard: { id: 'dashboardPage', title: 'Dashboard', eyebrow: 'SYSTEM OVERVIEW / 01', subtitle: 'Live preview, resource telemetry, and instant scanner control.' },
        sensor: { id: 'sensorPage', title: 'Live Sensor', eyebrow: 'LIVE MONITORING / 02', subtitle: 'Full-width capture stream and click-to-sample detection view.' },
        config: { id: 'configPage', title: 'Configuration', eyebrow: 'SYSTEM SETTINGS / 03', subtitle: 'Adjust HSV tolerances, scan timing, and target color with live feedback.' }
    }[page];
    if (!meta) return;
    document.getElementById(meta.id).classList.add('active');
    document.getElementById('pageTitle').textContent = meta.title;
    document.getElementById('pageEyebrow').textContent = meta.eyebrow;
    document.getElementById('pageSubtitle').textContent = meta.subtitle;
    dockPreviewToPage(page);
    window.scrollTo({ top: 0, behavior: 'smooth' });
}

function updateClock() {
    const el = document.getElementById('clock');
    if (el) el.textContent = new Date().toLocaleTimeString('en-GB', { hour12: false });
}
setInterval(updateClock, 1000);
updateClock();

function toast(msg) {
    const el = document.getElementById('toast');
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 2000);
}

async function apiUpdate(data, notifyMsg = '') {
    try {
        const res = await fetch('/api/update', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(data)
        });
        if (!res.ok) throw new Error('API error');
        const updated = await res.json();
        syncControlsFromState(updated, false);
        if (notifyMsg) toast(notifyMsg);
        return true;
    } catch (_e) {
        toast('Could not update settings');
        return false;
    }
}

function updateRangeStyle(input) {
    const min = parseFloat(input.min || 0);
    const max = parseFloat(input.max || 100);
    const pct = ((parseFloat(input.value) - min) / Math.max(1, max - min)) * 100;
    input.style.background = `linear-gradient(90deg, var(--blue) ${pct}%, #263347 ${pct}%)`;
}

function sliderChanged(key, input, labelId, suffix = '') {
    const value = parseInt(input.value, 10);
    document.getElementById(labelId).textContent = value + suffix;
    updateRangeStyle(input);
    clearTimeout(sliderTimers[key]);
    sliderTimers[key] = setTimeout(() => apiUpdate({ [key]: value }), 60);
}

function setInputMode(mode) { apiUpdate({ input_mode: mode }, `Input method: ${mode}`); }
function setAnchor(anchor) { apiUpdate({ aim_anchor: anchor }, `Aim reference: ${anchor}`); }
function setPrediction(enabled) { apiUpdate({ prediction_enabled: !!enabled }, enabled ? 'Motion prediction enabled' : 'Motion prediction disabled'); }
function setAimCurve(curve) { apiUpdate({ aim_curve: curve }, `Curve: ${curve}`); }
function setComputeDevice(dev) { apiUpdate({ compute_device: dev }, `Compute device: ${dev.toUpperCase()}`); }
function setCaptureBackend(cap) { apiUpdate({ capture_backend: cap }, `Capture backend: ${cap.toUpperCase()}`); }
function setActivationKey(key) { apiUpdate({ activation_key: key }, `Activation key: ${key.toUpperCase()}`); }
function setTargetPriority(prio) { apiUpdate({ target_priority: prio }, `Priority: ${prio}`); }
function setAutoClick(enabled) { apiUpdate({ auto_click: !!enabled }, enabled ? 'Auto-click enabled' : 'Auto-click disabled'); }
function setFireMode(mode) { apiUpdate({ fire_mode: mode }, `Fire mode: ${mode}`); }
function setFullscreen(isFull) { apiUpdate({ scan_fullscreen: isFull }, isFull ? 'Capture: Full Monitor' : 'Capture: Center FOV'); }

function togglePreviewMode() {
    const nextMode = previewMode === 'mask' ? 'normal' : 'mask';
    previewMode = nextMode;
    apiUpdate({ preview_mode: nextMode }, nextMode === 'mask' ? 'HSV Mask View ON' : 'Live Color View ON');
}

async function testInputNow() {
    try {
        const res = await fetch('/api/test_input', { method: 'POST' });
        const data = await res.json();
        toast(`Test pulse sent via ${data.mode}`);
    } catch (_e) { toast('Could not trigger test input'); }
}

async function elevateAdmin() {
    try {
        const res = await fetch('/api/elevate', { method: 'POST' });
        const data = await res.json();
        if (data.status === 'already_admin') toast('Already running as Administrator');
        else if (data.launched) toast('UAC prompt launched — restarting elevated...');
        else toast('Elevation cancelled or denied');
    } catch (_e) { toast('Could not request Admin elevation'); }
}

function resetSettings() { apiUpdate(defaults, 'Default settings restored'); }

function applySliderDOM(inputId, labelId, val, suffix) {
    const input = document.getElementById(inputId);
    if (!input || document.activeElement === input) return;
    input.value = val;
    document.getElementById(labelId).textContent = val + suffix;
    updateRangeStyle(input);
}

function applyColorDOM(hex) {
    const upper = hex.toUpperCase();
    document.getElementById('colorSwatch').style.background = upper;
    if (document.activeElement !== document.getElementById('colorPicker')) document.getElementById('colorPicker').value = upper.toLowerCase();
    if (document.activeElement !== document.getElementById('hexInput')) document.getElementById('hexInput').value = upper;
    document.getElementById('activeColor').textContent = upper;
    document.getElementById('previewColorBadge').textContent = 'ACTIVE COLOR: ' + upper;
}

function updateColor(hex, immediate = true) {
    if (!/^#[0-9a-fA-F]{6}$/.test(hex.trim())) return;
    const upper = hex.trim().toUpperCase();
    applyColorDOM(upper);
    clearTimeout(colorDebounce);
    if (immediate) apiUpdate({ hex: upper }, `Target color set: ${upper}`);
    else colorDebounce = setTimeout(() => apiUpdate({ hex: upper }), 80);
}

function applyHexInput() {
    let val = document.getElementById('hexInput').value.trim();
    if (!val.startsWith('#')) val = '#' + val;
    if (!/^#[0-9a-fA-F]{6}$/.test(val)) { toast('Enter valid 6-digit hex'); return; }
    updateColor(val, true);
}

function sampleColorFromPreview(event) {
    const img = document.getElementById('streamImg');
    if (streamPaused || !img || !img.naturalWidth || !img.naturalHeight) return;
    const rect = img.getBoundingClientRect();
    const scale = Math.min(rect.width / img.naturalWidth, rect.height / img.naturalHeight);
    const drawW = img.naturalWidth * scale;
    const drawH = img.naturalHeight * scale;
    const relX = event.clientX - rect.left - (rect.width - drawW) / 2;
    const relY = event.clientY - rect.top - (rect.height - drawH) / 2;
    if (relX < 0 || relY < 0 || relX > drawW || relY > drawH) return;
    const px = Math.min(img.naturalWidth - 1, Math.max(0, Math.floor(relX / scale)));
    const py = Math.min(img.naturalHeight - 1, Math.max(0, Math.floor(relY / scale)));
    const canvas = document.getElementById('sampleCanvas');
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(img, 0, 0);
    const [r, g, b] = ctx.getImageData(px, py, 1, 1).data;
    const toHex = n => n.toString(16).padStart(2, '0');
    updateColor(`#${toHex(r)}${toHex(g)}${toHex(b)}`.toUpperCase(), true);
}

function togglePreviewStream() {
    const img = document.getElementById('streamImg');
    const btn = document.getElementById('pauseStreamBtn');
    const tag = document.getElementById('previewTagText');
    const ph = document.getElementById('previewPlaceholder');
    streamPaused = !streamPaused;
    if (streamPaused) {
        img.src = '';
        btn.textContent = 'RESUME STREAM';
        tag.textContent = 'PAUSED';
        ph.style.display = 'flex';
        ph.querySelector('span').textContent = 'Stream paused (Zero bandwidth & encoding overhead)';
        document.getElementById('feedStatus').textContent = 'PAUSED BY USER';
        document.getElementById('dashboardFeedStatus').textContent = 'PAUSED';
    } else {
        ph.querySelector('span').textContent = 'Reconnecting sensor feed...';
        img.src = '/video_feed?t=' + Date.now();
        btn.textContent = 'PAUSE STREAM';
        tag.textContent = 'LIVE';
    }
}

function previewLoaded() {
    if (streamPaused) return;
    document.getElementById('previewPlaceholder').style.display = 'none';
    document.getElementById('feedStatus').textContent = 'FEED ACTIVE';
    document.getElementById('feedStatus').style.color = 'var(--green)';
    document.getElementById('dashboardFeedStatus').textContent = 'ACTIVE';
    document.getElementById('dashboardFeedStatus').style.color = 'var(--green)';
}

function previewError() {
    if (streamPaused) return;
    document.getElementById('feedStatus').textContent = 'FEED UNAVAILABLE';
    document.getElementById('feedStatus').style.color = 'var(--red)';
    document.getElementById('dashboardFeedStatus').textContent = 'UNAVAILABLE';
    document.getElementById('dashboardFeedStatus').style.color = 'var(--red)';
}

function syncRunningUI(running) {
    isRunning = running;
    const btn = document.getElementById('toggleBtn');
    const pill = document.getElementById('statusPill');
    const dot = pill.querySelector('.dot');
    if (running) {
        btn.className = 'btn btn-stop';
        btn.textContent = 'STOP SCANNER';
        pill.style.color = 'var(--green)';
        pill.style.background = 'rgba(52,211,153,.08)';
        pill.style.borderColor = 'rgba(52,211,153,.26)';
        dot.style.background = 'var(--green)';
        document.getElementById('statusText').textContent = 'ACTIVE';
        document.getElementById('engineMetric').textContent = 'ACTIVE';
        document.getElementById('sensorState').textContent = 'ACTIVE';
        document.getElementById('previewState').textContent = 'RUNNING';
        document.getElementById('detectionState').textContent = lastTarget === 'None' ? 'SEARCHING' : 'DETECTED';
    } else {
        btn.className = 'btn btn-primary';
        btn.textContent = 'START SCANNER';
        pill.style.color = 'var(--yellow)';
        pill.style.background = 'rgba(251,191,36,.06)';
        pill.style.borderColor = 'rgba(251,191,36,.24)';
        dot.style.background = 'var(--yellow)';
        document.getElementById('statusText').textContent = 'STANDBY';
        document.getElementById('engineMetric').textContent = 'IDLE';
        document.getElementById('sensorState').textContent = 'IDLE';
        document.getElementById('previewState').textContent = 'STANDBY';
        document.getElementById('detectionState').textContent = 'PAUSED';
    }
}

function syncControlsFromState(data, includeSliders = true) {
    if (data.hex) applyColorDOM(data.hex);
    if (includeSliders) {
        applySliderDOM('hue', 'hVal', data.hue_tol, '');
        applySliderDOM('sat', 'sVal', data.sat_min, '');
        applySliderDOM('val', 'vVal', data.val_min, '');
        applySliderDOM('minArea', 'areaVal', data.min_area ?? 10, ' px²');
        applySliderDOM('cooldown', 'cdVal', data.move_cooldown_ms, ' ms');
        applySliderDOM('fov', 'fovVal', data.scan_fov, ' px');
        applySliderDOM('maxFps', 'maxFpsVal', data.target_fps, ' FPS');
        applySliderDOM('predictionMs', 'predMsVal', data.prediction_ms ?? 45, ' ms');
        applySliderDOM('kalmanDecayMs', 'decayMsVal', data.kalman_decay_ms ?? 85, ' ms');
        applySliderDOM('humanizeJitter', 'jitVal', data.humanize_jitter ?? 1, ' px');
        applySliderDOM('smoothingX', 'smoothXVal', data.smoothing_x ?? data.smoothing ?? 2, '');
        applySliderDOM('smoothingY', 'smoothYVal', data.smoothing_y ?? data.smoothing ?? 2, '');
        applySliderDOM('sensX', 'sensXVal', data.sens_x ?? 100, '%');
        applySliderDOM('sensY', 'sensYVal', data.sens_y ?? 100, '%');
        applySliderDOM('offsetY', 'offYVal', data.aim_offset_y ?? 0, ' px');
        applySliderDOM('offsetX', 'offXVal', data.aim_offset_x ?? 0, ' px');
        applySliderDOM('deadzone', 'dzVal', data.deadzone_px ?? 2, ' px');
        applySliderDOM('fireRateMs', 'fireRateVal', data.fire_rate_ms ?? 15, ' ms');
        applySliderDOM('triggerPadPx', 'trigPadVal', data.trigger_pad_px ?? 1, ' px');
    }
    const modeSelect = document.getElementById('inputModeSelect');
    if (modeSelect && document.activeElement !== modeSelect && data.input_mode) modeSelect.value = data.input_mode;
    const actSelect = document.getElementById('activationKeySelect');
    if (actSelect && document.activeElement !== actSelect && data.activation_key) actSelect.value = data.activation_key;

    const anchor = data.aim_anchor || 'auto';
    document.getElementById('anchorAutoBtn').classList.toggle('active', anchor === 'auto');
    document.getElementById('anchorCenterBtn').classList.toggle('active', anchor === 'center');
    document.getElementById('anchorCursorBtn').classList.toggle('active', anchor === 'cursor');

    const curve = data.aim_curve || 'scurve';
    document.getElementById('curveScurveBtn').classList.toggle('active', curve === 'scurve');
    document.getElementById('curveLinearBtn').classList.toggle('active', curve === 'linear');

    const predEnabled = data.prediction_enabled !== false;
    document.getElementById('predOffBtn').classList.toggle('active', !predEnabled);
    document.getElementById('predOnBtn').classList.toggle('active', predEnabled);

    const comp = data.compute_device || 'auto';
    document.getElementById('compAutoBtn').classList.toggle('active', comp === 'auto');
    document.getElementById('compGpuBtn').classList.toggle('active', comp === 'gpu');
    document.getElementById('compCpuBtn').classList.toggle('active', comp === 'cpu');

    const cap = data.capture_backend || 'auto';
    document.getElementById('capAutoBtn').classList.toggle('active', cap === 'auto');
    document.getElementById('capDxgiBtn').classList.toggle('active', cap === 'dxgi');
    document.getElementById('capMssBtn').classList.toggle('active', cap === 'mss');

    document.getElementById('hardwareOverview').textContent = `${data.active_compute || 'CPU'} / ${data.active_capture || 'GDI'}`;

    const prio = data.target_priority || 'closest';
    document.getElementById('prioClosestBtn').classList.toggle('active', prio === 'closest');
    document.getElementById('prioLargestBtn').classList.toggle('active', prio === 'largest');

    const autoClick = !!data.auto_click;
    document.getElementById('autoClickOffBtn').classList.toggle('active', !autoClick);
    document.getElementById('autoClickOnBtn').classList.toggle('active', autoClick);
    const fMode = data.fire_mode || 'rapid';
    document.getElementById('fireRapidBtn').classList.toggle('active', fMode === 'rapid');
    document.getElementById('fireHoldBtn').classList.toggle('active', fMode === 'hold');
    const acEl = document.getElementById('autoClickState');
    acEl.textContent = autoClick ? 'ON (AUTO-FIRE)' : 'OFF';
    acEl.style.color = autoClick ? 'var(--green)' : '#dcecff';

    previewMode = data.preview_mode || 'normal';
    const maskBtn = document.getElementById('maskModeBtn');
    const isMask = previewMode === 'mask';
    maskBtn.textContent = isMask ? 'LIVE VIEW' : 'MASK VIEW';
    maskBtn.style.borderColor = isMask ? 'var(--green)' : '';
    maskBtn.style.color = isMask ? 'var(--green)' : '';

    document.getElementById('areaFovBtn').classList.toggle('active', !data.scan_fullscreen);
    document.getElementById('areaFullBtn').classList.toggle('active', !!data.scan_fullscreen);
    const spaceTxt = (data.cursor_space || '3D CENTER').toUpperCase();
    document.getElementById('modeOverview').textContent = `${(data.input_mode || 'mouse_event').toUpperCase()} / ${spaceTxt} / ${data.scan_fullscreen ? 'FULL' : 'FOV'}`;

    const holdEl = document.getElementById('holdKeyState');
    const ak = (data.activation_key || 'always').toUpperCase();
    if (!data.running) { holdEl.textContent = `${ak} (PAUSED)`; holdEl.style.color = 'var(--muted)'; }
    else if (data.hold_engaged) { holdEl.textContent = `${ak} — ENGAGED`; holdEl.style.color = 'var(--green)'; }
    else { holdEl.textContent = `${ak} — WAITING KEY`; holdEl.style.color = 'var(--yellow)'; }

    const privEl = document.getElementById('privilegeStatus');
    const elevBtn = document.getElementById('elevateBtn');
    if (data.is_admin) { privEl.textContent = 'ADMIN'; privEl.style.color = 'var(--green)'; elevBtn.style.display = 'none'; }
    else { privEl.textContent = 'STANDARD USER'; privEl.style.color = 'var(--yellow)'; elevBtn.style.display = 'inline-flex'; }

    if (data.config_path) document.getElementById('configPathVal').textContent = data.config_path;

    const tunEl = document.getElementById('tunnelUrlVal');
    const copyBtn = document.getElementById('copyTunnelBtn');
    if (data.tunnel_url) {
        window._activeTunnelUrl = data.tunnel_url;
        tunEl.textContent = data.tunnel_url;
        tunEl.style.color = 'var(--cyan)';
        copyBtn.style.display = 'inline-flex';
    } else {
        window._activeTunnelUrl = '';
        tunEl.textContent = 'Localhost mode';
        tunEl.style.color = 'var(--muted)';
        copyBtn.style.display = 'none';
    }
}

async function copyTunnelUrl() {
    if (!window._activeTunnelUrl) return;
    try { await navigator.clipboard.writeText(window._activeTunnelUrl); toast('Tunnel URL copied'); } catch (_e) {}
}

async function toggleRunning() {
    const btn = document.getElementById('toggleBtn');
    btn.disabled = true;
    try {
        const res = await fetch('/api/toggle', { method: 'POST' });
        const data = await res.json();
        syncRunningUI(data.running);
        toast(data.running ? 'Scanner started' : 'Scanner stopped');
    } catch (_e) { toast('Could not contact host backend'); }
    finally { btn.disabled = false; }
}

async function refreshStatus() {
    try {
        const res = await fetch('/api/status', { cache: 'no-store' });
        if (!res.ok) throw new Error('Disconnected');
        const data = await res.json();
        document.getElementById('connectionText').textContent = 'Connected';
        document.getElementById('backendStatus').textContent = 'CONNECTED';
        document.getElementById('backendStatus').style.color = 'var(--green)';
        document.getElementById('sidebarDot').style.background = 'var(--green)';

        const fpsStr = data.fps.toFixed(1);
        document.getElementById('fpsStat').textContent = fpsStr;
        document.getElementById('sensorFps').textContent = fpsStr;
        document.getElementById('scanFrequency').textContent = fpsStr + ' FPS';
        document.getElementById('previewFpsBadge').textContent = fpsStr + ' FPS';

        const ramStr = data.ram_mb.toFixed(1) + ' MB';
        const msStr = data.frame_ms.toFixed(2) + ' ms';
        document.getElementById('ramMetric').textContent = ramStr;
        document.getElementById('hostRam').textContent = ramStr;
        document.getElementById('latencyFoot').textContent = 'Frame time: ' + msStr;
        document.getElementById('sensorFrameMs').textContent = msStr;
        document.getElementById('resourceBadge').textContent = `${ramStr} | ${msStr}`;

        const target = data.target || 'None';
        lastTarget = target;
        document.getElementById('targetMetric').textContent = target;
        document.getElementById('targetCoordinates').textContent = target;
        document.getElementById('sensorTarget').textContent = target;
        document.getElementById('previewTargetBadge').textContent = 'TARGET: ' + target;

        if (data.running !== isRunning || !initialSynced) syncRunningUI(data.running);
        else if (isRunning) document.getElementById('detectionState').textContent = target === 'None' ? 'SEARCHING' : 'DETECTED';

        syncControlsFromState(data, true);
        initialSynced = true;
    } catch (_e) {
        document.getElementById('connectionText').textContent = 'Disconnected';
        document.getElementById('backendStatus').textContent = 'OFFLINE';
        document.getElementById('backendStatus').style.color = 'var(--red)';
        document.getElementById('sidebarDot').style.background = 'var(--red)';
    }
}

document.querySelectorAll('input[type=range]').forEach(updateRangeStyle);
dockPreviewToPage('dashboard');
refreshStatus();
setInterval(refreshStatus, 500);
</script>

</body>
</html>
"####;
