use crate::config::{
    get_appdata_dir, AimexConfig, ACTIVATION_KEY_LABELS, INPUT_MODE_LABELS,
};
use crate::engine::{TrackerEngine, PREVIEW_H, PREVIEW_W};
use crate::logo::{create_logo_rgba_image, ensure_logo_ico};
use crate::win32::{
    apply_window_capture_exclusion, get_cursor_pos, get_window_rect_i32, grab_pixel_rgb,
    is_admin, is_vk_down, relaunch_as_admin, TrayAction, Win32TrayIcon,
};
use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke,
    TextureHandle, TextureOptions, Vec2, ViewportCommand, WindowLevel,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

const BG_ROOT: Color32 = Color32::from_rgb(7, 11, 20);
const BG_CARD: Color32 = Color32::from_rgb(13, 20, 36);
const BG_SUB: Color32 = Color32::from_rgb(19, 29, 51);
const BG_INSET: Color32 = Color32::from_rgb(9, 16, 31);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(30, 41, 59);
const ACCENT: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_DARK: Color32 = Color32::from_rgb(12, 74, 110);
const TEXT_MAIN: Color32 = Color32::from_rgb(248, 250, 252);
const TEXT_MUTED: Color32 = Color32::from_rgb(141, 162, 190);

#[derive(Clone, Copy, PartialEq, Eq)]
enum StudioTab {
    Color,
    Aim,
    Predict,
    Trigger,
}

const PRESETS: [(&str, &str, Color32); 8] = [
    ("Red", "#FF3030", Color32::WHITE),
    ("Pur", "#A855F7", Color32::WHITE),
    ("Yel", "#EAB308", Color32::BLACK),
    ("Cya", "#06B6D4", Color32::BLACK),
    ("Grn", "#22C55E", Color32::BLACK),
    ("Org", "#F97316", Color32::BLACK),
    ("Pnk", "#EC4899", Color32::WHITE),
    ("Wht", "#FFFFFF", Color32::BLACK),
];

pub struct AimexApp {
    engine: Arc<TrackerEngine>,
    active_tab: StudioTab,
    is_topmost: bool,
    window_visible: bool,
    preview_paused: bool,
    shield_active: bool,
    hwnd_raw: isize,
    init_done: bool,
    quit_requested: bool,

    hex_input: String,
    color_rgb: [u8; 3],
    eyedropper_active: bool,
    eyedropper_wait_release: bool,

    logo_tex: Option<TextureHandle>,
    preview_tex: Option<TextureHandle>,
    last_rgba_seq: u64,
    last_rgba_pixels: Vec<u8>,

    tray: Option<Win32TrayIcon>,
}

impl AimexApp {
    pub fn new(cc: &eframe::CreationContext<'_>, engine: Arc<TrackerEngine>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_ROOT;
        visuals.window_fill = BG_CARD;
        visuals.widgets.noninteractive.bg_fill = BG_SUB;
        visuals.widgets.inactive.bg_fill = BG_SUB;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(28, 42, 71);
        visuals.widgets.active.bg_fill = ACCENT_DARK;
        visuals.selection.bg_fill = Color32::from_rgb(2, 132, 199);
        cc.egui_ctx.set_visuals(visuals);

        let logo_img = create_logo_rgba_image(28);
        let logo_ci = ColorImage::from_rgba_unmultiplied(
            [logo_img.width() as usize, logo_img.height() as usize],
            logo_img.as_raw(),
        );
        let logo_tex = cc.egui_ctx.load_texture("aimex_logo", logo_ci, TextureOptions::NEAREST);

        let ico_path = ensure_logo_ico(&get_appdata_dir());
        let tray = Some(Win32TrayIcon::new(&ico_path, Arc::clone(&engine.running)));

        let (hex, rgb) = {
            let st = engine.state.lock().unwrap();
            let hx = st.cfg.selected_hex.clone();
            (hx.clone(), parse_hex_rgb(&hx))
        };

        engine.set_desktop_preview_active(true);

        Self {
            engine,
            active_tab: StudioTab::Color,
            is_topmost: false,
            window_visible: true,
            preview_paused: false,
            shield_active: false,
            hwnd_raw: 0,
            init_done: false,
            quit_requested: false,
            hex_input: hex,
            color_rgb: rgb,
            eyedropper_active: false,
            eyedropper_wait_release: false,
            logo_tex: Some(logo_tex),
            preview_tex: None,
            last_rgba_seq: 0,
            last_rgba_pixels: Vec::new(),
            tray,
        }
    }

    fn apply_patch(&self, key: &str, val: Value) {
        let mut map = Map::new();
        map.insert(key.to_string(), val);
        self.engine.apply_updates(&map, true);
    }

    fn apply_hex(&mut self, hex: &str) {
        self.engine.set_hex_color(hex, true);
        let st = self.engine.state.lock().unwrap();
        self.hex_input = st.cfg.selected_hex.clone();
        self.color_rgb = parse_hex_rgb(&self.hex_input);
    }

