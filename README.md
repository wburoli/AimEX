# 🎯 AimEX

> **Native Rust color-tracking desktop studio — DXGI Desktop Duplication, multi-threaded HSV blob detection, 2D Kalman motion prediction, Bezier input curves, and an embedded MJPEG web remote.**

![Rust](https://img.shields.io/badge/Built%20With-Rust-000000?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-18181B?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-3F3F46?style=flat-square)

---

## 🚀 How to Use

1. **Launch `AimEX.exe`**
   - Double-click **`AimEX.exe`** to open the desktop UI studio (or pass `--mode 2` for the web dashboard only, `--mode 3` for both).
   - If your target application runs as Administrator, click **Elevate to Admin** in the top header so Win32 input reaches it.
2. **Pick Your Target Color (`Color` Tab)**
   - Enter a Hex color directly, pick one of the **8 presets**, use the fullscreen **Eyedropper**, or click directly inside the live preview image on the right to sample a color.
   - Tune **Hue Tolerance**, **Min Saturation**, **Min Brightness**, and **Min Target Area**, then switch the right viewport to **Mask View** to verify only your target highlights cleanly.
3. **Tune Aim & Motion (`Aim & Curves` & `Predict & HW` Tabs)**
   - Choose your Win32 input method (`mouse_event` or `SendInput`) and click **Test Input** to confirm cursor movement works.
   - Pick **Movement Curve** (`Bezier S-Curve` or `Linear`), **X/Y Smoothing**, **X/Y Sensitivity**, and **2D Kalman Motion Prediction** (Lead Time + Occlusion Confidence Decay).
   - Set **Capture Backend** (`Auto`, `DXGI`, or `BitBlt`) and **Center FOV Size** / **Max Scan FPS** (up to 240 FPS).
4. **Set Trigger & Activation Key (`Trigger` Tab)**
   - Pick an activation key (`always`, `rmb`, `lmb`, `x1`, `x2`, `shift`, `alt`) and optionally enable **Auto-Click on Lock** (`Rapid Tap` or `Constant Hold`).
5. **Start Tracking**
   - Press **`F4`** anytime (or click **Start Scanner**) to toggle tracking on or off.
   - Config saves automatically to `%APPDATA%\Aimex\config.txt`.

### CLI Options
```text
AimEX.exe [OPTIONS]
  --mode 1       Desktop UI Studio (default)
  --mode 2       Embedded HTTP + MJPEG Web Dashboard
  --mode 3       Both Desktop UI & Web Dashboard
  --smoke        Run non-GUI DXGI/GDI/pipeline self-check
  --help, -h     Show CLI help
```

---

## 🛠️ Build From Source

```bash
cargo test
cargo build --release
```

---

## 📄 License

Open source under the [MIT License](LICENSE). Built by **wburoli**.
