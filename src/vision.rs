#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HsvBounds {
    pub h_lo1: u8,
    pub h_hi1: u8,
    pub h_lo2: u8,
    pub wrap: bool,
    pub s_min: u8,
    pub v_min: u8,
}

impl HsvBounds {
    /// Precompute OpenCV-compatible HSV bounds (H: 0..179, S: 0..255, V: 0..255).
    pub fn from_params(hue_center: i32, hue_tol: i32, sat_min: i32, val_min: i32) -> Self {
        let h_mid = hue_center.rem_euclid(180);
        let h_tol = hue_tol.clamp(0, 90);
        let s_min = sat_min.clamp(0, 255) as u8;
        let v_min = val_min.clamp(0, 255) as u8;

        if h_mid - h_tol < 0 || h_mid + h_tol > 179 {
            Self {
                h_lo1: 0,
                h_hi1: ((h_mid + h_tol).rem_euclid(180)).min(179) as u8,
                h_lo2: ((h_mid - h_tol).rem_euclid(180)).max(0) as u8,
                wrap: true,
                s_min,
                v_min,
            }
        } else {
            Self {
                h_lo1: (h_mid - h_tol).max(0) as u8,
                h_hi1: (h_mid + h_tol).min(179) as u8,
                h_lo2: 0,
                wrap: false,
                s_min,
                v_min,
            }
        }
    }

    #[inline(always)]
    pub fn matches_hsv(self, h: u8, s: u8, v: u8) -> bool {
        if v < self.v_min || s < self.s_min {
            return false;
        }
        if self.wrap {
            h <= self.h_hi1 || h >= self.h_lo2
        } else {
            h >= self.h_lo1 && h <= self.h_hi1
        }
    }
}

/// Convert RGB (0..255) to OpenCV HSV (H: 0..179, S: 0..255, V: 0..255).
#[inline(always)]
pub fn rgb_to_cv_hsv(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let r_i = r as i32;
    let g_i = g as i32;
    let b_i = b as i32;
    let vmax = r_i.max(g_i).max(b_i);
    let vmin = r_i.min(g_i).min(b_i);
    let diff = vmax - vmin;

    let v = vmax as u8;
    let s = if vmax > 0 {
        ((diff * 255) / vmax) as u8
    } else {
        0
    };
    let hue = if diff == 0 {
        0
    } else if vmax == r_i {
        ((30 * (g_i - b_i)) / diff).rem_euclid(180)
    } else if vmax == g_i {
        60 + (30 * (b_i - r_i)) / diff
    } else {
        120 + (30 * (r_i - g_i)) / diff
    };

    (hue as u8, s, v)
}

/// Parse #RRGGBB (or RRGGBB) hex string and derive normalized hex, hue_center (0..179), sat_min, val_min.
pub fn hex_to_hsv_defaults(hex_code: &str) -> Option<(String, i32, i32, i32)> {
    let cleaned = hex_code.trim().trim_start_matches('#');
    if cleaned.len() != 6 || !cleaned.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&cleaned[0..2], 16).ok()?;
    let g = u8::from_str_radix(&cleaned[2..4], 16).ok()?;
    let b = u8::from_str_radix(&cleaned[4..6], 16).ok()?;

    let rf = r as f64 / 255.0;
    let gf = g as f64 / 255.0;
    let bf = b as f64 / 255.0;
    let maxc = rf.max(gf).max(bf);
    let minc = rf.min(gf).min(bf);
    let v_f = maxc;
    let diff = maxc - minc;
    let s_f = if maxc > 0.0 { diff / maxc } else { 0.0 };
    let h_f = if diff <= 1e-12 {
        0.0
    } else if (maxc - rf).abs() < 1e-12 {
        ((gf - bf) / diff).rem_euclid(6.0) / 6.0
    } else if (maxc - gf).abs() < 1e-12 {
        (((bf - rf) / diff) + 2.0) / 6.0
    } else {
        (((rf - gf) / diff) + 4.0) / 6.0
    };

    let hue_center = ((h_f * 180.0).round() as i32).rem_euclid(180);
    let sat_min = 20.max(((s_f * 255.0).round() * 0.6) as i32);
    let val_min = 20.max(((v_f * 255.0).round() * 0.6) as i32);
    let normalized = format!("#{}", cleaned.to_ascii_uppercase());
    Some((normalized, hue_center, sat_min, val_min))
}