    fn reset_all_defaults(&mut self) {
        let def = AimexConfig::default();
        let mut map = Map::new();
        map.insert("hex".into(), json!(def.selected_hex));
        map.insert("hue_tol".into(), json!(def.hue_tol));
        map.insert("sat_min".into(), json!(def.sat_min));
        map.insert("val_min".into(), json!(def.val_min));
        map.insert("min_area".into(), json!(def.min_area));
        map.insert("move_cooldown_ms".into(), json!(def.move_cooldown_ms));
        map.insert("scan_fov".into(), json!(def.scan_fov));
        map.insert("target_fps".into(), json!(def.target_fps));
        map.insert("prediction_enabled".into(), json!(def.prediction_enabled));
        map.insert("prediction_ms".into(), json!(def.prediction_ms));
        map.insert("kalman_decay_ms".into(), json!(def.kalman_decay_ms));
        map.insert("compute_device".into(), json!(def.compute_device));
        map.insert("capture_backend".into(), json!(def.capture_backend));
        map.insert("aim_curve".into(), json!(def.aim_curve));
        map.insert("humanize_jitter".into(), json!(def.humanize_jitter));
        map.insert("smoothing".into(), json!(def.smoothing));
        map.insert("smoothing_x".into(), json!(def.smoothing_x));
        map.insert("smoothing_y".into(), json!(def.smoothing_y));
        map.insert("sens_x".into(), json!(def.sens_x));
        map.insert("sens_y".into(), json!(def.sens_y));
        map.insert("input_mode".into(), json!(def.input_mode));
        map.insert("aim_anchor".into(), json!(def.aim_anchor));
        map.insert("scan_fullscreen".into(), json!(def.scan_fullscreen));
        map.insert("activation_key".into(), json!(def.activation_key));
        map.insert("target_priority".into(), json!(def.target_priority));
        map.insert("aim_offset_x".into(), json!(def.aim_offset_x));
        map.insert("aim_offset_y".into(), json!(def.aim_offset_y));
        map.insert("deadzone_px".into(), json!(def.deadzone_px));
        map.insert("auto_click".into(), json!(def.auto_click));
        map.insert("fire_mode".into(), json!(def.fire_mode));
        map.insert("fire_rate_ms".into(), json!(def.fire_rate_ms));
        map.insert("trigger_pad_px".into(), json!(def.trigger_pad_px));
        map.insert("preview_mode".into(), json!(def.preview_mode));
        self.engine.apply_updates(&map, true);
        self.hex_input = def.selected_hex;
        self.color_rgb = parse_hex_rgb(&self.hex_input);
    }

