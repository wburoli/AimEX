use crate::vision::hex_to_hsv_defaults;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const INPUT_MODE_LABELS: [(&str, &str); 2] = [
    ("mouse_event", "mouse_event (Win32 Auto 3D / 2D)"),
    ("sendinput", "SendInput (Hardware Auto 3D / 2D)"),
];

pub const ACTIVATION_KEY_LABELS: [(&str, &str); 7] = [
    ("always", "Always Active (When Scanner ON)"),
    ("rmb", "Hold Right Click (RMB)"),
    ("lmb", "Hold Left Click (LMB)"),
    ("x1", "Hold Mouse 4 (Side 1)"),
    ("x2", "Hold Mouse 5 (Side 2)"),
    ("shift", "Hold Shift Key"),
    ("alt", "Hold Alt Key"),
];

pub fn normalize_input_mode(mode: &str) -> &'static str {
    match mode {
        "sendinput"
        | "sendinput_nocoalesce"
        | "sendinput_relative"
        | "sendinput_absolute"
        | "setcursorpos"
        | "relative"
        | "absolute" => "sendinput",
        "mouse_event"
        | "mouse_event_center"
        | "mouse_event_cursor"
        | "postmessage" => "mouse_event",
        _ => "mouse_event",
    }
}

pub fn normalize_capture_backend(cap: &str) -> &'static str {
    match cap {
        "dxgi" => "dxgi",
        "mss" | "gdi" => "mss",
        _ => "auto",
    }
}

