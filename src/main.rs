#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod engine;
mod kalman;
mod logo;
mod ui;
mod vision;
mod web;
mod web_html;
mod win32;

use crate::config::{get_appdata_dir, AimexConfig};
use crate::engine::TrackerEngine;
use crate::kalman::KalmanTracker2D;
use crate::vision::{bgra_hsv_mask, find_target_blobs, hex_to_hsv_defaults, HsvBounds};
use crate::web::{find_free_port, run_web_and_tunnel};
use crate::web_html::render_html_page;
use crate::win32::{
    attach_or_alloc_console, attach_parent_console, enable_dpi_awareness, get_process_ram_mb,
    hide_console_window, is_admin, AimController, DxgiCapturer, GdiCapturer,
};
use std::process::ExitCode;
use std::sync::Arc;

fn print_help() {
    println!("AimEX - Pro Color Studio (Pure Rust Native Edition)");
    println!("Usage: AimEX.exe [OPTIONS]");
    println!("  --mode 1    Launch Desktop UI Studio (default)");
    println!("  --mode 2    Launch Embedded HTTP + MJPEG Web Dashboard");
    println!("  --mode 3    Launch Both (Desktop UI + Web Dashboard)");
    println!("  --mode 0    Exit immediately");
    println!("  --smoke     Run self-check diagnostics and exit 0");
    println!("  --help      Show this help message");
}

fn run_smoke_test() -> Result<(), String> {
    // 1. Config & AppData check
    let app_dir = get_appdata_dir();
    let cfg = AimexConfig::default();
    if cfg.selected_hex != "#FF0000" || cfg.target_fps != 240 {
        return Err("Unexpected default config values".to_string());
    }
    println!(
        "[SMOKE] config OK (appdata={}, hex={}, fps={})",
        app_dir.display(),
        cfg.selected_hex,
        cfg.target_fps
    );

    // 2. HSV conversion + BGRA masking + UI rect exclusion + Blob detection
    let (_hex, hc, s_min, v_min) =
        hex_to_hsv_defaults("#FF0000").ok_or("hex_to_hsv_defaults failed")?;
    let bounds = HsvBounds::from_params(hc, 12, s_min, v_min);
    let (w, h) = (64usize, 64usize);
    let mut bgra = vec![0u8; w * h * 4];
    for y in 10..20 {
        for x in 10..20 {
            let idx = (y * w + x) * 4;
            bgra[idx] = 0; // B
            bgra[idx + 1] = 0; // G
            bgra[idx + 2] = 255; // R
            bgra[idx + 3] = 255;
        }
    }
    let mut mask = vec![0u8; w * h];
    bgra_hsv_mask(&bgra, w, h, bounds, None, &mut mask, false);
    let blobs = find_target_blobs(&mask, w, h, 10);
    if blobs.len() != 1 || blobs[0].area != 100 {
        return Err(format!("Expected 1 blob of area 100, got {:?}", blobs));
    }
    println!("[SMOKE] vision HSV mask + blob detector OK (area={})", blobs[0].area);

    // 3. 2D Kalman prediction check
    let mut kf = KalmanTracker2D::default();
    let _ = kf.predict_target_position(100, 100, 20, 20, 0.0, true, 45, 2.0, 300);
    let (px, _py, ldx, _ldy) =
        kf.predict_target_position(120, 100, 20, 20, 0.05, true, 45, 2.0, 300);
    if px <= 120 || ldx <= 0 {
        return Err(format!("Expected positive Kalman lead, got px={px}, ldx={ldx}"));
    }
    println!("[SMOKE] 2D Kalman filter OK (pred_x={px}, lead_dx={ldx})");

    // 4. Bezier S-curve step check
    let mut aim = AimController::default();
    let (sx, sy, in_dz) = aim.compute_move_step(150, 100, 100, 100, 2, 3, 3, 100, 100, "scurve", 0, 0.1);
    if in_dz || sx <= 0 || sy != 0 {
        return Err(format!("Unexpected Bezier step: sx={sx}, sy={sy}, dz={in_dz}"));
    }
    println!("[SMOKE] Bezier S-curve step OK (sx={sx}, sy={sy})");

    // 5. Capture & HTML dashboard probe
    let gdi_ok = GdiCapturer::new().grab(0, 0, 8, 8).is_some();
    let dxgi_avail = DxgiCapturer::new().available;
    let html = render_html_page();
    let free_port = find_free_port(5000, 20);
    if !html.contains("AimEX") {
        return Err("Web HTML render missing title".to_string());
    }
    println!(
        "[SMOKE] capture & web probe OK (dxgi={}, gdi={}, port={}, ram={} MB, admin={})",
        dxgi_avail,
        gdi_ok,
        free_port,
        get_process_ram_mb(),
        is_admin()
    );
    Ok(())
}