    fn handle_tray_and_window(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.init_done {
            self.init_done = true;
            if let Ok(wh) = frame.window_handle() {
                if let RawWindowHandle::Win32(win32) = wh.as_raw() {
                    self.hwnd_raw = win32.hwnd.get();
                    self.shield_active = apply_window_capture_exclusion(self.hwnd_raw);
                    self.engine.state.lock().unwrap().ui_hidden = self.shield_active;
                }
            }
        }

        if let Some(ref mut tray) = self.tray {
            if let Some(action) = tray.pump() {
                match action {
                    TrayAction::Show => {
                        self.window_visible = true;
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        if self.hwnd_raw != 0 {
                            self.shield_active = apply_window_capture_exclusion(self.hwnd_raw);
                            self.engine.state.lock().unwrap().ui_hidden = self.shield_active;
                        }
                        self.engine
                            .set_desktop_preview_active(!self.preview_paused);
                    }
                    TrayAction::Toggle => {
                        self.engine.toggle_running();
                    }
                    TrayAction::Quit => {
                        self.quit_requested = true;
                        self.engine.shutdown();
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.quit_requested {
            if self.tray.as_ref().map_or(false, |t| t.available) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.window_visible = false;
                self.engine.set_desktop_preview_active(false);
                self.engine.state.lock().unwrap().ui_rect = None;
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            } else {
                self.engine.shutdown();
            }
        }

        if self.window_visible && self.hwnd_raw != 0 {
            let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            if minimized {
                self.engine.state.lock().unwrap().ui_rect = None;
                self.engine.set_desktop_preview_active(false);
            } else {
                let rect = get_window_rect_i32(self.hwnd_raw);
                self.engine.state.lock().unwrap().ui_rect = rect;
                self.engine
                    .set_desktop_preview_active(!self.preview_paused);
            }
        }
    }

    fn poll_eyedropper(&mut self) {
        if !self.eyedropper_active {
            return;
        }
        // Escape (VK_ESCAPE = 0x1B) cancels
        if is_vk_down(0x1B) {
            self.eyedropper_active = false;
            return;
        }
        let lmb = is_vk_down(0x01);
        if self.eyedropper_wait_release {
            if !lmb {
                self.eyedropper_wait_release = false;
            }
            return;
        }
        if lmb {
            let (cx, cy) = get_cursor_pos();
            if let Some((r, g, b)) = grab_pixel_rgb(cx, cy) {
                let hx = format!("#{r:02X}{g:02X}{b:02X}");
                self.apply_hex(&hx);
            }
            self.eyedropper_active = false;
        }
    }
}

impl eframe::App for AimexApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.handle_tray_and_window(ctx, frame);
        self.poll_eyedropper();

        if !self.engine.is_alive.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        let running = self.engine.is_running();
        let (cfg, hold_engaged, active_compute, active_capture, active_space, fps, frame_ms, ram_mb, target_text, launch_mode, rgba_opt) = {
            let st = self.engine.state.lock().unwrap();
            let rgba = if !self.preview_paused {
                st.latest_rgba.as_ref().and_then(|r| {
                    if r.seq != self.last_rgba_seq {
                        Some(r.clone())
                    } else {
                        None
                    }
                })
            } else {
                None
            };
            (
                st.cfg.clone(),
                st.hold_engaged,
                st.active_compute_device.clone(),
                st.active_capture_backend.clone(),
                st.active_cursor_space.clone(),
                st.current_scan_fps,
                st.last_frame_ms,
                st.ram_mb,
                st.target_coord_text.clone(),
                st.launch_mode.clone(),
                rgba,
            )
        };

        if let Some(rgba) = rgba_opt {
            self.last_rgba_seq = rgba.seq;
            self.last_rgba_pixels = rgba.pixels.clone();
            let ci = ColorImage::from_rgba_unmultiplied([rgba.width, rgba.height], &rgba.pixels);
            match &mut self.preview_tex {
                Some(tex) => tex.set(ci, TextureOptions::NEAREST),
                None => {
                    self.preview_tex =
                        Some(ctx.load_texture("live_viewport", ci, TextureOptions::NEAREST));
                }
            }
        }

        if self.hex_input.to_ascii_uppercase() != cfg.selected_hex && !ctx.wants_keyboard_input() {
            self.hex_input = cfg.selected_hex.clone();
            self.color_rgb = parse_hex_rgb(&self.hex_input);
        }

        let panel_frame = egui::Frame::new()
            .fill(BG_ROOT)
            .inner_margin(egui::Margin::same(12));

        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            // HEADER CARD
            card_frame(BG_CARD, BORDER_SUBTLE, 10).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = &self.logo_tex {
                                ui.image((tex.id(), Vec2::splat(26.0)));
                            }
                            egui::Frame::new()
                                .fill(TEXT_MAIN)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(egui::Margin::symmetric(8, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("AimEX")
                                            .font(FontId::proportional(14.0))
                                            .strong()
                                            .color(Color32::from_rgb(5, 11, 20)),
                                    );
                                });

                            if running {
                                pill(ui, "● ACTIVE", Color32::from_rgb(6, 78, 59), Color32::from_rgb(52, 211, 153));
                            } else {
                                pill(ui, "○ STANDBY", Color32::from_rgb(59, 38, 6), Color32::from_rgb(251, 191, 36));
                            }

                            if !running {
                                pill(ui, "KEY: IDLE", Color32::from_rgb(20, 30, 51), Color32::from_rgb(100, 116, 139));
                            } else if cfg.activation_key == "always" {
                                pill(ui, "KEY: ALWAYS", ACCENT_DARK, Color32::from_rgb(125, 211, 252));
                            } else if hold_engaged {
                                pill(ui, "KEY: ENGAGED", Color32::from_rgb(6, 78, 59), Color32::from_rgb(52, 211, 153));
                            } else {
                                pill(ui, "KEY: WAITING", Color32::from_rgb(59, 38, 6), Color32::from_rgb(251, 191, 36));
                            }

                            pill(
                                ui,
                                if self.shield_active { "SHIELD: ON" } else { "SHIELD: MASK" },
                                Color32::from_rgb(6, 78, 59),
                                Color32::from_rgb(52, 211, 153),
                            );

                            if active_space.contains("2D") {
                                pill(ui, "MODE: 2D", Color32::from_rgb(30, 27, 75), Color32::from_rgb(196, 181, 253));
                            } else {
                                pill(ui, "MODE: 3D", ACCENT_DARK, Color32::from_rgb(125, 211, 252));
                            }

                            let is_mt = active_compute.contains("Multi");
                            let is_dxgi = active_capture.contains("DXGI");
                            pill(
                                ui,
                                &format!("{}+{}", if is_mt { "MT" } else { "1T" }, if is_dxgi { "DXGI" } else { "GDI" }),
                                if is_mt { Color32::from_rgb(6, 78, 59) } else { BORDER_SUBTLE },
                                if is_mt { Color32::from_rgb(52, 211, 153) } else { Color32::from_rgb(203, 213, 225) },
                            );
                        });
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(format!("Config: {}", self.engine.config_path.display()))
                                .font(FontId::monospace(10.5))
                                .color(Color32::from_rgb(100, 116, 139)),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (run_txt, run_bg, run_fg) = if running {
                            ("■ STOP SCANNER (F4)", Color32::from_rgb(225, 29, 72), Color32::WHITE)
                        } else {
                            ("▶ START SCANNER (F4)", Color32::from_rgb(16, 185, 129), Color32::from_rgb(4, 18, 12))
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(run_txt).strong().size(12.0).color(run_fg))
                                    .fill(run_bg)
                                    .min_size(Vec2::new(150.0, 30.0))
                                    .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            self.engine.toggle_running();
                        }

                        let top_txt = if self.is_topmost { "Top: ON" } else { "Top: OFF" };
                        let top_bg = if self.is_topmost { ACCENT } else { Color32::from_rgb(24, 35, 56) };
                        let top_fg = if self.is_topmost { Color32::from_rgb(5, 16, 28) } else { Color32::from_rgb(203, 213, 225) };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(top_txt).strong().size(11.0).color(top_fg))
                                    .fill(top_bg)
                                    .min_size(Vec2::new(76.0, 30.0))
                                    .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            self.is_topmost = !self.is_topmost;
                            let lvl = if self.is_topmost {
                                WindowLevel::AlwaysOnTop
                            } else {
                                WindowLevel::Normal
                            };
                            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(lvl));
                        }

                        if is_admin() {
                            pill(ui, "ADMIN", Color32::from_rgb(6, 78, 59), Color32::from_rgb(52, 211, 153));
                        } else if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Elevate to Admin")
                                        .strong()
                                        .size(11.0)
                                        .color(Color32::from_rgb(9, 13, 22)),
                                )
                                .fill(Color32::from_rgb(245, 158, 11))
                                .min_size(Vec2::new(112.0, 30.0))
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            if relaunch_as_admin(&launch_mode) {
                                self.quit_requested = true;
                                self.engine.shutdown();
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        }
                    });
                });
            });

            ui.add_space(8.0);

            // MAIN TWO-COLUMN WORKSPACE
            let avail_h = ui.available_height();
            ui.horizontal_top(|ui| {
                // LEFT 4-TAB DECK
                ui.allocate_ui_with_layout(
                    Vec2::new(405.0, avail_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        card_frame(BG_CARD, BORDER_SUBTLE, 10).show(ui, |ui| {
                            ui.set_min_height(avail_h - 22.0);
                            // Segmented Tab Bar
                            egui::Frame::new()
                                .fill(BG_INSET)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::same(4))
                                .show(ui, |ui| {
                                    ui.columns(4, |cols| {
                                        for (idx, (tab, lbl)) in [
                                            (StudioTab::Color, "COLOR"),
                                            (StudioTab::Aim, "AIM & CURVES"),
                                            (StudioTab::Predict, "PREDICT & HW"),
                                            (StudioTab::Trigger, "TRIGGER"),
                                        ]
                                        .iter()
                                        .enumerate()
                                        {
                                            let active = self.active_tab == *tab;
                                            let btn = egui::Button::new(
                                                RichText::new(*lbl)
                                                    .strong()
                                                    .size(10.5)
                                                    .color(if active {
                                                        Color32::from_rgb(125, 211, 252)
                                                    } else {
                                                        TEXT_MUTED
                                                    }),
                                            )
                                            .fill(if active { ACCENT_DARK } else { BG_INSET })
                                            .corner_radius(CornerRadius::same(4))
                                            .min_size(Vec2::new(cols[idx].available_width(), 28.0));
                                            if cols[idx].add(btn).clicked() {
                                                self.active_tab = *tab;
                                            }
                                        }
                                    });
                                });

                            ui.add_space(8.0);

                            egui::ScrollArea::vertical()
                                .max_height(avail_h - 82.0)
                                .show(ui, |ui| match self.active_tab {
                                    StudioTab::Color => self.render_tab_color(ui, &cfg),
                                    StudioTab::Aim => self.render_tab_aim(ui, &cfg),
                                    StudioTab::Predict => self.render_tab_predict(ui, &cfg),
                                    StudioTab::Trigger => self.render_tab_trigger(ui, &cfg),
                                });
                        });
                    },
                );

                ui.add_space(8.0);

                // RIGHT LIVE VIEWPORT & 4 TELEMETRY CARDS
                let right_w = ui.available_width();
                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, avail_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        card_frame(BG_CARD, BORDER_SUBTLE, 12).show(ui, |ui| {
                            ui.set_min_height(avail_h - 22.0);
                            // Viewport Header
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("LIVE SENSOR VIEWPORT").strong().size(13.0).color(TEXT_MAIN));
                                    ui.label(
                                        RichText::new("Click image anywhere to pick target color")
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    egui::Frame::new()
                                        .fill(BG_INSET)
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(egui::Margin::same(4))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let pause_txt = if self.preview_paused { "RESUME FEED" } else { "PAUSE FEED" };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(pause_txt).strong().size(10.5).color(
                                                                if self.preview_paused {
                                                                    Color32::from_rgb(251, 191, 36)
                                                                } else {
                                                                    TEXT_MUTED
                                                                },
                                                            ),
                                                        )
                                                        .fill(if self.preview_paused {
                                                            Color32::from_rgb(59, 38, 6)
                                                        } else {
                                                            BG_INSET
                                                        }),
                                                    )
                                                    .clicked()
                                                {
                                                    self.preview_paused = !self.preview_paused;
                                                    self.engine.set_desktop_preview_active(!self.preview_paused);
                                                }

                                                let is_mask = cfg.preview_mode == "mask";
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("MASK VIEW").strong().size(10.5).color(
                                                                if !self.preview_paused && is_mask {
                                                                    Color32::from_rgb(52, 211, 153)
                                                                } else {
                                                                    TEXT_MUTED
                                                                },
                                                            ),
                                                        )
                                                        .fill(if !self.preview_paused && is_mask {
                                                            Color32::from_rgb(6, 78, 59)
                                                        } else {
                                                            BG_INSET
                                                        }),
                                                    )
                                                    .clicked()
                                                {
                                                    self.preview_paused = false;
                                                    self.engine.set_desktop_preview_active(true);
                                                    self.apply_patch("preview_mode", json!("mask"));
                                                }

                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("LIVE VIEW").strong().size(10.5).color(
                                                                if !self.preview_paused && !is_mask {
                                                                    Color32::from_rgb(125, 211, 252)
                                                                } else {
                                                                    TEXT_MUTED
                                                                },
                                                            ),
                                                        )
                                                        .fill(if !self.preview_paused && !is_mask {
                                                            ACCENT_DARK
                                                        } else {
                                                            BG_INSET
                                                        }),
                                                    )
                                                    .clicked()
                                                {
                                                    self.preview_paused = false;
                                                    self.engine.set_desktop_preview_active(true);
                                                    self.apply_patch("preview_mode", json!("normal"));
                                                }
                                            });
                                        });
                                });
                            });

                            ui.add_space(8.0);

                            // Viewport Canvas
                            let canvas_h = (ui.available_height() - 88.0).max(260.0);
                            let canvas_w = ui.available_width();
                            egui::Frame::new()
                                .fill(Color32::from_rgb(5, 8, 16))
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(6))
                                .show(ui, |ui| {
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(canvas_w - 4.0, canvas_h),
                                        Sense::click(),
                                    );
                                    if self.preview_paused {
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "Feed Paused — Zero Preview Overhead",
                                            FontId::proportional(14.0),
                                            Color32::from_rgb(100, 116, 139),
                                        );
                                    } else if let Some(tex) = &self.preview_tex {
                                        let aspect = PREVIEW_W as f32 / PREVIEW_H as f32;
                                        let mut draw_w = rect.width();
                                        let mut draw_h = draw_w / aspect;
                                        if draw_h > rect.height() {
                                            draw_h = rect.height();
                                            draw_w = draw_h * aspect;
                                        }
                                        let img_rect = Rect::from_center_size(
                                            rect.center(),
                                            Vec2::new(draw_w, draw_h),
                                        );
                                        ui.painter().image(
                                            tex.id(),
                                            img_rect,
                                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                        if resp.hovered() {
                                            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
                                        }
                                        if resp.clicked() {
                                            if let Some(pos) = resp.interact_pointer_pos() {
                                                if img_rect.contains(pos)
                                                    && self.last_rgba_pixels.len() >= PREVIEW_W * PREVIEW_H * 4
                                                {
                                                    let u = ((pos.x - img_rect.left()) / img_rect.width()).clamp(0.0, 0.999);
                                                    let v = ((pos.y - img_rect.top()) / img_rect.height()).clamp(0.0, 0.999);
                                                    let px = (u * PREVIEW_W as f32) as usize;
                                                    let py = (v * PREVIEW_H as f32) as usize;
                                                    let idx = (py * PREVIEW_W + px) * 4;
                                                    let r = self.last_rgba_pixels[idx];
                                                    let g = self.last_rgba_pixels[idx + 1];
                                                    let b = self.last_rgba_pixels[idx + 2];
                                                    self.apply_hex(&format!("#{r:02X}{g:02X}{b:02X}"));
                                                }
                                            }
                                        }
                                    } else {
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "Waiting for sensor feed...",
                                            FontId::proportional(13.0),
                                            TEXT_MUTED,
                                        );
                                    }
                                });

                            ui.add_space(10.0);

                            // Bottom 4 Telemetry Cards
                            ui.columns(4, |cols| {
                                tele_card(&mut cols[0], "SCAN FPS", &format!("{fps:.1}"), Color32::from_rgb(167, 139, 250));
                                tele_card(&mut cols[1], "FRAME TIME", &format!("{frame_ms:.2} ms"), ACCENT);
                                tele_card(&mut cols[2], "TARGET", &target_text, Color32::from_rgb(251, 191, 36));
                                tele_card(&mut cols[3], "PROCESS RAM", &format!("{ram_mb:.1} MB"), Color32::from_rgb(52, 211, 153));
                            });
                        });
                    },
                );
            });
        });

        let delay_ms = if running || !self.preview_paused {
            33
        } else {
            150
        };
        ctx.request_repaint_after(Duration::from_millis(delay_ms));
    }
}