pub fn is_legacy_input_alias(mode: &str) -> bool {
    matches!(
        mode,
        "mouse_event_center"
            | "mouse_event_cursor"
            | "sendinput_nocoalesce"
            | "sendinput_relative"
            | "sendinput_absolute"
            | "setcursorpos"
            | "postmessage"
            | "relative"
            | "absolute"
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AimexConfig {
    pub selected_hex: String,
    pub hue_center: i32,
    pub hue_tol: i32,
    pub sat_min: i32,
    pub val_min: i32,
    pub target_fps: i32,
    pub scan_fov: i32,
    pub scan_fullscreen: bool,
    pub min_area: i32,
    pub input_mode: String,
    pub aim_anchor: String,
    pub aim_curve: String,
    pub humanize_jitter: i32,
    pub smoothing: i32,
    pub smoothing_x: i32,
    pub smoothing_y: i32,
    pub sens_x: i32,
    pub sens_y: i32,
    pub prediction_enabled: bool,
    pub prediction_ms: i32,
    pub kalman_decay_ms: i32,
    pub compute_device: String,
    pub capture_backend: String,
    pub move_cooldown_ms: i32,
    pub target_priority: String,
    pub deadzone_px: i32,
    pub aim_offset_x: i32,
    pub aim_offset_y: i32,
    pub activation_key: String,
    pub auto_click: bool,
    pub fire_mode: String,
    pub fire_rate_ms: i32,
    pub trigger_pad_px: i32,
    pub preview_mode: String,
}

impl Default for AimexConfig {
    fn default() -> Self {
        Self {
            selected_hex: "#FF0000".to_string(),
            hue_center: 0,
            hue_tol: 12,
            sat_min: 90,
            val_min: 70,
            target_fps: 240,
            scan_fov: 300,
            scan_fullscreen: false,
            min_area: 10,
            input_mode: "mouse_event".to_string(),
            aim_anchor: "auto".to_string(),
            aim_curve: "scurve".to_string(),
            humanize_jitter: 1,
            smoothing: 2,
            smoothing_x: 2,
            smoothing_y: 2,
            sens_x: 100,
            sens_y: 100,
            prediction_enabled: true,
            prediction_ms: 45,
            kalman_decay_ms: 85,
            compute_device: "auto".to_string(),
            capture_backend: "auto".to_string(),
            move_cooldown_ms: 20,
            target_priority: "closest".to_string(),
            deadzone_px: 2,
            aim_offset_x: 0,
            aim_offset_y: 0,
            activation_key: "always".to_string(),
            auto_click: false,
            fire_mode: "rapid".to_string(),
            fire_rate_ms: 15,
            trigger_pad_px: 1,
            preview_mode: "normal".to_string(),
        }
    }
}

impl AimexConfig {
    pub fn set_hex_color(&mut self, hex_code: &str) -> bool {
        if let Some((normalized, h_center, s_min, v_min)) = hex_to_hsv_defaults(hex_code) {
            self.selected_hex = normalized;
            self.hue_center = h_center;
            self.sat_min = s_min;
            self.val_min = v_min;
            true
        } else {
            false
        }
    }

    pub fn apply_json_updates(&mut self, obj: &serde_json::Map<String, Value>) {
        if let Some(hex) = obj.get("hex").and_then(|v| v.as_str()) {
            self.set_hex_color(hex);
        }
        if let Some(hex) = obj.get("selected_hex").and_then(|v| v.as_str()) {
            if let Some((norm, _, _, _)) = hex_to_hsv_defaults(hex) {
                self.selected_hex = norm;
            }
        }
        if let Some(hc) = obj.get("hue_center").and_then(json_as_i32) {
            self.hue_center = hc.rem_euclid(180);
        }

        let clamp_i32 = |key: &str, target: &mut i32, lo: i32, hi: i32| {
            if let Some(v) = obj.get(key).and_then(json_as_i32) {
                *target = v.clamp(lo, hi);
            }
        };

        clamp_i32("hue_tol", &mut self.hue_tol, 3, 90);
        clamp_i32("sat_min", &mut self.sat_min, 0, 255);
        clamp_i32("val_min", &mut self.val_min, 0, 255);
        clamp_i32("move_cooldown_ms", &mut self.move_cooldown_ms, 1, 500);
        clamp_i32("scan_fov", &mut self.scan_fov, 50, 1600);
        clamp_i32("min_area", &mut self.min_area, 1, 5000);
        clamp_i32("target_fps", &mut self.target_fps, 30, 240);
        clamp_i32("prediction_ms", &mut self.prediction_ms, 0, 150);
        clamp_i32("kalman_decay_ms", &mut self.kalman_decay_ms, 0, 200);
        clamp_i32("humanize_jitter", &mut self.humanize_jitter, 0, 5);
        clamp_i32("smoothing", &mut self.smoothing, 1, 20);
        clamp_i32("smoothing_x", &mut self.smoothing_x, 1, 20);
        clamp_i32("smoothing_y", &mut self.smoothing_y, 1, 20);
        clamp_i32("sens_x", &mut self.sens_x, 20, 375);
        clamp_i32("sens_y", &mut self.sens_y, 20, 375);
        clamp_i32("deadzone_px", &mut self.deadzone_px, 0, 25);
        clamp_i32("fire_rate_ms", &mut self.fire_rate_ms, 1, 250);
        clamp_i32("trigger_pad_px", &mut self.trigger_pad_px, 0, 8);
        clamp_i32("aim_offset_x", &mut self.aim_offset_x, -60, 60);
        clamp_i32("aim_offset_y", &mut self.aim_offset_y, -60, 60);

        if let Some(m) = obj.get("input_mode").and_then(|v| v.as_str()) {
            self.input_mode = normalize_input_mode(m).to_string();
        }
        if let Some(a) = obj.get("aim_anchor").and_then(|v| v.as_str()) {
            if matches!(a, "auto" | "center" | "cursor") {
                self.aim_anchor = a.to_string();
            }
        }
        if let Some(c) = obj.get("aim_curve").and_then(|v| v.as_str()) {
            if matches!(c, "scurve" | "linear") {
                self.aim_curve = c.to_string();
            }
        }
        if let Some(d) = obj.get("compute_device").and_then(|v| v.as_str()) {
            if matches!(d, "auto" | "gpu" | "cpu") {
                self.compute_device = d.to_string();
            }
        }
        if let Some(cap) = obj.get("capture_backend").and_then(|v| v.as_str()) {
            if matches!(cap, "auto" | "dxgi" | "mss" | "gdi") {
                self.capture_backend = normalize_capture_backend(cap).to_string();
            }
        }
        if let Some(b) = obj.get("prediction_enabled").and_then(|v| v.as_bool()) {
            self.prediction_enabled = b;
        }
        if let Some(p) = obj.get("target_priority").and_then(|v| v.as_str()) {
            if matches!(p, "closest" | "largest") {
                self.target_priority = p.to_string();
            }
        }
        if let Some(k) = obj.get("activation_key").and_then(|v| v.as_str()) {
            if ACTIVATION_KEY_LABELS.iter().any(|(key, _)| *key == k) {
                self.activation_key = k.to_string();
            }
        }
        if let Some(pm) = obj.get("preview_mode").and_then(|v| v.as_str()) {
            if matches!(pm, "normal" | "mask") {
                self.preview_mode = pm.to_string();
            }
        }
        if let Some(ac) = obj.get("auto_click").and_then(|v| v.as_bool()) {
            self.auto_click = ac;
        }
        if let Some(fm) = obj.get("fire_mode").and_then(|v| v.as_str()) {
            if matches!(fm, "rapid" | "hold") {
                self.fire_mode = fm.to_string();
            }
        }
        if let Some(fs_flag) = obj.get("scan_fullscreen").and_then(|v| v.as_bool()) {
            self.scan_fullscreen = fs_flag;
        }
    }
}

fn json_as_i32(v: &Value) -> Option<i32> {
    if let Some(i) = v.as_i64() {
        Some(i as i32)
    } else if let Some(f) = v.as_f64() {
        Some(f.round() as i32)
    } else if let Some(s) = v.as_str() {
        s.trim().parse::<i32>().ok()
    } else {
        None
    }
}

pub fn get_base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn get_appdata_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|p| PathBuf::from(p).join("AppData").join("Roaming"))
                .unwrap_or_else(|| PathBuf::from("."))
        });
    let target = base.join("Aimex");
    let _ = fs::create_dir_all(&target);
    target
}