fn main() -> ExitCode {
    enable_dpi_awareness();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = attach_parent_console();
        print_help();
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|a| a == "--smoke") {
        let _ = attach_parent_console();
        return match run_smoke_test() {
            Ok(()) => {
                println!("[SMOKE] ALL CHECKS PASSED");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("[SMOKE] FAILED: {e}");
                ExitCode::from(1)
            }
        };
    }

    let mut cli_choice: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--mode" && i + 1 < args.len() {
            let val = args[i + 1].as_str();
            if matches!(val, "0" | "1" | "2" | "3") {
                cli_choice = Some(val.to_string());
            }
            i += 2;
            continue;
        }
        i += 1;
    }

    let choice = cli_choice.unwrap_or_else(|| "1".to_string());
    if choice == "0" {
        return ExitCode::SUCCESS;
    }

    let engine = TrackerEngine::new(None);
    engine.state.lock().unwrap().launch_mode = choice.clone();

    let eng_loop = Arc::clone(&engine);
    std::thread::spawn(move || {
        eng_loop.run_loop();
    });

    match choice.as_str() {
        "1" => {
            hide_console_window();
            ui::run_desktop_ui(engine);
        }
        "2" => {
            attach_or_alloc_console();
            run_web_and_tunnel(engine, false);
        }
        _ => {
            let eng_web = Arc::clone(&engine);
            let web_handle = std::thread::spawn(move || {
                run_web_and_tunnel(eng_web, true);
            });
            ui::run_desktop_ui(engine);
            let _ = web_handle.join();
        }
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use crate::kalman::KalmanTracker2D;
    use crate::vision::{
        bgra_hsv_mask, find_target_blobs, hex_to_hsv_defaults, is_crosshair_on_target,
        rgb_to_cv_hsv, select_best_blob, HsvBounds,
    };
    use crate::win32::AimController;

    #[test]
    fn test_hsv_conversion_and_masking() {
        // Pure red -> H=0, S=255, V=255
        assert_eq!(rgb_to_cv_hsv(255, 0, 0), (0, 255, 255));
        // Pure green -> H=60, S=255, V=255
        assert_eq!(rgb_to_cv_hsv(0, 255, 0), (60, 255, 255));
        // Pure blue -> H=120, S=255, V=255
        assert_eq!(rgb_to_cv_hsv(0, 0, 255), (120, 255, 255));

        let (hex, hc, s_min, v_min) = hex_to_hsv_defaults("#ff0000").unwrap();
        assert_eq!(hex, "#FF0000");
        assert_eq!(hc, 0);
        // Red wraps around hue 0/179
        let bounds = HsvBounds::from_params(hc, 12, s_min, v_min);
        assert!(bounds.wrap);
        assert!(bounds.matches_hsv(0, 255, 255));
        assert!(bounds.matches_hsv(175, 200, 200));
        assert!(!bounds.matches_hsv(60, 255, 255));

        // Test BGRA mask with UI exclusion rect (covers x=0..4, y=0..4)
        let (w, h) = (16usize, 16usize);
        let mut bgra = vec![0u8; w * h * 4];
        for y in 0..8 {
            for x in 0..8 {
                let idx = (y * w + x) * 4;
                bgra[idx] = 0; // B
                bgra[idx + 1] = 0; // G
                bgra[idx + 2] = 255; // R
                bgra[idx + 3] = 255;
            }
        }
        let mut mask = vec![0u8; w * h];
        bgra_hsv_mask(&bgra, w, h, bounds, Some((0, 0, 4, 4)), &mut mask, false);
        // Excluded UI region must be 0
        assert_eq!(mask[0], 0);
        assert_eq!(mask[3 * w + 3], 0);
        // Outside UI region inside 8x8 red square must be 255
        assert_eq!(mask[5 * w + 5], 255);
        // Outside red square must be 0
        assert_eq!(mask[10 * w + 10], 0);
    }

    #[test]
    fn test_parallel_hsv_mask_matches_single_thread() {
        let (w, h) = (300usize, 300usize);
        let mut bgra = vec![0u8; w * h * 4];
        for y in 40..90 {
            for x in 100..160 {
                let idx = (y * w + x) * 4;
                bgra[idx] = 240; // B
                bgra[idx + 1] = 40; // G
                bgra[idx + 2] = 180; // R (purple-ish)
                bgra[idx + 3] = 255;
            }
        }
        let (_, hc, s_min, v_min) = hex_to_hsv_defaults("#B428F0").unwrap();
        let bounds = HsvBounds::from_params(hc, 15, s_min, v_min);
        let mut m1 = vec![0u8; w * h];
        let mut m2 = vec![0u8; w * h];
        bgra_hsv_mask(&bgra, w, h, bounds, Some((0, 0, 20, 20)), &mut m1, false);
        bgra_hsv_mask(&bgra, w, h, bounds, Some((0, 0, 20, 20)), &mut m2, true);
        assert_eq!(m1, m2);
        assert!(m1.iter().filter(|&&v| v == 255).count() > 0);
    }

    #[test]
    fn test_blob_detection_and_priority() {
        let (w, h) = (64usize, 64usize);
        let mut mask = vec![0u8; w * h];
        // Small blob at (10..14, 10..14) -> area 16
        for y in 10..14 {
            for x in 10..14 {
                mask[y * w + x] = 255;
            }
        }
        // Larger blob at (40..50, 40..50) -> area 100
        for y in 40..50 {
            for x in 40..50 {
                mask[y * w + x] = 255;
            }
        }
        // Tiny noise blob of area 3 (below min_area=10)
        mask[2 * w + 55] = 255;
        mask[2 * w + 56] = 255;
        mask[2 * w + 57] = 255;

        let blobs = find_target_blobs(&mask, w, h, 10);
        assert_eq!(blobs.len(), 2);

        let largest = select_best_blob(&blobs, 10, 10, "largest").unwrap();
        assert_eq!(largest.area, 100);

        let closest = select_best_blob(&blobs, 11, 11, "closest").unwrap();
        assert_eq!(closest.area, 16);

        assert!(is_crosshair_on_target(Some(&mask), w, h, closest, 11, 11, 1));
        assert!(!is_crosshair_on_target(Some(&mask), w, h, closest, 30, 30, 1));
    }

    #[test]
    fn test_kalman_prediction_and_occlusion_decay() {
        let mut kf = KalmanTracker2D::default();
        // Simulate target moving right at +400 px/s (20 px per 50ms)
        let (p0x, p0y, l0x, l0y) =
            kf.predict_target_position(100, 200, 20, 20, 1.00, true, 50, 2.0, 300);
        assert_eq!((p0x, p0y, l0x, l0y), (100, 200, 0, 0));

        for step in 1..=5 {
            let t = 1.00 + (step as f64) * 0.05;
            let raw_x = 100 + step * 20;
            let (px, _py, ldx, ldy) =
                kf.predict_target_position(raw_x, 200, 20, 20, t, true, 50, 2.0, 300);
            assert!(px > raw_x, "step {step} should lead ahead of {raw_x}, got {px}");
            assert!(ldx > 0);
            assert_eq!(ldy, 0);
        }

        // Brief occlusion 25ms later (within 85ms decay window)
        let decayed = kf.predict_occlusion_decay(1.275, true, 50, 85, 300).unwrap();
        assert!(decayed.0 > 200);
        assert!(decayed.4 > 0.5 && decayed.4 < 1.0);

        // Past occlusion window -> resets and returns None
        let expired = kf.predict_occlusion_decay(1.40, true, 50, 85, 300);
        assert!(expired.is_none());
        assert!(!kf.init);
    }

    #[test]
    fn test_bezier_scurve_and_linear_stepping() {
        let mut aim = AimController::default();

        // Inside deadzone -> returns (0, 0, true) and resets remainder
        let (dx0, dy0, dz0) =
            aim.compute_move_step(101, 101, 100, 100, 2, 3, 3, 100, 100, "scurve", 0, 0.0);
        assert!(dz0);
        assert_eq!((dx0, dy0), (0, 0));

        // Linear instant snap (smoothing=1, sens=100%)
        let (lx, ly, ldz) =
            aim.compute_move_step(140, 120, 100, 100, 2, 1, 1, 100, 100, "linear", 0, 0.0);
        assert!(!ldz);
        assert_eq!((lx, ly), (40, 20));

        // Bezier S-curve ramp: step size grows smoothly across frames as scurve_prog increases
        aim.reset_remainder();
        let (s1, _, _) =
            aim.compute_move_step(200, 100, 100, 100, 2, 4, 4, 100, 100, "scurve", 0, 0.01);
        let (s2, _, _) =
            aim.compute_move_step(200, 100, 100, 100, 2, 4, 4, 100, 100, "scurve", 0, 0.02);
        let (s3, _, _) =
            aim.compute_move_step(200, 100, 100, 100, 2, 4, 4, 100, 100, "scurve", 0, 0.03);
        assert!(s1 > 0 && s2 >= s1 && s3 >= s2);
        assert!(s1 < 25, "S-curve should ease in smoothly instead of jumping full distance");
    }
}