impl AimexApp {
    fn render_tab_color(&mut self, ui: &mut egui::Ui, cfg: &AimexConfig) {
        card_frame(BG_SUB, BORDER_SUBTLE, 10).show(ui, |ui| {
            ui.label(RichText::new("TARGET COLOR").font(FontId::monospace(10.5)).strong().color(TEXT_MUTED));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let swatch_col = Color32::from_rgb(self.color_rgb[0], self.color_rgb[1], self.color_rgb[2]);
                let (s_rect, _) = ui.allocate_exact_size(Vec2::new(38.0, 30.0), Sense::hover());
                ui.painter().rect_filled(s_rect, CornerRadius::same(4), swatch_col);
                ui.painter().rect_stroke(s_rect, CornerRadius::same(4), Stroke::new(1.0_f32, Color32::from_rgb(71, 85, 105)), egui::StrokeKind::Inside);

                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.hex_input)
                        .desired_width(72.0)
                        .font(FontId::monospace(13.0)),
                );
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let h = self.hex_input.clone();
                    self.apply_hex(&h);
                }
                if ui
                    .add(egui::Button::new(RichText::new("SET").strong().size(11.0).color(ACCENT)).fill(BORDER_SUBTLE))
                    .clicked()
                {
                    let h = self.hex_input.clone();
                    self.apply_hex(&h);
                }
                if ui.color_edit_button_srgb(&mut self.color_rgb).changed() {
                    let hx = format!("#{:02X}{:02X}{:02X}", self.color_rgb[0], self.color_rgb[1], self.color_rgb[2]);
                    self.apply_hex(&hx);
                }
                let eye_lbl = if self.eyedropper_active { "Pick..." } else { "Eyedropper" };
                if ui
                    .add(egui::Button::new(RichText::new(eye_lbl).strong().size(11.0).color(Color32::WHITE)).fill(Color32::from_rgb(2, 132, 199)))
                    .clicked()
                {
                    self.eyedropper_active = true;
                    self.eyedropper_wait_release = true;
                }
            });

            if self.eyedropper_active {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Click anywhere on screen to sample pixel (ESC cancels)")
                        .size(10.5)
                        .color(Color32::from_rgb(125, 211, 252)),
                );
            }

            ui.add_space(8.0);
            ui.label(RichText::new("QUICK PRESETS").font(FontId::monospace(10.5)).strong().color(TEXT_MUTED));
            ui.add_space(4.0);
            ui.columns(8, |cols| {
                for (idx, (name, hx, fg)) in PRESETS.iter().enumerate() {
                    let rgb = parse_hex_rgb(hx);
                    let bg = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    if cols[idx]
                        .add(
                            egui::Button::new(RichText::new(*name).strong().size(9.5).color(*fg))
                                .fill(bg)
                                .min_size(Vec2::new(cols[idx].available_width(), 24.0)),
                        )
                        .clicked()
                    {
                        self.apply_hex(hx);
                    }
                }
            });
        });

        ui.add_space(10.0);
        if let Some(v) = slider_row(ui, "Hue Tolerance (±)", cfg.hue_tol, 3..=40, "") {
            self.apply_patch("hue_tol", json!(v));
        }
        if let Some(v) = slider_row(ui, "Minimum Saturation", cfg.sat_min, 10..=255, "") {
            self.apply_patch("sat_min", json!(v));
        }
        if let Some(v) = slider_row(ui, "Minimum Brightness", cfg.val_min, 10..=255, "") {
            self.apply_patch("val_min", json!(v));
        }
        if let Some(v) = slider_row(ui, "Min Target Area", cfg.min_area, 1..=200, " px²") {
            self.apply_patch("min_area", json!(v));
        }
    }

    fn render_tab_aim(&self, ui: &mut egui::Ui, cfg: &AimexConfig) {
        section_header(ui, "Input & Cursor Space");
        ui.label(RichText::new("Windows Input Method").strong().size(11.5).color(Color32::from_rgb(203, 213, 225)));
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            let cur_label = INPUT_MODE_LABELS
                .iter()
                .find(|(k, _)| *k == cfg.input_mode)
                .map(|(_, l)| *l)
                .unwrap_or(INPUT_MODE_LABELS[0].1);
            egui::ComboBox::from_id_salt("input_mode_combo")
                .selected_text(cur_label)
                .width(245.0)
                .show_ui(ui, |ui| {
                    for (k, lbl) in INPUT_MODE_LABELS {
                        if ui.selectable_label(cfg.input_mode == k, lbl).clicked() {
                            self.apply_patch("input_mode", json!(k));
                        }
                    }
                });
            if ui
                .add(
                    egui::Button::new(RichText::new("TEST INPUT").strong().size(11.0).color(Color32::WHITE))
                        .fill(Color32::from_rgb(2, 132, 199)),
                )
                .clicked()
            {
                let eng = Arc::clone(&self.engine);
                std::thread::spawn(move || {
                    eng.test_input_pulse();
                });
            }
        });

        ui.add_space(6.0);
        if let Some(val) = segmented_row(
            ui,
            "Aim Reference",
            &[("Auto (3D / 2D)", "auto"), ("3D Center", "center"), ("2D Cursor", "cursor")],
            &cfg.aim_anchor,
        ) {
            self.apply_patch("aim_anchor", json!(val));
        }

        section_header(ui, "Movement Curve & X/Y Axes");
        if let Some(val) = segmented_row(
            ui,
            "Movement Curve",
            &[("Bezier S-Curve (Human)", "scurve"), ("Linear (Classic)", "linear")],
            &cfg.aim_curve,
        ) {
            self.apply_patch("aim_curve", json!(val));
        }

        if let Some(v) = slider_row(ui, "Micro-Tremor (Humanize)", cfg.humanize_jitter, 0..=5, " px") {
            self.apply_patch("humanize_jitter", json!(v));
        }
        if let Some(v) = slider_row(ui, "Horizontal Smoothing X", cfg.smoothing_x, 1..=20, "") {
            self.apply_patch("smoothing_x", json!(v));
        }
        if let Some(v) = slider_row(ui, "Vertical Smoothing Y", cfg.smoothing_y, 1..=20, "") {
            self.apply_patch("smoothing_y", json!(v));
        }
        if let Some(v) = slider_row(ui, "Horizontal Sensitivity X", cfg.sens_x, 20..=375, "%") {
            self.apply_patch("sens_x", json!(v));
        }
        if let Some(v) = slider_row(ui, "Vertical Sensitivity Y", cfg.sens_y, 20..=375, "%") {
            self.apply_patch("sens_y", json!(v));
        }
    }

    fn render_tab_predict(&self, ui: &mut egui::Ui, cfg: &AimexConfig) {
        section_header(ui, "2D Kalman Filter & Decay");
        if let Some(val) = segmented_row(
            ui,
            "2D Kalman Motion Prediction",
            &[("OFF", "false"), ("ON (Kalman Lead)", "true")],
            if cfg.prediction_enabled { "true" } else { "false" },
        ) {
            self.apply_patch("prediction_enabled", json!(val == "true"));
        }
        if let Some(v) = slider_row(ui, "Prediction Lead Time", cfg.prediction_ms, 0..=150, " ms") {
            self.apply_patch("prediction_ms", json!(v));
        }
        if let Some(v) = slider_row(ui, "Occlusion Confidence Decay", cfg.kalman_decay_ms, 0..=200, " ms") {
            self.apply_patch("kalman_decay_ms", json!(v));
        }

        section_header(ui, "Compute, DXGI Capture & Timing");
        if let Some(val) = segmented_row(
            ui,
            "Compute Accelerator",
            &[("Auto (MT)", "auto"), ("Multi-Thread", "gpu"), ("Single-Thread", "cpu")],
            &cfg.compute_device,
        ) {
            self.apply_patch("compute_device", json!(val));
        }
        if let Some(val) = segmented_row(
            ui,
            "Screen Capture Backend",
            &[("Auto", "auto"), ("DXGI (GPU)", "dxgi"), ("GDI (BitBlt)", "mss")],
            &cfg.capture_backend,
        ) {
            self.apply_patch("capture_backend", json!(val));
        }
        if let Some(val) = segmented_row(
            ui,
            "Capture Area",
            &[("Center FOV Box", "false"), ("Full Monitor", "true")],
            if cfg.scan_fullscreen { "true" } else { "false" },
        ) {
            self.apply_patch("scan_fullscreen", json!(val == "true"));
        }
        if let Some(v) = slider_row(ui, "Scan Cooldown", cfg.move_cooldown_ms, 1..=20, " ms") {
            self.apply_patch("move_cooldown_ms", json!(v));
        }
        if let Some(v) = slider_row(ui, "Center FOV Size", cfg.scan_fov, 100..=1400, " px") {
            self.apply_patch("scan_fov", json!(v));
        }
        if let Some(v) = slider_row(ui, "Max Scan FPS", cfg.target_fps, 30..=240, " FPS") {
            self.apply_patch("target_fps", json!(v));
        }
    }

    fn render_tab_trigger(&mut self, ui: &mut egui::Ui, cfg: &AimexConfig) {
        ui.label(RichText::new("Activation Key (Hold-to-Aim)").strong().size(11.5).color(Color32::from_rgb(203, 213, 225)));
        ui.add_space(3.0);
        let cur_act = ACTIVATION_KEY_LABELS
            .iter()
            .find(|(k, _)| *k == cfg.activation_key)
            .map(|(_, l)| *l)
            .unwrap_or(ACTIVATION_KEY_LABELS[0].1);
        egui::ComboBox::from_id_salt("activation_key_combo")
            .selected_text(cur_act)
            .width(ui.available_width() - 8.0)
            .show_ui(ui, |ui| {
                for (k, lbl) in ACTIVATION_KEY_LABELS {
                    if ui.selectable_label(cfg.activation_key == k, lbl).clicked() {
                        self.apply_patch("activation_key", json!(k));
                    }
                }
            });

        ui.add_space(6.0);
        if let Some(val) = segmented_row(
            ui,
            "Target Priority",
            &[("Closest to Crosshair", "closest"), ("Largest Target", "largest")],
            &cfg.target_priority,
        ) {
            self.apply_patch("target_priority", json!(val));
        }

        if let Some(v) = slider_row(ui, "Aim Offset Y (-Up / +Down)", cfg.aim_offset_y, -60..=60, " px") {
            self.apply_patch("aim_offset_y", json!(v));
        }
        if let Some(v) = slider_row(ui, "Aim Offset X (-Left / +Right)", cfg.aim_offset_x, -60..=60, " px") {
            self.apply_patch("aim_offset_x", json!(v));
        }
        if let Some(v) = slider_row(ui, "Aim Deadzone (Snap Lock)", cfg.deadzone_px, 0..=25, " px") {
            self.apply_patch("deadzone_px", json!(v));
        }

        if let Some(val) = segmented_row(
            ui,
            "Auto-Click on Lock (Triggerbot)",
            &[("OFF", "false"), ("ON (AUTO-FIRE)", "true")],
            if cfg.auto_click { "true" } else { "false" },
        ) {
            self.apply_patch("auto_click", json!(val == "true"));
        }

        if let Some(val) = segmented_row(
            ui,
            "Auto-Shoot Mode",
            &[("Rapid Tap (CPS)", "rapid"), ("Constant Hold (Spray)", "hold")],
            &cfg.fire_mode,
        ) {
            self.apply_patch("fire_mode", json!(val));
        }

        if let Some(v) = slider_row(ui, "Rapid Fire Interval (Lower = Faster)", cfg.fire_rate_ms, 1..=250, " ms") {
            self.apply_patch("fire_rate_ms", json!(v));
        }
        if let Some(v) = slider_row(ui, "Hitbox Edge Tolerance", cfg.trigger_pad_px, 0..=8, " px") {
            self.apply_patch("trigger_pad_px", json!(v));
        }

        ui.add_space(6.0);
        if ui
            .add(
                egui::Button::new(RichText::new("Reset All Defaults").strong().size(11.5).color(TEXT_MAIN))
                    .fill(BORDER_SUBTLE)
                    .min_size(Vec2::new(ui.available_width(), 30.0)),
            )
            .clicked()
        {
            self.reset_all_defaults();
        }
    }
}