pub fn get_cloudflared_path() -> PathBuf {
    let appdata_cf = get_appdata_dir().join("cloudflared.exe");
    if appdata_cf.exists() {
        return appdata_cf;
    }
    let local = get_base_dir().join("cloudflared.exe");
    if local.exists() {
        return local;
    }
    let cwd = PathBuf::from("cloudflared.exe");
    if cwd.exists() {
        return cwd.canonicalize().unwrap_or(cwd);
    }
    appdata_cf
}

pub fn load_or_init_config(config_path: &Path, explicit_config: bool) -> AimexConfig {
    let mut read_path = config_path.to_path_buf();
    let mut migrated_from: Option<PathBuf> = None;

    if !read_path.exists() {
        if !explicit_config {
            for legacy_name in ["aimex_config.json", "wbux_config.json"] {
                let candidate = get_base_dir().join(legacy_name);
                if candidate.exists() {
                    read_path = candidate.clone();
                    migrated_from = Some(candidate);
                    break;
                }
            }
        }
        if read_path == config_path && !read_path.exists() {
            let cfg = AimexConfig::default();
            let _ = save_config(config_path, &cfg);
            return cfg;
        }
    }

    let mut cfg = AimexConfig::default();
    if let Ok(raw) = fs::read_to_string(&read_path) {
        if let Ok(Value::Object(mut map)) = serde_json::from_str::<Value>(&raw) {
            let mut legacy_upgraded = false;
            if let Some(im) = map.get("input_mode").and_then(|v| v.as_str()).map(str::to_string) {
                if is_legacy_input_alias(&im) {
                    map.insert(
                        "input_mode".to_string(),
                        Value::String(normalize_input_mode(&im).to_string()),
                    );
                    if !map.contains_key("prediction_enabled") {
                        map.insert("aim_anchor".to_string(), Value::String("auto".to_string()));
                    }
                    legacy_upgraded = true;
                }
            }
            if let Some(sm) = map.get("smoothing").cloned() {
                if !map.contains_key("smoothing_x") {
                    map.insert("smoothing_x".to_string(), sm.clone());
                }
                if !map.contains_key("smoothing_y") {
                    map.insert("smoothing_y".to_string(), sm);
                }
            }
            cfg.apply_json_updates(&map);
            if migrated_from.is_some() || legacy_upgraded {
                let _ = save_config(config_path, &cfg);
            }
            if migrated_from.is_some() {
                for legacy_name in ["aimex_config.json", "wbux_config.json"] {
                    let lp = get_base_dir().join(legacy_name);
                    if lp.exists() {
                        let _ = fs::remove_file(lp);
                    }
                }
            }
        }
    }
    cfg
}

pub fn save_config(config_path: &Path, cfg: &AimexConfig) -> std::io::Result<()> {
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let tmp_path = config_path.with_extension("txt.tmp");
    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, config_path)?;
    Ok(())
}
