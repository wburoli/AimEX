use crate::config::{
    get_appdata_dir, load_or_init_config, save_config, AimexConfig,
};
use crate::kalman::KalmanTracker2D;
use crate::vision::{
    bgra_hsv_mask, find_target_blobs, is_crosshair_on_target, select_best_blob, Blob, HsvBounds,
};
use crate::win32::{
    get_primary_screen_size, get_process_ram_mb, is_activation_key_down, is_admin, is_f4_down,
    set_high_res_timer, AimController, CursorSpace, DxgiCapturer, GdiCapturer,
};
use image::codecs::jpeg::JpegEncoder;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const PREVIEW_W: usize = 480;
pub const PREVIEW_H: usize = 300;

#[derive(Clone)]
pub struct PreviewRgba {
    pub seq: u64,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

pub struct PreviewSlot {
    pub frame_seq: u64,
    pub latest_jpeg: Option<Arc<Vec<u8>>>,
}

pub struct EngineState {
    pub cfg: AimexConfig,
    pub bounds: HsvBounds,
    pub kf: KalmanTracker2D,
    pub aim: AimController,

    pub hold_engaged: bool,
    pub ui_rect: Option<(i32, i32, i32, i32)>,
    pub ui_hidden: bool,
    pub tunnel_url: String,
    pub launch_mode: String,

    pub active_compute_device: String,
    pub active_capture_backend: String,
    pub active_cursor_space: String,
    pub screen_center: (i32, i32),

    pub current_scan_fps: f64,
    pub last_frame_ms: f64,
    pub ram_mb: f64,
    pub target_coord_text: String,