fn card_frame(fill: Color32, stroke: Color32, pad: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(pad))
}

fn pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(FontId::monospace(10.0)).strong().color(fg));
        });
}

fn section_header(ui: &mut egui::Ui, title: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title.to_ascii_uppercase())
                .font(FontId::monospace(10.5))
                .strong()
                .color(ACCENT),
        );
        ui.separator();
    });
    ui.add_space(2.0);
}

fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    current: i32,
    range: std::ops::RangeInclusive<i32>,
    suffix: &str,
) -> Option<i32> {
    let mut val = current;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).strong().size(11.5).color(Color32::from_rgb(203, 213, 225)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(23, 37, 61))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("{val}{suffix}"))
                            .font(FontId::monospace(10.5))
                            .strong()
                            .color(Color32::from_rgb(125, 211, 252)),
                    );
                });
        });
    });
    let resp = ui.add(
        egui::Slider::new(&mut val, range)
            .show_value(false)
            .trailing_fill(true),
    );
    ui.add_space(2.0);
    if resp.changed() && val != current {
        Some(val)
    } else {
        None
    }
}

fn segmented_row<'a>(
    ui: &mut egui::Ui,
    label: &str,
    options: &[(&str, &'a str)],
    current: &str,
) -> Option<&'a str> {
    let mut clicked_val: Option<&'a str> = None;
    ui.label(RichText::new(label).strong().size(11.5).color(Color32::from_rgb(203, 213, 225)));
    ui.add_space(2.0);
    egui::Frame::new()
        .fill(BG_INSET)
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.columns(options.len(), |cols| {
                for (idx, (lbl, val)) in options.iter().enumerate() {
                    let act = current == *val;
                    let btn = egui::Button::new(
                        RichText::new(*lbl)
                            .strong()
                            .size(10.5)
                            .color(if act { Color32::from_rgb(224, 242, 254) } else { TEXT_MUTED }),
                    )
                    .fill(if act { ACCENT_DARK } else { BG_INSET })
                    .corner_radius(CornerRadius::same(4))
                    .min_size(Vec2::new(cols[idx].available_width(), 24.0));
                    if cols[idx].add(btn).clicked() {
                        clicked_val = Some(*val);
                    }
                }
            });
        });
    ui.add_space(3.0);
    clicked_val
}

