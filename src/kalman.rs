#[derive(Clone, Debug)]
pub struct KalmanTracker2D {
    pub init: bool,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub px: [f64; 3],
    pub py: [f64; 3],
    pub last_t: f64,
    pub seen_t: f64,
    pub bw: i32,
    pub bh: i32,
    pub confidence: f64,
}

impl Default for KalmanTracker2D {
    fn default() -> Self {
        Self {
            init: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            px: [25.0, 0.0, 2500.0],
            py: [25.0, 0.0, 2500.0],
            last_t: 0.0,
            seen_t: 0.0,
            bw: 20,
            bh: 20,
            confidence: 0.0,
        }
    }
}

impl KalmanTracker2D {
    pub fn reset(&mut self) {
        self.init = false;
        self.x = 0.0;
        self.y = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.px = [25.0, 0.0, 2500.0];
        self.py = [25.0, 0.0, 2500.0];
        self.last_t = 0.0;
        self.seen_t = 0.0;
        self.confidence = 0.0;
    }

    /// Advance 1D constant-velocity Kalman state and optionally assimilate observation z.
    pub fn axis_step(pos: f64, vel: f64, p: &mut [f64; 3], dt: f64, z: Option<f64>) -> (f64, f64) {
        let pos_p = pos + vel * dt;
        let q_pos = 4.0 * dt;
        let q_vel = 25000.0 * dt;
        let p00 = p[0] + dt * (2.0 * p[1] + dt * p[2]) + q_pos;
        let p01 = p[1] + dt * p[2];
        let p11 = p[2] + q_vel;

        if let Some(meas) = z {
            let r_meas = 3.5;
            let s_inn = p00 + r_meas;
            let k0 = p00 / s_inn;
            let k1 = p01 / s_inn;
            let innov = meas - pos_p;
            let new_pos = pos_p + k0 * innov;
            let new_vel = vel + k1 * innov;
            p[2] = (p11 - k1 * p01).max(1e-3);
            p[1] = p01 - k1 * p00;
            p[0] = (p00 - k0 * p00).max(1e-3);
            (new_pos, new_vel)
        } else {
            p[0] = p00;
            p[1] = p01;
            p[2] = p11;
            (pos_p, vel)
        }
    }

    /// 2D Kalman Filter update + velocity lead projection -> (pred_x, pred_y, lead_dx, lead_dy).
    pub fn predict_target_position(
        &mut self,
        raw_x: i32,
        raw_y: i32,
        bw: i32,
        bh: i32,
        now_sec: f64,
        prediction_enabled: bool,
        prediction_ms: i32,
        last_frame_ms: f64,
        scan_fov: i32,
    ) -> (i32, i32, i32, i32) {
        let dt = now_sec - self.last_t;
        let jump_limit = 180.0_f64.max(bw.max(bh) as f64 * 3.5);
        if !self.init
            || dt <= 1e-4
            || dt > 0.25
            || ((raw_x as f64 - self.x).hypot(raw_y as f64 - self.y) > jump_limit)
        {
            self.init = true;
            self.x = raw_x as f64;
            self.y = raw_y as f64;
            self.vx = 0.0;
            self.vy = 0.0;
            self.px = [25.0, 0.0, 2500.0];
            self.py = [25.0, 0.0, 2500.0];
            self.last_t = now_sec;
            self.seen_t = now_sec;
            self.bw = bw;
            self.bh = bh;
            self.confidence = 1.0;
            return (raw_x, raw_y, 0, 0);
        }

        let (nx, nvx) = Self::axis_step(self.x, self.vx, &mut self.px, dt, Some(raw_x as f64));
        let (ny, nvy) = Self::axis_step(self.y, self.vy, &mut self.py, dt, Some(raw_y as f64));
        self.x = nx;
        self.vx = nvx;
        self.y = ny;
        self.vy = nvy;
        self.last_t = now_sec;
        self.seen_t = now_sec;
        self.bw = bw;
        self.bh = bh;
        self.confidence = 1.0;

        if !prediction_enabled || prediction_ms <= 0 {
            return (raw_x, raw_y, 0, 0);
        }

        if self.vx.hypot(self.vy) < 16.0 {
            return (raw_x, raw_y, 0, 0);
        }

        let t_lead = (prediction_ms as f64 / 1000.0) + (last_frame_ms / 1000.0 * 0.5).min(0.025);
        let mut lead_x = self.vx * t_lead;
        let mut lead_y = self.vy * t_lead;
        let max_lead = 45.0_f64.max((scan_fov as f64 * 0.35).min(180.0));
        let lead_mag = lead_x.hypot(lead_y);
        if lead_mag > max_lead && lead_mag > 1e-6 {
            let scale = max_lead / lead_mag;
            lead_x *= scale;
            lead_y *= scale;
        }

        let lx = lead_x.round() as i32;
        let ly = lead_y.round() as i32;
        (
            (raw_x as f64 + lead_x).round() as i32,
            (raw_y as f64 + lead_y).round() as i32,
            lx,
            ly,
        )
    }

    /// Smoothly decay 2D Kalman velocity during brief occlusion; returns (pred_x, pred_y, lead_dx, lead_dy, conf).
    pub fn predict_occlusion_decay(
        &mut self,
        now_sec: f64,
        prediction_enabled: bool,
        prediction_ms: i32,
        kalman_decay_ms: i32,
        scan_fov: i32,
    ) -> Option<(i32, i32, i32, i32, f64)> {
        if !self.init || !prediction_enabled || kalman_decay_ms <= 0 {
            self.reset();
            return None;
        }

        let missing_dt = now_sec - self.seen_t;
        let decay_sec = kalman_decay_ms as f64 / 1000.0;
        if missing_dt < 0.0 || missing_dt > decay_sec {
            self.reset();
            return None;
        }

        let dt = (now_sec - self.last_t).clamp(1e-4, 0.05);
        self.last_t = now_sec;
        let conf = (1.0 - (missing_dt / decay_sec)).max(0.0);
        self.confidence = conf;

        let decay_mul = (-dt / 0.02_f64.max(decay_sec * 0.45)).exp();
        self.vx *= decay_mul;
        self.vy *= decay_mul;
        let (nx, nvx) = Self::axis_step(self.x, self.vx, &mut self.px, dt, None);
        let (ny, nvy) = Self::axis_step(self.y, self.vy, &mut self.py, dt, None);
        self.x = nx;
        self.vx = nvx;
        self.y = ny;
        self.vy = nvy;

        let t_lead = (prediction_ms as f64 / 1000.0) * conf;
        let mut lead_x = self.vx * t_lead;
        let mut lead_y = self.vy * t_lead;
        let max_lead = 45.0_f64.max((scan_fov as f64 * 0.35).min(180.0));
        let lead_mag = lead_x.hypot(lead_y);
        if lead_mag > max_lead && lead_mag > 1e-6 {
            let scale = max_lead / lead_mag;
            lead_x *= scale;
            lead_y *= scale;
        }

        Some((
            (self.x + lead_x).round() as i32,
            (self.y + lead_y).round() as i32,
            lead_x.round() as i32,
            lead_y.round() as i32,
            conf,
        ))
    }
}