    pub web_preview_clients: usize,
    pub desktop_preview_active: bool,
    pub latest_rgba: Option<PreviewRgba>,
    pub rgba_seq: u64,
}

pub struct TrackerEngine {
    pub config_path: PathBuf,
    pub running: Arc<AtomicBool>,
    pub is_alive: Arc<AtomicBool>,
    pub state: Mutex<EngineState>,
    pub preview_mutex: Mutex<PreviewSlot>,
    pub preview_cond: Condvar,
}

impl TrackerEngine {
    pub fn new(explicit_config: Option<PathBuf>) -> Arc<Self> {
        let is_explicit = explicit_config.is_some();
        let config_path = explicit_config.unwrap_or_else(|| get_appdata_dir().join("config.txt"));
        let cfg = load_or_init_config(&config_path, is_explicit);
        let bounds = HsvBounds::from_params(cfg.hue_center, cfg.hue_tol, cfg.sat_min, cfg.val_min);
        let (sw, sh) = get_primary_screen_size();

        let state = EngineState {
            cfg,
            bounds,
            kf: KalmanTracker2D::default(),
            aim: AimController::default(),
            hold_engaged: false,
            ui_rect: None,
            ui_hidden: false,
            tunnel_url: String::new(),
            launch_mode: "1".to_string(),
            active_compute_device: "CPU (Multi-Thread)".to_string(),
            active_capture_backend: "GDI (BitBlt)".to_string(),
            active_cursor_space: "3D CENTER".to_string(),
            screen_center: (sw / 2, sh / 2),
            current_scan_fps: 0.0,
            last_frame_ms: 0.0,
            ram_mb: get_process_ram_mb(),
            target_coord_text: "None".to_string(),
            web_preview_clients: 0,
            desktop_preview_active: false,
            latest_rgba: None,
            rgba_seq: 0,
        };

        Arc::new(Self {
            config_path,
            running: Arc::new(AtomicBool::new(false)),
            is_alive: Arc::new(AtomicBool::new(true)),
            state: Mutex::new(state),
            preview_mutex: Mutex::new(PreviewSlot {
                frame_seq: 0,
                latest_jpeg: None,
            }),
            preview_cond: Condvar::new(),
        })
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn toggle_running(&self) -> bool {
        let next = !self.running.load(Ordering::Relaxed);
        self.running.store(next, Ordering::SeqCst);
        if !next {
            let mut st = self.state.lock().unwrap();
            let im = st.cfg.input_mode.clone();
            st.aim.set_mouse_hold(false, &im);
            st.aim.reset_remainder();
            st.kf.reset();
            st.hold_engaged = false;
            st.current_scan_fps = 0.0;
            st.last_frame_ms = 0.0;
            st.target_coord_text = "None".to_string();
        }
        next
    }

    pub fn set_hex_color(&self, hex: &str, persist: bool) {
        let cfg_snapshot = {
            let mut st = self.state.lock().unwrap();
            if st.cfg.set_hex_color(hex) {
                st.bounds = HsvBounds::from_params(
                    st.cfg.hue_center,
                    st.cfg.hue_tol,
                    st.cfg.sat_min,
                    st.cfg.val_min,
                );
                Some(st.cfg.clone())
            } else {
                None
            }
        };
        if persist {
            if let Some(cfg) = cfg_snapshot {
                let _ = save_config(&self.config_path, &cfg);
            }
        }
    }

    pub fn apply_updates(&self, obj: &serde_json::Map<String, Value>, persist: bool) -> Value {
        let cfg_snapshot = {
            let mut st = self.state.lock().unwrap();
            let prev_auto_click = st.cfg.auto_click;
            let prev_fire_mode = st.cfg.fire_mode.clone();
            let prev_pred = st.cfg.prediction_enabled;

            st.cfg.apply_json_updates(obj);
            st.bounds = HsvBounds::from_params(
                st.cfg.hue_center,
                st.cfg.hue_tol,
                st.cfg.sat_min,
                st.cfg.val_min,
            );

            if prev_pred && !st.cfg.prediction_enabled {
                st.kf.reset();
            }
            if (prev_auto_click && !st.cfg.auto_click)
                || (prev_fire_mode == "hold" && st.cfg.fire_mode != "hold")
            {
                let im = st.cfg.input_mode.clone();
                st.aim.set_mouse_hold(false, &im);
            }
            st.cfg.clone()
        };

        if persist {
            let _ = save_config(&self.config_path, &cfg_snapshot);
        }
        self.get_status_json()
    }

    pub fn get_status_json(&self) -> Value {
        let running = self.is_running();
        let st = self.state.lock().unwrap();
        let mut map = serde_json::Map::with_capacity(48);
        map.insert("running".into(), json!(running));
        map.insert("hold_engaged".into(), json!(st.hold_engaged));
        map.insert("fps".into(), json!((st.current_scan_fps * 10.0).round() / 10.0));
        map.insert("frame_ms".into(), json!((st.last_frame_ms * 100.0).round() / 100.0));
        map.insert("ram_mb".into(), json!(st.ram_mb));
        map.insert("target".into(), json!(st.target_coord_text));
        map.insert("hex".into(), json!(st.cfg.selected_hex));
        map.insert("hue_tol".into(), json!(st.cfg.hue_tol));
        map.insert("sat_min".into(), json!(st.cfg.sat_min));
        map.insert("val_min".into(), json!(st.cfg.val_min));
        map.insert("move_cooldown_ms".into(), json!(st.cfg.move_cooldown_ms));
        map.insert("scan_fov".into(), json!(st.cfg.scan_fov));
        map.insert("target_fps".into(), json!(st.cfg.target_fps));
        map.insert("min_area".into(), json!(st.cfg.min_area));
        map.insert("input_mode".into(), json!(st.cfg.input_mode));
        map.insert("aim_anchor".into(), json!(st.cfg.aim_anchor));
        map.insert("aim_curve".into(), json!(st.cfg.aim_curve));
        map.insert("humanize_jitter".into(), json!(st.cfg.humanize_jitter));
        map.insert("cursor_space".into(), json!(st.active_cursor_space));
        map.insert("compute_device".into(), json!(st.cfg.compute_device));
        map.insert("capture_backend".into(), json!(st.cfg.capture_backend));
        map.insert("active_compute".into(), json!(st.active_compute_device));
        map.insert("active_capture".into(), json!(st.active_capture_backend));
        map.insert("gpu_name".into(), json!("Rust SIMD/MT"));
        map.insert("gpu_available".into(), json!(true));
        map.insert("prediction_enabled".into(), json!(st.cfg.prediction_enabled));
        map.insert("prediction_ms".into(), json!(st.cfg.prediction_ms));
        map.insert("kalman_decay_ms".into(), json!(st.cfg.kalman_decay_ms));
        map.insert("kalman_conf".into(), json!((st.kf.confidence * 100.0).round() as i32));
        map.insert("smoothing".into(), json!(st.cfg.smoothing));
        map.insert("smoothing_x".into(), json!(st.cfg.smoothing_x));
        map.insert("smoothing_y".into(), json!(st.cfg.smoothing_y));
        map.insert("sens_x".into(), json!(st.cfg.sens_x));
        map.insert("sens_y".into(), json!(st.cfg.sens_y));
        map.insert("target_priority".into(), json!(st.cfg.target_priority));
        map.insert("deadzone_px".into(), json!(st.cfg.deadzone_px));
        map.insert("aim_offset_x".into(), json!(st.cfg.aim_offset_x));
        map.insert("aim_offset_y".into(), json!(st.cfg.aim_offset_y));
        map.insert("activation_key".into(), json!(st.cfg.activation_key));
        map.insert("auto_click".into(), json!(st.cfg.auto_click));
        map.insert("fire_mode".into(), json!(st.cfg.fire_mode));
        map.insert("fire_rate_ms".into(), json!(st.cfg.fire_rate_ms));
        map.insert("trigger_pad_px".into(), json!(st.cfg.trigger_pad_px));
        map.insert("preview_mode".into(), json!(st.cfg.preview_mode));
        map.insert("scan_fullscreen".into(), json!(st.cfg.scan_fullscreen));
        map.insert("is_admin".into(), json!(is_admin()));
        map.insert("ui_hidden".into(), json!(st.ui_hidden));
        map.insert("config_path".into(), json!(self.config_path.to_string_lossy()));
        map.insert("tunnel_url".into(), json!(st.tunnel_url));
        map.insert("preview_clients".into(), json!(st.web_preview_clients));
        map.insert("preview_fps".into(), json!(15));
        Value::Object(map)
    }

    pub fn test_input_pulse(&self) -> String {
        let (mode, anchor, (cx, cy)) = {
            let st = self.state.lock().unwrap();
            (
                st.cfg.input_mode.clone(),
                st.cfg.aim_anchor.clone(),
                st.screen_center,
            )
        };
        let (space, sx, sy) = {
            let st = self.state.lock().unwrap();
            st.aim.resolve_cursor_space(cx, cy, &anchor)
        };
        let space_label = match space {
            CursorSpace::ThreeD => "3D CENTER",
            CursorSpace::TwoD => "2D CURSOR",
        };
        {
            let mut st = self.state.lock().unwrap();
            st.active_cursor_space = space_label.to_string();
            let a = if space == CursorSpace::ThreeD {
                "center"
            } else {
                "cursor"
            };
            st.aim
                .move_mouse_input(sx + 35, sy, cx, cy, &mode, a, 0, 1, 1, 100, 100, "linear", 0, 0.0);
        }
        std::thread::sleep(Duration::from_millis(80));
        {
            let mut st = self.state.lock().unwrap();
            let a = if space == CursorSpace::ThreeD {
                "center"
            } else {
                "cursor"
            };
            let target_x = if space == CursorSpace::ThreeD {
                sx - 35
            } else {
                sx
            };
            st.aim
                .move_mouse_input(target_x, sy, cx, cy, &mode, a, 0, 1, 1, 100, 100, "linear", 0, 0.08);
        }
        format!("{mode} ({space_label})")
    }

    pub fn add_web_preview_client(&self) {
        let mut st = self.state.lock().unwrap();
        st.web_preview_clients += 1;
    }

    pub fn remove_web_preview_client(&self) {
        let mut st = self.state.lock().unwrap();
        st.web_preview_clients = st.web_preview_clients.saturating_sub(1);
    }

    pub fn set_desktop_preview_active(&self, active: bool) {
        let mut st = self.state.lock().unwrap();
        st.desktop_preview_active = active;
    }

    pub fn shutdown(&self) {
        self.is_alive.store(false, Ordering::SeqCst);
        self.running.store(false, Ordering::SeqCst);
        self.preview_cond.notify_all();
    }

    pub fn run_loop(self: Arc<Self>) {
        let mut prev_running = false;
        let mut last_f4_state = false;
        let mut dxgi_cap = DxgiCapturer::new();
        let mut gdi_cap = GdiCapturer::new();

        let (mon_w, mon_h) = get_primary_screen_size();
        let mon_l = 0;
        let mon_t = 0;
        let screen_cx = mon_l + mon_w / 2;
        let screen_cy = mon_t + mon_h / 2;
        {
            let mut st = self.state.lock().unwrap();
            st.screen_center = (screen_cx, screen_cy);
        }

        let start_epoch = Instant::now();
        let mut fps_count: u32 = 0;
        let mut fps_timer = Instant::now();
        let mut ram_timer = Instant::now();
        let mut last_preview_time = Instant::now() - Duration::from_secs(1);
        let mut last_move_time = Instant::now() - Duration::from_secs(1);
        let mut last_click_time = Instant::now() - Duration::from_secs(1);

        let mut mask_buf: Vec<u8> = Vec::new();
        let mut preview_rgb = vec![0u8; PREVIEW_W * PREVIEW_H * 3];
        let mut preview_rgba = vec![0u8; PREVIEW_W * PREVIEW_H * 4];

        while self.is_alive.load(Ordering::Relaxed) {
            // Global F4 toggle
            let f4_now = is_f4_down();
            if f4_now && !last_f4_state {
                let active = self.toggle_running();
                println!(
                    "[Toggle] Scanning {}",
                    if active { "ACTIVE" } else { "PAUSED" }
                );
            }
            last_f4_state = f4_now;

            let is_running = self.is_running();
            if is_running != prev_running {
                set_high_res_timer(is_running);
                prev_running = is_running;
                fps_count = 0;
                fps_timer = Instant::now();
                if !is_running {
                    let mut st = self.state.lock().unwrap();
                    let im = st.cfg.input_mode.clone();
                    st.aim.set_mouse_hold(false, &im);
                    st.aim.reset_remainder();
                    st.kf.reset();
                    st.hold_engaged = false;
                    st.current_scan_fps = 0.0;
                    st.last_frame_ms = 0.0;
                    st.target_coord_text = "None".to_string();
                }
            }

            if ram_timer.elapsed() >= Duration::from_secs(1) {
                let ram = get_process_ram_mb();
                self.state.lock().unwrap().ram_mb = ram;
                ram_timer = Instant::now();
            }

            let (need_web_preview, need_desktop_preview) = {
                let st = self.state.lock().unwrap();
                (st.web_preview_clients > 0, st.desktop_preview_active)
            };
            let need_any_preview = need_web_preview || need_desktop_preview;

            if !is_running && !need_any_preview {
                {
                    let mut st = self.state.lock().unwrap();
                    st.current_scan_fps = 0.0;
                    st.last_frame_ms = 0.0;
                    st.hold_engaged = false;
                }
                std::thread::sleep(Duration::from_millis(35));
                continue;
            }

            let t0 = Instant::now();
            let preview_interval = Duration::from_secs_f64(1.0 / 15.0);
            if !is_running {
                let since_prev = t0.saturating_duration_since(last_preview_time);
                if since_prev < preview_interval {
                    let rem = preview_interval - since_prev;
                    std::thread::sleep(rem.min(Duration::from_millis(30)));
                    continue;
                }
            }

            let (cfg, bounds, ui_rect) = {
                let st = self.state.lock().unwrap();
                (st.cfg.clone(), st.bounds, st.ui_rect)
            };

            let (cap_l, cap_t, cap_w, cap_h) = if cfg.scan_fullscreen {
                (mon_l, mon_t, mon_w, mon_h)
            } else {
                let fov = cfg.scan_fov.clamp(50, mon_w.min(mon_h));
                (screen_cx - fov / 2, screen_cy - fov / 2, fov, fov)
            };

            let mut used_dxgi = false;
            let mut bgra_opt: Option<&[u8]> = None;
            if (cfg.capture_backend == "auto" || cfg.capture_backend == "dxgi")
                && dxgi_cap.available
            {
                if let Some(slice) = dxgi_cap.grab(cap_l, cap_t, cap_w, cap_h) {
                    bgra_opt = Some(slice);
                    used_dxgi = true;
                }
            }
            if bgra_opt.is_none() {
                if let Some(slice) = gdi_cap.grab(cap_l, cap_t, cap_w, cap_h) {
                    bgra_opt = Some(slice);
                    used_dxgi = false;
                }
            }

            let Some(bgra) = bgra_opt else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };

            let (space, ref_sx, ref_sy) = {
                let st = self.state.lock().unwrap();
                st.aim
                    .resolve_cursor_space(screen_cx, screen_cy, &cfg.aim_anchor)
            };
            let space_label = match space {
                CursorSpace::ThreeD => "3D CENTER",
                CursorSpace::TwoD => "2D CURSOR",
            };

            let ref_lx = ref_sx - cap_l;
            let ref_ly = ref_sy - cap_t;
            let now_inst = Instant::now();
            let now_sec = start_epoch.elapsed().as_secs_f64();
            let preview_due = need_any_preview
                && now_inst.saturating_duration_since(last_preview_time) >= preview_interval;

            let w = cap_w as usize;
            let h = cap_h as usize;

            let mut det: Option<Blob> = None;
            let mut lead_dx = 0i32;
            let mut lead_dy = 0i32;
            let mut aim_x: Option<i32> = None;
            let mut aim_y: Option<i32> = None;
            let mut decay_conf: Option<f64> = None;

            if is_running || preview_due {
                let total_px = w * h;
                if mask_buf.len() != total_px {
                    mask_buf.resize(total_px, 0);
                }
                let local_ui_rect = ui_rect.map(|(x1, y1, x2, y2)| {
                    (x1 - cap_l, y1 - cap_t, x2 - cap_l, y2 - cap_t)
                });
                let parallel = cfg.compute_device != "cpu";
                bgra_hsv_mask(bgra, w, h, bounds, local_ui_rect, &mut mask_buf, parallel);

                let blobs = find_target_blobs(&mask_buf, w, h, cfg.min_area.max(1) as usize);
                det = select_best_blob(&blobs, ref_lx, ref_ly, &cfg.target_priority);

                let mut st = self.state.lock().unwrap();
                st.active_compute_device = if parallel {
                    "CPU (Multi-Thread)".to_string()
                } else {
                    "CPU (Single-Thread)".to_string()
                };
                st.active_capture_backend = if used_dxgi {
                    "DXGI (GPU)".to_string()
                } else {
                    "GDI (BitBlt)".to_string()
                };
                st.active_cursor_space = space_label.to_string();

                let last_ms = st.last_frame_ms;
                if let Some(blob) = det {
                    let raw_tx = blob.cx + cap_l;
                    let raw_ty = blob.cy + cap_t;
                    let (pred_tx, pred_ty, ldx, ldy) = st.kf.predict_target_position(
                        raw_tx,
                        raw_ty,
                        blob.bw,
                        blob.bh,
                        now_sec,
                        cfg.prediction_enabled,
                        cfg.prediction_ms,
                        last_ms,
                        cfg.scan_fov,
                    );
                    lead_dx = ldx;
                    lead_dy = ldy;
                    aim_x = Some(pred_tx + cfg.aim_offset_x);
                    aim_y = Some(pred_ty + cfg.aim_offset_y);
                } else if let Some((pred_tx, pred_ty, ldx, ldy, conf)) = st.kf.predict_occlusion_decay(
                    now_sec,
                    cfg.prediction_enabled,
                    cfg.prediction_ms,
                    cfg.kalman_decay_ms,
                    cfg.scan_fov,
                ) {
                    lead_dx = ldx;
                    lead_dy = ldy;
                    decay_conf = Some(conf);
                    aim_x = Some(pred_tx + cfg.aim_offset_x);
                    aim_y = Some(pred_ty + cfg.aim_offset_y);
                }
            }

            if is_running {
                let engaged = is_activation_key_down(&cfg.activation_key);
                let cooldown = Duration::from_millis(cfg.move_cooldown_ms.max(1) as u64);
                let fire_rate = Duration::from_millis(cfg.fire_rate_ms.max(5) as u64);

                let coord_str = if let (Some(ax), Some(ay)) = (aim_x, aim_y) {
                    let s = if let Some(conf) = decay_conf {
                        format!("X: {ax}, Y: {ay} ({}%)", (conf * 100.0).round() as i32)
                    } else {
                        format!("X: {ax}, Y: {ay}")
                    };
                    if engaged {
                        let mut st = self.state.lock().unwrap();
                        if now_inst.saturating_duration_since(last_move_time) >= cooldown {
                            let a = if space == CursorSpace::ThreeD {
                                "center"
                            } else {
                                "cursor"
                            };
                            st.aim.move_mouse_input(
                                ax,
                                ay,
                                screen_cx,
                                screen_cy,
                                &cfg.input_mode,
                                a,
                                cfg.deadzone_px,
                                cfg.smoothing_x,
                                cfg.smoothing_y,
                                cfg.sens_x,
                                cfg.sens_y,
                                &cfg.aim_curve,
                                cfg.humanize_jitter,
                                now_sec,
                            );
                            last_move_time = now_inst;
                        }
                        let on_target = det.map_or(false, |b| {
                            is_crosshair_on_target(
                                Some(&mask_buf),
                                w,
                                h,
                                b,
                                ref_lx,
                                ref_ly,
                                cfg.trigger_pad_px,
                            )
                        });
                        if cfg.auto_click && on_target {
                            if cfg.fire_mode == "hold" {
                                st.aim.set_mouse_hold(true, &cfg.input_mode);
                            } else {
                                st.aim.set_mouse_hold(false, &cfg.input_mode);
                                if now_inst.saturating_duration_since(last_click_time) >= fire_rate
                                {
                                    st.aim.click_mouse_input(&cfg.input_mode);
                                    last_click_time = now_inst;
                                }
                            }
                        } else {
                            st.aim.set_mouse_hold(false, &cfg.input_mode);
                        }
                    } else {
                        let mut st = self.state.lock().unwrap();
                        st.aim.set_mouse_hold(false, &cfg.input_mode);
                        st.aim.reset_remainder();
                    }
                    s
                } else {
                    let mut st = self.state.lock().unwrap();
                    st.aim.set_mouse_hold(false, &cfg.input_mode);
                    st.aim.reset_remainder();
                    "None".to_string()
                };

                fps_count += 1;
                let fps_elapsed = fps_timer.elapsed().as_secs_f64();
                let mut new_fps = None;
                if fps_elapsed >= 0.5 {
                    new_fps = Some(fps_count as f64 / fps_elapsed);
                    fps_count = 0;
                    fps_timer = Instant::now();
                }

                let mut st = self.state.lock().unwrap();
                st.hold_engaged = engaged;
                st.target_coord_text = coord_str;
                if let Some(fps) = new_fps {
                    st.current_scan_fps = fps;
                }
            } else {
                let mut st = self.state.lock().unwrap();
                st.current_scan_fps = 0.0;
                st.hold_engaged = false;
                st.target_coord_text = match (det, aim_x, aim_y) {
                    (Some(_), Some(ax), Some(ay)) => format!("X: {ax}, Y: {ay}"),
                    _ => "None".to_string(),
                };
            }

            if preview_due {
                last_preview_time = now_inst;
                render_preview_rgb(
                    &mut preview_rgb,
                    bgra,
                    &mask_buf,
                    w,
                    h,
                    cfg.preview_mode == "mask",
                    det,
                    lead_dx,
                    lead_dy,
                    cfg.aim_offset_x,
                    cfg.aim_offset_y,
                );

                if need_desktop_preview {
                    for (dst, src) in preview_rgba
                        .chunks_exact_mut(4)
                        .zip(preview_rgb.chunks_exact(3))
                    {
                        dst[0] = src[0];
                        dst[1] = src[1];
                        dst[2] = src[2];
                        dst[3] = 255;
                    }
                    let mut st = self.state.lock().unwrap();
                    st.rgba_seq += 1;
                    let seq = st.rgba_seq;
                    st.latest_rgba = Some(PreviewRgba {
                        seq,
                        width: PREVIEW_W,
                        height: PREVIEW_H,
                        pixels: preview_rgba.clone(),
                    });
                }

                if need_web_preview {
                    let mut jpeg_buf = Vec::with_capacity(32 * 1024);
                    let mut enc = JpegEncoder::new_with_quality(&mut jpeg_buf, 72);
                    if enc
                        .encode(&preview_rgb, PREVIEW_W as u32, PREVIEW_H as u32, image::ExtendedColorType::Rgb8)
                        .is_ok()
                    {
                        let mut slot = self.preview_mutex.lock().unwrap();
                        slot.latest_jpeg = Some(Arc::new(jpeg_buf));
                        slot.frame_seq += 1;
                        self.preview_cond.notify_all();
                    }
                }
            }

            let frame_elapsed = t0.elapsed();
            {
                self.state.lock().unwrap().last_frame_ms = frame_elapsed.as_secs_f64() * 1000.0;
            }

            if is_running {
                let target_fps = cfg.target_fps.max(30) as f64;
                let frame_interval = Duration::from_secs_f64(1.0 / target_fps);
                if frame_elapsed < frame_interval {
                    let rem = frame_interval - frame_elapsed;
                    if rem > Duration::from_micros(1200) {
                        std::thread::sleep(rem);
                    }
                }
            }
        }

        // Clean shutdown
        {
            let mut st = self.state.lock().unwrap();
            let im = st.cfg.input_mode.clone();
            st.aim.set_mouse_hold(false, &im);
            st.aim.reset_remainder();
            st.kf.reset();
        }
        dxgi_cap.close();
        set_high_res_timer(false);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_preview_rgb(
    out_rgb: &mut [u8],
    bgra: &[u8],
    mask: &[u8],
    src_w: usize,
    src_h: usize,
    mask_mode: bool,
    det: Option<Blob>,
    lead_dx: i32,
    lead_dy: i32,
    aim_off_x: i32,
    aim_off_y: i32,
) {
    if src_w == 0 || src_h == 0 {
        return;
    }

    if mask_mode && mask.len() >= src_w * src_h {
        for py in 0..PREVIEW_H {
            let sy = (py * src_h) / PREVIEW_H;
            let row_m = &mask[sy * src_w..(sy + 1) * src_w];
            let row_out = &mut out_rgb[py * PREVIEW_W * 3..(py + 1) * PREVIEW_W * 3];
            for px in 0..PREVIEW_W {
                let sx = (px * src_w) / PREVIEW_W;
                let dst = &mut row_out[px * 3..px * 3 + 3];
                if row_m[sx] > 0 {
                    dst[0] = 50;
                    dst[1] = 255;
                    dst[2] = 140;
                } else {
                    dst[0] = 10;
                    dst[1] = 14;
                    dst[2] = 22;
                }
            }
        }
    } else if bgra.len() >= src_w * src_h * 4 {
        for py in 0..PREVIEW_H {
            let sy = (py * src_h) / PREVIEW_H;
            let row_b = &bgra[sy * src_w * 4..(sy + 1) * src_w * 4];
            let row_out = &mut out_rgb[py * PREVIEW_W * 3..(py + 1) * PREVIEW_W * 3];
            for px in 0..PREVIEW_W {
                let sx = (px * src_w) / PREVIEW_W;
                let b_idx = sx * 4;
                let d_idx = px * 3;
                row_out[d_idx] = row_b[b_idx + 2];
                row_out[d_idx + 1] = row_b[b_idx + 1];
                row_out[d_idx + 2] = row_b[b_idx];
            }
        }
    }

    let pcx = (PREVIEW_W / 2) as i32;
    let pcy = (PREVIEW_H / 2) as i32;
    draw_line(out_rgb, pcx - 6, pcy, pcx + 6, pcy, [80, 200, 255]);
    draw_line(out_rgb, pcx, pcy - 6, pcx, pcy + 6, [80, 200, 255]);

    if let Some(blob) = det {
        let sx = PREVIEW_W as f64 / src_w.max(1) as f64;
        let sy = PREVIEW_H as f64 / src_h.max(1) as f64;
        let x1 = (blob.bx as f64 * sx) as i32;
        let y1 = (blob.by as f64 * sy) as i32;
        let x2 = x1.max(((blob.bx + blob.bw) as f64 * sx) as i32);
        let y2 = y1.max(((blob.by + blob.bh) as f64 * sy) as i32);
        let px_raw = ((blob.cx + aim_off_x) as f64 * sx) as i32;
        let py_raw = ((blob.cy + aim_off_y) as f64 * sy) as i32;
        let px_aim = ((blob.cx + lead_dx + aim_off_x) as f64 * sx) as i32;
        let py_aim = ((blob.cy + lead_dy + aim_off_y) as f64 * sy) as i32;

        draw_rect(out_rgb, x1, y1, x2, y2, [140, 240, 70]);
        draw_line(out_rgb, pcx, pcy, px_aim, py_aim, [255, 220, 80]);
        if lead_dx != 0 || lead_dy != 0 {
            draw_circle(out_rgb, px_raw, py_raw, 4, [255, 220, 80]);
            draw_line(out_rgb, px_raw, py_raw, px_aim, py_aim, [240, 110, 255]);
            draw_line(
                out_rgb,
                px_raw,
                py_raw + 1,
                px_aim,
                py_aim + 1,
                [240, 110, 255],
            );
        }
        draw_circle(out_rgb, px_aim, py_aim, 8, [160, 255, 0]);
        draw_circle(out_rgb, px_aim, py_aim, 7, [160, 255, 0]);
        draw_line(out_rgb, px_aim - 7, py_aim, px_aim + 7, py_aim, [255, 220, 60]);
        draw_line(out_rgb, px_aim, py_aim - 7, px_aim, py_aim + 7, [255, 220, 60]);
    }
}

#[inline]
fn set_px(buf: &mut [u8], x: i32, y: i32, col: [u8; 3]) {
    if x >= 0 && x < PREVIEW_W as i32 && y >= 0 && y < PREVIEW_H as i32 {
        let i = (y as usize * PREVIEW_W + x as usize) * 3;
        buf[i] = col[0];
        buf[i + 1] = col[1];
        buf[i + 2] = col[2];
    }
}

fn draw_line(buf: &mut [u8], mut x0: i32, mut y0: i32, x1: i32, y1: i32, col: [u8; 3]) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        set_px(buf, x0, y0, col);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn draw_rect(buf: &mut [u8], x1: i32, y1: i32, x2: i32, y2: i32, col: [u8; 3]) {
    draw_line(buf, x1, y1, x2, y1, col);
    draw_line(buf, x2, y1, x2, y2, col);
    draw_line(buf, x2, y2, x1, y2, col);
    draw_line(buf, x1, y2, x1, y1, col);
}

fn draw_circle(buf: &mut [u8], cx: i32, cy: i32, r: i32, col: [u8; 3]) {
    let mut x = r;
    let mut y = 0;
    let mut err = 1 - r;
    while x >= y {
        set_px(buf, cx + x, cy + y, col);
        set_px(buf, cx + y, cy + x, col);
        set_px(buf, cx - y, cy + x, col);
        set_px(buf, cx - x, cy + y, col);
        set_px(buf, cx - x, cy - y, col);
        set_px(buf, cx - y, cy - x, col);
        set_px(buf, cx + y, cy - x, col);
        set_px(buf, cx + x, cy - y, col);
        y += 1;
        if err < 0 {
            err += 2 * y + 1;
        } else {
            x -= 1;
            err += 2 * (y - x) + 1;
        }
    }
}