#[inline]
fn process_mask_rows(
    bgra: &[u8],
    out_mask: &mut [u8],
    w: usize,
    y_start: usize,
    bounds: HsvBounds,
    ui_rect: Option<(usize, usize, usize, usize)>,
) {
    let rows = out_mask.len() / w;
    for local_y in 0..rows {
        let y = y_start + local_y;
        let row_bgra = &bgra[local_y * w * 4..(local_y + 1) * w * 4];
        let row_mask = &mut out_mask[local_y * w..(local_y + 1) * w];

        for (x, px) in row_bgra.chunks_exact(4).enumerate() {
            let b = px[0];
            let g = px[1];
            let r = px[2];
            let (h, s, v) = rgb_to_cv_hsv(r, g, b);
            row_mask[x] = if bounds.matches_hsv(h, s, v) { 255 } else { 0 };
        }

        if let Some((ux1, uy1, ux2, uy2)) = ui_rect {
            if y >= uy1 && y < uy2 && ux1 < ux2 && ux2 <= w {
                row_mask[ux1..ux2].fill(0);
            }
        }
    }
}

/// Convert BGRA buffer into a 0/255 mask with optional UI exclusion rectangle and optional parallel row scanning.
pub fn bgra_hsv_mask(
    bgra: &[u8],
    w: usize,
    h: usize,
    bounds: HsvBounds,
    ui_rect: Option<(i32, i32, i32, i32)>,
    out_mask: &mut [u8],
    parallel: bool,
) {
    if w == 0 || h == 0 || bgra.len() < w * h * 4 || out_mask.len() < w * h {
        return;
    }

    let clamped_rect = ui_rect.and_then(|(x1, y1, x2, y2)| {
        let cx1 = x1.max(0).min(w as i32) as usize;
        let cy1 = y1.max(0).min(h as i32) as usize;
        let cx2 = x2.max(0).min(w as i32) as usize;
        let cy2 = y2.max(0).min(h as i32) as usize;
        if cx1 < cx2 && cy1 < cy2 {
            Some((cx1, cy1, cx2, cy2))
        } else {
            None
        }
    });

    let total = w * h;
    let out_slice = &mut out_mask[..total];
    let bgra_slice = &bgra[..total * 4];

    if parallel && total >= 65_536 {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 8))
            .unwrap_or(4);
        let chunk_rows = (h + threads - 1) / threads;
        if chunk_rows > 0 && chunk_rows < h {
            let chunk_mask_len = chunk_rows * w;
            let chunk_bgra_len = chunk_rows * w * 4;
            std::thread::scope(|scope| {
                for (chunk_idx, (mask_chunk, bgra_chunk)) in out_slice
                    .chunks_mut(chunk_mask_len)
                    .zip(bgra_slice.chunks(chunk_bgra_len))
                    .enumerate()
                {
                    let y_start = chunk_idx * chunk_rows;
                    scope.spawn(move || {
                        process_mask_rows(bgra_chunk, mask_chunk, w, y_start, bounds, clamped_rect);
                    });
                }
            });
            return;
        }
    }

    process_mask_rows(bgra_slice, out_slice, w, 0, bounds, clamped_rect);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blob {
    pub area: usize,
    pub cx: i32,
    pub cy: i32,
    pub bx: i32,
    pub by: i32,
    pub bw: i32,
    pub bh: i32,
}