fn tele_card(ui: &mut egui::Ui, title: &str, val: &str, accent: Color32) {
    card_frame(BG_SUB, BORDER_SUBTLE, 8).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(title).font(FontId::monospace(10.0)).strong().color(TEXT_MUTED));
        ui.add_space(4.0);
        ui.label(RichText::new(val).font(FontId::monospace(14.5)).strong().color(accent));
    });
}

fn parse_hex_rgb(hex: &str) -> [u8; 3] {
    let c = hex.trim().trim_start_matches('#');
    if c.len() == 6 {
        let r = u8::from_str_radix(&c[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&c[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&c[4..6], 16).unwrap_or(0);
        [r, g, b]
    } else {
        [255, 0, 0]
    }
}

pub fn run_desktop_ui(engine: Arc<TrackerEngine>) {
    let logo = create_logo_rgba_image(64);
    let icon_data = egui::IconData {
        rgba: logo.into_raw(),
        width: 64,
        height: 64,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AimEX — Pro Color Studio")
            .with_inner_size([1000.0, 760.0])
            .with_resizable(false)
            .with_icon(Arc::new(icon_data)),
        ..Default::default()
    };

    let eng_for_app = Arc::clone(&engine);
    let _ = eframe::run_native(
        "AimEX",
        options,
        Box::new(move |cc| Ok(Box::new(AimexApp::new(cc, Arc::clone(&eng_for_app))))),
    );
    engine.shutdown();
}