/// Connected-component blob finder using coarse grid-block clustering (matching test.py find_target_blobs).
pub fn find_target_blobs(mask_u8: &[u8], w: usize, h: usize, min_area: usize) -> Vec<Blob> {
    if w == 0 || h == 0 || mask_u8.len() < w * h {
        return Vec::new();
    }

    let step = if h * w > 640_000 { 8 } else { 4 };
    let gh = (h + step - 1) / step;
    let gw = (w + step - 1) / step;
    let mut grid = vec![false; gh * gw];
    let mut active_cells = Vec::new();

    for gy in 0..gh {
        let y0 = gy * step;
        let y1 = (y0 + step).min(h);
        for gx in 0..gw {
            let x0 = gx * step;
            let x1 = (x0 + step).min(w);
            let mut has_any = false;
            'cell: for y in y0..y1 {
                let row = &mask_u8[y * w..(y + 1) * w];
                for &v in &row[x0..x1] {
                    if v > 0 {
                        has_any = true;
                        break 'cell;
                    }
                }
            }
            if has_any {
                grid[gy * gw + gx] = true;
                active_cells.push((gy, gx));
            }
        }
    }

    if active_cells.is_empty() {
        return Vec::new();
    }

    // Fast path when >65% of grid is active
    if active_cells.len() * 100 > gh * gw * 65 {
        let mut area = 0usize;
        let mut sum_x = 0u64;
        let mut sum_y = 0u64;
        let mut bx0 = w;
        let mut bx1 = 0usize;
        let mut by0 = h;
        let mut by1 = 0usize;

        for y in 0..h {
            let row = &mask_u8[y * w..(y + 1) * w];
            for (x, &v) in row.iter().enumerate() {
                if v > 0 {
                    area += 1;
                    sum_x += x as u64;
                    sum_y += y as u64;
                    bx0 = bx0.min(x);
                    bx1 = bx1.max(x);
                    by0 = by0.min(y);
                    by1 = by1.max(y);
                }
            }
        }
        if area < min_area {
            return Vec::new();
        }
        let cx = (sum_x as f64 / area as f64).round() as i32;
        let cy = (sum_y as f64 / area as f64).round() as i32;
        return vec![Blob {
            area,
            cx,
            cy,
            bx: bx0 as i32,
            by: by0 as i32,
            bw: (bx1 - bx0 + 1) as i32,
            bh: (by1 - by0 + 1) as i32,
        }];
    }

    let mut visited = vec![false; gh * gw];
    let mut queue = Vec::with_capacity(64);
    let mut comp_cells = Vec::with_capacity(64);
    let mut blobs = Vec::new();

    for &(sy, sx) in &active_cells {
        let s_idx = sy * gw + sx;
        if visited[s_idx] {
            continue;
        }
        visited[s_idx] = true;
        queue.clear();
        comp_cells.clear();
        queue.push((sy, sx));

        while let Some((cy, cx)) = queue.pop() {
            comp_cells.push((cy, cx));
            let y_min = cy.saturating_sub(1);
            let y_max = (cy + 1).min(gh - 1);
            let x_min = cx.saturating_sub(1);
            let x_max = (cx + 1).min(gw - 1);
            for ny in y_min..=y_max {
                for nx in x_min..=x_max {
                    let n_idx = ny * gw + nx;
                    if grid[n_idx] && !visited[n_idx] {
                        visited[n_idx] = true;
                        queue.push((ny, nx));
                    }
                }
            }
        }

        let mut area = 0usize;
        let mut sum_x = 0u64;
        let mut sum_y = 0u64;
        let mut bx0 = w;
        let mut bx1 = 0usize;
        let mut by0 = h;
        let mut by1 = 0usize;

        for &(cy_c, cx_c) in &comp_cells {
            let y0 = cy_c * step;
            let y1 = (y0 + step).min(h);
            let x0 = cx_c * step;
            let x1 = (x0 + step).min(w);
            for y in y0..y1 {
                let row = &mask_u8[y * w..(y + 1) * w];
                for x in x0..x1 {
                    if row[x] > 0 {
                        area += 1;
                        sum_x += x as u64;
                        sum_y += y as u64;
                        bx0 = bx0.min(x);
                        bx1 = bx1.max(x);
                        by0 = by0.min(y);
                        by1 = by1.max(y);
                    }
                }
            }
        }

        if area < min_area {
            continue;
        }
        let cx = (sum_x as f64 / area as f64).round() as i32;
        let cy = (sum_y as f64 / area as f64).round() as i32;
        blobs.push(Blob {
            area,
            cx,
            cy,
            bx: bx0 as i32,
            by: by0 as i32,
            bw: (bx1 - bx0 + 1) as i32,
            bh: (by1 - by0 + 1) as i32,
        });
    }

    blobs
}

/// Select the highest-priority target blob ("closest" to crosshair or "largest" area).
pub fn select_best_blob(blobs: &[Blob], ref_x: i32, ref_y: i32, priority: &str) -> Option<Blob> {
    if blobs.is_empty() {
        return None;
    }
    let mut best: Option<(i64, Blob)> = None;
    for &blob in blobs {
        let score = if priority == "closest" {
            let dx = (blob.cx - ref_x) as i64;
            let dy = (blob.cy - ref_y) as i64;
            -(dx * dx + dy * dy)
        } else {
            blob.area as i64
        };
        if best.map_or(true, |(b_score, _)| score > b_score) {
            best = Some((score, blob));
        }
    }
    best.map(|(_, b)| b)
}

/// Check if crosshair is inside target hitbox AND touches target pixels or inner core.
pub fn is_crosshair_on_target(
    mask_u8: Option<&[u8]>,
    w: usize,
    h: usize,
    blob: Blob,
    ref_lx: i32,
    ref_ly: i32,
    pad: i32,
) -> bool {
    let p = pad.max(0);
    if ref_lx < blob.bx - p
        || ref_lx > blob.bx + blob.bw + p
        || ref_ly < blob.by - p
        || ref_ly > blob.by + blob.bh + p
    {
        return false;
    }
    if let Some(mask) = mask_u8 {
        if w > 0 && h > 0 && mask.len() >= w * h {
            let x0 = (ref_lx - p).max(0) as usize;
            let x1 = (ref_lx + p + 1).min(w as i32).max(0) as usize;
            let y0 = (ref_ly - p).max(0) as usize;
            let y1 = (ref_ly + p + 1).min(h as i32).max(0) as usize;
            for y in y0..y1 {
                let row = &mask[y * w..(y + 1) * w];
                for x in x0..x1 {
                    if row[x] > 0 {
                        return true;
                    }
                }
            }
            let core_r = 2.5_f64.max(blob.bw.min(blob.bh) as f64 * 0.25);
            let dist = ((ref_lx - blob.cx) as f64).hypot((ref_ly - blob.cy) as f64);
            return dist <= core_r;
        }
    }
    true
}
