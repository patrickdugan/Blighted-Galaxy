//! Multi-threaded 2D isotropic wave-equation PDE solver for physical shock wave
//! fronts plus a retarded quadrupolar gravitational-wave spacetime metric field
//! with diffeomorphic Kerr gravitational wells and Lense-Thirring frame-dragging twist.
//!
//! Zero external crate dependencies: parallel row-stripe execution runs on the
//! persistent `worker_pool::global_pool()`, producing bitwise-identical results
//! across any thread count with microsecond wake latency.

use crate::worker_pool::global_pool;
use std::f32::consts::{PI, TAU};

/// Gravitational well warping the spacetime lattice and background light field.
#[derive(Clone, Copy, Debug)]
pub struct GravityWell {
    /// Normalized viewport coordinates in [0, 1] x [0, 1].
    pub nx: f32,
    pub ny: f32,
    /// Dimensionless funnel depth (typical 0.015 .. 0.14).
    pub strength: f32,
    /// Dimensionless Kerr spin a* in [-0.99, 0.99] driving rotational frame drag.
    pub spin: f32,
    /// Softening core radius in normalized screen height units.
    pub core_r: f32,
}

/// Retarded quadrupolar gravitational-wave emission snapshot stored in a ring buffer.
#[derive(Clone, Copy, Debug, Default)]
pub struct GwPulse {
    pub time_s: f32,
    pub h_plus: f32,
    pub h_cross: f32,
    pub phase_rad: f32,
    pub freq_rad_s: f32,
    pub src_nx: f32,
    pub src_ny: f32,
}

/// Multi-threaded 2D damped wave equation with isotropic 9-point Laplacian,
/// Mur first-order absorbing boundaries, and advected chromatic wave tint.
#[derive(Clone, Debug)]
pub struct WaveFrontGrid {
    pub width: usize,
    pub height: usize,
    /// Wave height at time n, n-1, and n+1 scratch buffer.
    pub u_curr: Vec<f32>,
    pub u_prev: Vec<f32>,
    u_next: Vec<f32>,
    /// Chromatic wave-front energy channels (RGB) diffusing alongside wave crests.
    pub col_r: Vec<f32>,
    pub col_g: Vec<f32>,
    pub col_b: Vec<f32>,
    col_r_next: Vec<f32>,
    col_g_next: Vec<f32>,
    col_b_next: Vec<f32>,
    /// Wave propagation speed in grid cells per second.
    pub wave_speed_cells_s: f32,
    /// Exponential damping rate (1/s).
    pub damping: f32,
    pub sim_time_s: f32,
    pub peak_amplitude: f32,
}

impl WaveFrontGrid {
    pub fn new(width: usize, height: usize) -> Self {
        let w = width.clamp(32, 512);
        let h = height.clamp(24, 512);
        let len = w * h;
        Self {
            width: w,
            height: h,
            u_curr: vec![0.0; len],
            u_prev: vec![0.0; len],
            u_next: vec![0.0; len],
            col_r: vec![0.0; len],
            col_g: vec![0.0; len],
            col_b: vec![0.0; len],
            col_r_next: vec![0.0; len],
            col_g_next: vec![0.0; len],
            col_b_next: vec![0.0; len],
            wave_speed_cells_s: 88.0,
            damping: 0.72,
            sim_time_s: 0.0,
            peak_amplitude: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.u_curr.fill(0.0);
        self.u_prev.fill(0.0);
        self.u_next.fill(0.0);
        self.col_r.fill(0.0);
        self.col_g.fill(0.0);
        self.col_b.fill(0.0);
        self.peak_amplitude = 0.0;
    }

    /// Inject a smooth radial Gaussian/Mexican-hat shock wave crest at normalized `(nx, ny)`.
    pub fn inject_shock(
        &mut self,
        nx: f32,
        ny: f32,
        radius_cells: f32,
        amplitude: f32,
        rgb: [f32; 3],
    ) {
        if !nx.is_finite() || !ny.is_finite() || !amplitude.is_finite() {
            return;
        }
        let cx = nx * (self.width as f32 - 1.0);
        let cy = ny * (self.height as f32 - 1.0);
        let r = radius_cells.clamp(1.2, 22.0);
        let bound = (r * 2.4).ceil() as isize;
        let ix0 = (cx.round() as isize - bound).max(1) as usize;
        let ix1 = (cx.round() as isize + bound).min(self.width as isize - 2) as usize;
        let iy0 = (cy.round() as isize - bound).max(1) as usize;
        let iy1 = (cy.round() as isize + bound).min(self.height as isize - 2) as usize;
        let inv_2r2 = 1.0 / (2.0 * r * r);
        let amp = amplitude.clamp(-4.0, 4.0);
        for y in iy0..=iy1 {
            let dy = y as f32 - cy;
            let row = y * self.width;
            for x in ix0..=ix1 {
                let dx = x as f32 - cx;
                let d2 = dx * dx + dy * dy;
                let g = (-d2 * inv_2r2).exp();
                if g > 1e-3 {
                    let idx = row + x;
                    let delta = amp * g;
                    self.u_curr[idx] = (self.u_curr[idx] + delta).clamp(-4.5, 4.5);
                    // Inject slight outward initial velocity via u_prev offset so crest radiates cleanly
                    self.u_prev[idx] = (self.u_prev[idx] + delta * 0.65).clamp(-4.5, 4.5);
                    let w = amp.abs() * g;
                    self.col_r[idx] = (self.col_r[idx] + rgb[0] * w).min(3.0);
                    self.col_g[idx] = (self.col_g[idx] + rgb[1] * w).min(3.0);
                    self.col_b[idx] = (self.col_b[idx] + rgb[2] * w).min(3.0);
                }
            }
        }
    }

    /// Inject a crisp expanding annular wave front ring (ideal for Hawking EMP, Type Ia blast, or merger bounce).
    pub fn inject_ring_wave(
        &mut self,
        nx: f32,
        ny: f32,
        ring_radius_cells: f32,
        width_cells: f32,
        amplitude: f32,
        rgb: [f32; 3],
    ) {
        if !nx.is_finite() || !ny.is_finite() {
            return;
        }
        let cx = nx * (self.width as f32 - 1.0);
        let cy = ny * (self.height as f32 - 1.0);
        let rr = ring_radius_cells.clamp(2.0, 48.0);
        let rw = width_cells.clamp(1.0, 10.0);
        let bound = (rr + rw * 2.5).ceil() as isize;
        let ix0 = (cx.round() as isize - bound).max(1) as usize;
        let ix1 = (cx.round() as isize + bound).min(self.width as isize - 2) as usize;
        let iy0 = (cy.round() as isize - bound).max(1) as usize;
        let iy1 = (cy.round() as isize + bound).min(self.height as isize - 2) as usize;
        let inv_2w2 = 1.0 / (2.0 * rw * rw);
        let amp = amplitude.clamp(-4.0, 4.0);
        for y in iy0..=iy1 {
            let dy = y as f32 - cy;
            let row = y * self.width;
            for x in ix0..=ix1 {
                let dx = x as f32 - cx;
                let dist = (dx * dx + dy * dy).sqrt();
                let dr = dist - rr;
                let g = (-dr * dr * inv_2w2).exp();
                if g > 1e-3 {
                    let idx = row + x;
                    // Outward-traveling wave pulse (u_prev shifted slightly inward in radius)
                    let dr_in = (dist + 0.55) - rr;
                    let g_prev = (-dr_in * dr_in * inv_2w2).exp();
                    self.u_curr[idx] = (self.u_curr[idx] + amp * g).clamp(-4.5, 4.5);
                    self.u_prev[idx] = (self.u_prev[idx] + amp * g_prev * 0.85).clamp(-4.5, 4.5);
                    let w = amp.abs() * g;
                    self.col_r[idx] = (self.col_r[idx] + rgb[0] * w).min(3.0);
                    self.col_g[idx] = (self.col_g[idx] + rgb[1] * w).min(3.0);
                    self.col_b[idx] = (self.col_b[idx] + rgb[2] * w).min(3.0);
                }
            }
        }
    }

    /// Advance the 2D damped wave equation in parallel across `threads` worker stripes.
    /// Automatically sub-steps to strictly satisfy the isotropic 9-point CFL condition (`lambda <= 0.62`).
    pub fn step_parallel(&mut self, dt_s: f32, threads: usize) {
        let dt_total = dt_s.clamp(0.0, 0.05);
        if dt_total <= 0.0 {
            return;
        }
        let max_cfl_dt = 0.60 / self.wave_speed_cells_s.max(1.0);
        let substeps = ((dt_total / max_cfl_dt).ceil() as usize).clamp(1, 8);
        let dt = dt_total / substeps as f32;
        let threads = threads.max(1);

        for _ in 0..substeps {
            self.step_single_cfl(dt, threads);
            self.sim_time_s += dt;
        }
    }

    fn step_single_cfl(&mut self, dt: f32, threads: usize) {
        let w = self.width;
        let h = self.height;
        let c_dt = (self.wave_speed_cells_s * dt).min(0.64);
        let lam2 = c_dt * c_dt;
        let damp_half = 0.5 * self.damping * dt;
        let inv_denom = 1.0 / (1.0 + damp_half);
        let prev_coef = 1.0 - damp_half;
        let col_decay = (1.0 - self.damping * 0.92 * dt).clamp(0.85, 0.999);
        let col_diff = (0.20 * lam2).min(0.18);

        let u_curr = &self.u_curr;
        let u_prev = &self.u_prev;
        let col_r = &self.col_r;
        let col_g = &self.col_g;
        let col_b = &self.col_b;

        let u_next = &mut self.u_next;
        let col_r_next = &mut self.col_r_next;
        let col_g_next = &mut self.col_g_next;
        let col_b_next = &mut self.col_b_next;

        // Interior rows 1..(h-1) split into disjoint horizontal stripes on the persistent worker pool.
        // Scale worker count to grid area (~16k cells/worker minimum) to avoid tiny-substep barrier overhead.
        let inner_rows = h - 2;
        let max_useful = ((inner_rows * w) / 16_384).max(1);
        let workers = threads.min(max_useful).min(inner_rows.max(1));
        let start_idx = w;
        let end_idx = (h - 1) * w;

        let stripe_peaks = global_pool().par_chunks_4_mut(
            workers,
            &mut u_next[start_idx..end_idx],
            &mut col_r_next[start_idx..end_idx],
            &mut col_g_next[start_idx..end_idx],
            &mut col_b_next[start_idx..end_idx],
            w,
            |_, start_elem, un_slice, cr_slice, cg_slice, cb_slice| {
                let y_start = 1 + start_elem / w;
                let n_rows = un_slice.len() / w;
                let mut local_peak = 0.0_f32;
                for local_y in 0..n_rows {
                    let y = y_start + local_y;
                    let row = y * w;
                    let row_up = (y - 1) * w;
                    let row_dn = (y + 1) * w;
                    let dst_row = local_y * w;
                    for x in 1..(w - 1) {
                        let i = row + x;
                        let uc = u_curr[i];
                        // Patra & Karttunen isotropic 9-point Laplacian:
                        // eliminates diamond grid anisotropy for razor-round shock wave fronts!
                        let card = u_curr[i - 1]
                            + u_curr[i + 1]
                            + u_curr[row_up + x]
                            + u_curr[row_dn + x];
                        let diag = u_curr[row_up + x - 1]
                            + u_curr[row_up + x + 1]
                            + u_curr[row_dn + x - 1]
                            + u_curr[row_dn + x + 1];
                        let lap = (4.0 * card + diag - 20.0 * uc) * (1.0 / 6.0);
                        let next_u = ((2.0 * uc - prev_coef * u_prev[i] + lam2 * lap) * inv_denom)
                            .clamp(-4.5, 4.5);
                        un_slice[dst_row + x] = next_u;
                        local_peak = local_peak.max(next_u.abs());

                        // Chromatic energy spreads smoothly along the wave fronts
                        let rc = col_r[i];
                        let gc = col_g[i];
                        let bc = col_b[i];
                        let lap_r = col_r[i - 1]
                            + col_r[i + 1]
                            + col_r[row_up + x]
                            + col_r[row_dn + x]
                            - 4.0 * rc;
                        let lap_g = col_g[i - 1]
                            + col_g[i + 1]
                            + col_g[row_up + x]
                            + col_g[row_dn + x]
                            - 4.0 * gc;
                        let lap_b = col_b[i - 1]
                            + col_b[i + 1]
                            + col_b[row_up + x]
                            + col_b[row_dn + x]
                            - 4.0 * bc;
                        cr_slice[dst_row + x] = ((rc + col_diff * lap_r) * col_decay).max(0.0);
                        cg_slice[dst_row + x] = ((gc + col_diff * lap_g) * col_decay).max(0.0);
                        cb_slice[dst_row + x] = ((bc + col_diff * lap_b) * col_decay).max(0.0);
                    }
                }
                local_peak
            },
        );

        // Mur 1st-order absorbing boundary conditions (outgoing wave fronts exit cleanly without wall bounce!)
        let mur = (c_dt - 1.0) / (c_dt + 1.0);
        for x in 1..(w - 1) {
            u_next[x] = (u_curr[w + x] + mur * (u_next[w + x] - u_curr[x])) * 0.94;
            let bot = (h - 1) * w + x;
            let bot_in = (h - 2) * w + x;
            u_next[bot] = (u_curr[bot_in] + mur * (u_next[bot_in] - u_curr[bot])) * 0.94;
            col_r_next[x] = col_r_next[w + x] * 0.85;
            col_g_next[x] = col_g_next[w + x] * 0.85;
            col_b_next[x] = col_b_next[w + x] * 0.85;
            col_r_next[bot] = col_r_next[bot_in] * 0.85;
            col_g_next[bot] = col_g_next[bot_in] * 0.85;
            col_b_next[bot] = col_b_next[bot_in] * 0.85;
        }
        for y in 0..h {
            let l = y * w;
            let r = y * w + (w - 1);
            u_next[l] = (u_curr[l + 1] + mur * (u_next[l + 1] - u_curr[l])) * 0.94;
            u_next[r] = (u_curr[r - 1] + mur * (u_next[r - 1] - u_curr[r])) * 0.94;
            col_r_next[l] = col_r_next[l + 1] * 0.85;
            col_g_next[l] = col_g_next[l + 1] * 0.85;
            col_b_next[l] = col_b_next[l + 1] * 0.85;
            col_r_next[r] = col_r_next[r - 1] * 0.85;
            col_g_next[r] = col_g_next[r - 1] * 0.85;
            col_b_next[r] = col_b_next[r - 1] * 0.85;
        }

        // Rotate buffers (zero allocation!)
        std::mem::swap(&mut self.u_prev, &mut self.u_curr);
        std::mem::swap(&mut self.u_curr, &mut self.u_next);
        std::mem::swap(&mut self.col_r, &mut self.col_r_next);
        std::mem::swap(&mut self.col_g, &mut self.col_g_next);
        std::mem::swap(&mut self.col_b, &mut self.col_b_next);
        self.peak_amplitude = stripe_peaks.into_iter().fold(0.0_f32, f32::max);
    }

    /// Sample wave height and spatial gradient `(du/dx, du/dy, u)` at normalized `(nx, ny)`
    /// for particle wavefront-advection physics and specular surface normals.
    #[inline]
    pub fn sample_gradient(&self, nx: f32, ny: f32) -> (f32, f32, f32) {
        let fx = (nx * (self.width as f32 - 1.0)).clamp(1.0, self.width as f32 - 2.0);
        let fy = (ny * (self.height as f32 - 1.0)).clamp(1.0, self.height as f32 - 2.0);
        let x = fx.round() as usize;
        let y = fy.round() as usize;
        let i = y * self.width + x;
        let du_dx = 0.5 * (self.u_curr[i + 1] - self.u_curr[i - 1]);
        let du_dy = 0.5 * (self.u_curr[i + self.width] - self.u_curr[i - self.width]);
        (du_dx, du_dy, self.u_curr[i])
    }

    /// Total discrete wave energy `E = 0.5 * sum((du/dt)^2 + c^2 |grad u|^2)` (monotone under damping).
    pub fn total_wave_energy(&self, dt: f32) -> f64 {
        let w = self.width;
        let h = self.height;
        let inv_dt = 1.0 / dt.max(1e-5) as f64;
        let c2 = (self.wave_speed_cells_s as f64).powi(2);
        let mut e = 0.0_f64;
        for y in 1..(h - 1) {
            let row = y * w;
            for x in 1..(w - 1) {
                let i = row + x;
                let ut = (self.u_curr[i] - self.u_prev[i]) as f64 * inv_dt;
                let ux = 0.5 * (self.u_curr[i + 1] - self.u_curr[i - 1]) as f64;
                let uy = 0.5 * (self.u_curr[i + w] - self.u_curr[i - w]) as f64;
                e += 0.5 * (ut * ut + c2 * (ux * ux + uy * uy));
            }
        }
        e
    }
}

/// Retarded quadrupolar gravitational-wave + Kerr curvature metric evaluator.
#[derive(Clone, Debug)]
pub struct SpacetimeRippleField {
    pub wells: Vec<GravityWell>,
    /// Ring buffer of recent GW source states for finite-speed retarded propagation!
    pub pulses: Vec<GwPulse>,
    pub time_s: f32,
    /// Visual propagation speed of spacetime ripples across normalized viewport height per second.
    pub c_wave_norm_s: f32,
    /// Global ripple visual amplitude multiplier.
    pub strain_gain: f32,
    pub aspect: f32,
}

impl Default for SpacetimeRippleField {
    fn default() -> Self {
        Self::new(16.0 / 9.0)
    }
}

impl SpacetimeRippleField {
    pub fn new(aspect: f32) -> Self {
        Self {
            wells: Vec::with_capacity(8),
            pulses: Vec::with_capacity(256),
            time_s: 0.0,
            c_wave_norm_s: 0.42,
            strain_gain: 1.0,
            aspect: aspect.max(0.5),
        }
    }

    pub fn clear(&mut self) {
        self.wells.clear();
        self.pulses.clear();
        self.time_s = 0.0;
    }

    /// Record a live gravitational-wave source sample (`h_plus`, `h_cross` normalized to `[-1, 1]`).
    pub fn push_gw_state(
        &mut self,
        dt_s: f32,
        src_nx: f32,
        src_ny: f32,
        h_plus_norm: f32,
        h_cross_norm: f32,
        freq_rad_s: f32,
    ) {
        self.time_s += dt_s.clamp(0.0, 0.05);
        let prev_phase = self.pulses.last().map(|p| p.phase_rad).unwrap_or(0.0);
        let phase_rad = (prev_phase + freq_rad_s * dt_s.clamp(0.0, 0.05)) % (TAU * 64.0);
        if self.pulses.len() >= 240 {
            self.pulses.remove(0);
        }
        self.pulses.push(GwPulse {
            time_s: self.time_s,
            h_plus: h_plus_norm.clamp(-1.5, 1.5),
            h_cross: h_cross_norm.clamp(-1.5, 1.5),
            phase_rad,
            freq_rad_s: freq_rad_s.clamp(0.5, 40.0),
            src_nx,
            src_ny,
        });
    }

    /// Sample retarded GW source state at `t_ret <= self.time_s` via O(log N) binary search.
    #[inline]
    fn sample_retarded(&self, t_ret: f32) -> Option<GwPulse> {
        if self.pulses.is_empty() {
            return None;
        }
        if t_ret <= self.pulses[0].time_s {
            return Some(self.pulses[0]);
        }
        let last = self.pulses.len() - 1;
        if t_ret >= self.pulses[last].time_s {
            return Some(self.pulses[last]);
        }
        let idx = self.pulses.partition_point(|p| p.time_s < t_ret).clamp(1, last);
        let a = self.pulses[idx - 1];
        let b = self.pulses[idx];
        let dt = (b.time_s - a.time_s).max(1e-6);
        let f = ((t_ret - a.time_s) / dt).clamp(0.0, 1.0);
        Some(GwPulse {
            time_s: t_ret,
            h_plus: a.h_plus + (b.h_plus - a.h_plus) * f,
            h_cross: a.h_cross + (b.h_cross - a.h_cross) * f,
            phase_rad: a.phase_rad + (b.phase_rad - a.phase_rad) * f,
            freq_rad_s: a.freq_rad_s + (b.freq_rad_s - a.freq_rad_s) * f,
            src_nx: a.src_nx + (b.src_nx - a.src_nx) * f,
            src_ny: a.src_ny + (b.src_ny - a.src_ny) * f,
        })
    }

    /// Evaluate spacetime metric at normalized `(nx, ny)`:
    /// Returns `(disp_nx, disp_ny, h_plus_local, h_cross_local, curvature_glow)`.
    ///
    /// - Gravitational wells apply a strictly monotone diffeomorphic radial funnel
    ///   (`r_new = r * (1 - A / (1 + (r/s)^2))`, `A <= 0.38`) composed with a smooth
    ///   bounded Kerr Lense-Thirring azimuthal twist (`|delta_theta| <= 0.44 rad`),
    ///   guaranteeing Jacobian det > 0 so warped coordinate lines never fold or cross!
    /// - Retarded quadrupolar gravitational waves apply exact transverse-traceless (`+`/`x`)
    ///   metric strain propagating outward at speed `c_wave_norm_s`, computed via algebraic
    ///   double-angle identities (zero `atan2` overhead).
    #[inline]
    pub fn evaluate_metric(&self, nx: f32, ny: f32) -> (f32, f32, f32, f32, f32) {
        let mut disp_x = 0.0_f32;
        let mut disp_y = 0.0_f32;
        let mut curv_glow = 0.0_f32;
        let inv_aspect = 1.0 / self.aspect;

        // 1. Diffeomorphic GR funnel + smooth Kerr Lense-Thirring rotational frame drag
        for w in &self.wells {
            let dx = (nx - w.nx) * self.aspect;
            let dy = ny - w.ny;
            let r2 = dx * dx + dy * dy;
            let scale = (w.core_r * 2.5).max(0.065);
            let weight = 1.0 / (1.0 + r2 / (scale * scale));

            // Strictly monotone radial contraction (pull_frac <= 0.36 < 1.0 -> zero inversion!)
            let pull_frac = (w.strength * 6.0).min(0.36) * weight;
            let r_scale = 1.0 - pull_frac;
            // Smooth bounded Kerr Lense-Thirring azimuthal frame-drag angle
            let twist = w.spin * (w.strength * 7.2).min(0.42) * weight;
            let (st, ct) = twist.sin_cos();

            let wx = (dx * ct - dy * st) * r_scale;
            let wy = (dx * st + dy * ct) * r_scale;
            disp_x += (wx - dx) * inv_aspect;
            disp_y += wy - dy;

            // Einstein photon-ring caustic ridge right around r ~ 1.48 * core_r
            let r = r2.sqrt();
            let ring_d = (r - w.core_r * 1.48) / (w.core_r * 0.36).max(0.008);
            if ring_d.abs() < 3.0 {
                let einstein = (-ring_d * ring_d).exp() * (w.strength * 13.0).min(1.1);
                curv_glow += einstein;
            }
        }

        // 2. Retarded quadrupolar gravitational waves (m = 2 spiral wavefronts, zero atan2!)
        let mut hp_loc = 0.0_f32;
        let mut hx_loc = 0.0_f32;
        if let Some(latest) = self.pulses.last() {
            let dx = (nx - latest.src_nx) * self.aspect;
            let dy = ny - latest.src_ny;
            let r2 = dx * dx + dy * dy;
            if r2 > 1e-8 {
                let r = r2.sqrt();
                let delay = r / self.c_wave_norm_s.max(0.05);
                let t_ret = self.time_s - delay;
                if let Some(p) = self.sample_retarded(t_ret) {
                    let inv_r2 = 1.0 / r2;
                    // Exact algebraic m = 2 harmonics: cos(2*phi) = (dx^2 - dy^2)/r^2, sin(2*phi) = 2*dx*dy/r^2
                    let cos2p = (dx * dx - dy * dy) * inv_r2;
                    let sin2p = (2.0 * dx * dy) * inv_r2;
                    let alpha = p.phase_rad + r * (p.freq_rad_s / self.c_wave_norm_s) * 0.28;
                    let (sa, ca) = alpha.sin_cos();
                    let c2 = cos2p * ca + sin2p * sa;
                    let s2 = sin2p * ca - cos2p * sa;

                    let amp_src = (p.h_plus * p.h_plus + p.h_cross * p.h_cross).sqrt().max(0.08);
                    let near_env = (r / 0.085).clamp(0.0, 1.0);
                    let far_env = 1.0 / (r + 0.14).sqrt();
                    let base_h = amp_src * near_env * far_env * self.strain_gain;
                    hp_loc = base_h * c2;
                    hx_loc = base_h * s2;

                    // Exact transverse-traceless geodesic deviation:
                    // dx = 0.5 * (h_+ * rx + h_x * ry), dy = 0.5 * (h_x * rx - h_+ * ry)
                    let strain_scale = 0.015;
                    let rx = dx.clamp(-0.60, 0.60);
                    let ry = dy.clamp(-0.60, 0.60);
                    let gwx = 0.5 * (hp_loc * rx + hx_loc * ry) * strain_scale;
                    let gwy = 0.5 * (hx_loc * rx - hp_loc * ry) * strain_scale;
                    disp_x += gwx * inv_aspect;
                    disp_y += gwy;

                    // Iridescent caustic shimmer on wave crests (where |h_+| peaks!)
                    let c2_2 = c2 * c2;
                    let crest = c2_2 * c2_2 * c2_2 * base_h * 0.65;
                    curv_glow += crest;
                }
            }
        }

        (disp_x, disp_y, hp_loc, hx_loc, curv_glow.min(2.0))
    }

    /// Lightweight per-pixel caustic & strain evaluator for the volumetric lighting pass
    /// (skips Kerr coordinate displacement math when only `h_+`, `h_x`, and `curv_glow` are needed).
    #[inline]
    pub fn evaluate_strain_and_glow(&self, nx: f32, ny: f32) -> (f32, f32, f32) {
        let mut curv_glow = 0.0_f32;
        for w in &self.wells {
            let dx = (nx - w.nx) * self.aspect;
            let dy = ny - w.ny;
            let r2 = dx * dx + dy * dy;
            let outer = w.core_r * 2.8;
            if r2 < outer * outer {
                let r = r2.sqrt();
                let ring_d = (r - w.core_r * 1.48) / (w.core_r * 0.36).max(0.008);
                if ring_d.abs() < 3.0 {
                    curv_glow += (-ring_d * ring_d).exp() * (w.strength * 13.0).min(1.1);
                }
            }
        }
        let mut hp_loc = 0.0_f32;
        let mut hx_loc = 0.0_f32;
        if let Some(latest) = self.pulses.last() {
            let dx = (nx - latest.src_nx) * self.aspect;
            let dy = ny - latest.src_ny;
            let r2 = dx * dx + dy * dy;
            if r2 > 1e-8 {
                let r = r2.sqrt();
                let delay = r / self.c_wave_norm_s.max(0.05);
                if let Some(p) = self.sample_retarded(self.time_s - delay) {
                    let inv_r2 = 1.0 / r2;
                    let cos2p = (dx * dx - dy * dy) * inv_r2;
                    let sin2p = (2.0 * dx * dy) * inv_r2;
                    let alpha = p.phase_rad + r * (p.freq_rad_s / self.c_wave_norm_s) * 0.28;
                    let (sa, ca) = alpha.sin_cos();
                    let c2 = cos2p * ca + sin2p * sa;
                    let s2 = sin2p * ca - cos2p * sa;
                    let amp_src = (p.h_plus * p.h_plus + p.h_cross * p.h_cross).sqrt().max(0.08);
                    let near_env = (r / 0.085).clamp(0.0, 1.0);
                    let far_env = 1.0 / (r + 0.14).sqrt();
                    let base_h = amp_src * near_env * far_env * self.strain_gain;
                    hp_loc = base_h * c2;
                    hx_loc = base_h * s2;
                    let c2_2 = c2 * c2;
                    curv_glow += c2_2 * c2_2 * c2_2 * base_h * 0.65;
                }
            }
        }
        (hp_loc, hx_loc, curv_glow.min(2.0))
    }

    /// Compute the full displaced spacetime geodesic grid in parallel on the persistent worker pool.
    /// Each vertex stores `(screen_nx, screen_ny, strain_intensity, phase_hue)`.
    pub fn evaluate_geodesic_lattice_parallel(
        &self,
        cols: usize,
        rows: usize,
        threads: usize,
    ) -> Vec<[f32; 4]> {
        let total = cols * rows;
        let mut out = vec![[0.0_f32; 4]; total];
        let max_useful = (total / 2_048).max(1);
        let workers = threads.max(1).min(max_useful).min(rows.max(1));
        let inv_cols = 1.0 / (cols - 1).max(1) as f32;
        let inv_rows = 1.0 / (rows - 1).max(1) as f32;

        global_pool().par_chunks_mut(workers, &mut out, cols, |_, elem_start, slice| {
            let r0 = elem_start / cols;
            let n_rows = slice.len() / cols;
            for lr in 0..n_rows {
                let r = r0 + lr;
                let ny = r as f32 * inv_rows;
                let base = lr * cols;
                for c in 0..cols {
                    let nx = c as f32 * inv_cols;
                    let (dx, dy, hp, hx, glow) = self.evaluate_metric(nx, ny);
                    let strain = (hp * hp + hx * hx).sqrt();
                    let hue = (hx.atan2(hp) / PI + 1.0) * 0.5;
                    slice[base + c] = [nx + dx, ny + dy, (strain + glow * 0.55).min(2.0), hue];
                }
            }
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_pde_is_bitwise_deterministic_across_thread_counts() {
        let mut g1 = WaveFrontGrid::new(96, 64);
        let mut g8 = WaveFrontGrid::new(96, 64);
        for g in [&mut g1, &mut g8] {
            g.inject_shock(0.35, 0.50, 3.0, 2.2, [0.2, 0.9, 1.0]);
            g.inject_ring_wave(0.65, 0.45, 7.0, 2.0, 1.8, [1.0, 0.3, 0.7]);
        }
        for _ in 0..30 {
            g1.step_parallel(0.016, 1);
            g8.step_parallel(0.016, 8);
        }
        assert_eq!(g1.u_curr, g8.u_curr, "multi-threaded wave PDE must match 1-thread bitwise");
        assert_eq!(g1.col_r, g8.col_r);
        assert!(g1.peak_amplitude > 0.01 && g1.peak_amplitude.is_finite());
    }

    #[test]
    fn wave_pde_is_isotropic_damped_and_superposes_linearly() {
        // 1. Isotropic circular symmetry check (axial vs diagonal radius match)
        let mut g = WaveFrontGrid::new(101, 101);
        g.damping = 0.05;
        g.inject_shock(0.5, 0.5, 2.5, 2.0, [1.0, 1.0, 1.0]);
        for _ in 0..24 {
            g.step_parallel(0.012, 4);
        }
        let u_east = g.u_curr[50 * 101 + 64];
        let u_north = g.u_curr[36 * 101 + 50];
        let u_diag = g.u_curr[40 * 101 + 60]; // distance sqrt(10^2+10^2) = 14.14 ~ 14 cells!
        assert!((u_east - u_north).abs() < 1e-5, "axial symmetry broken");
        assert!(
            (u_east - u_diag).abs() < 0.12 * u_east.abs().max(0.1),
            "9-point isotropic Laplacian should keep wave fronts circular: east={u_east}, diag={u_diag}"
        );

        // 2. Energy decays monotonically under positive damping + absorbing walls
        let e0 = g.total_wave_energy(0.012);
        for _ in 0..40 {
            g.step_parallel(0.012, 4);
        }
        let e1 = g.total_wave_energy(0.012);
        assert!(e1 < e0, "damped wave energy must decrease: e0={e0}, e1={e1}");

        // 3. Linear superposition: u(A+B) == u(A) + u(B) (within clamping bounds)
        let mut ga = WaveFrontGrid::new(64, 48);
        let mut gb = WaveFrontGrid::new(64, 48);
        let mut gab = WaveFrontGrid::new(64, 48);
        ga.inject_shock(0.3, 0.5, 2.5, 0.8, [1.0, 0.0, 0.0]);
        gb.inject_shock(0.7, 0.5, 2.5, 0.8, [0.0, 0.0, 1.0]);
        gab.inject_shock(0.3, 0.5, 2.5, 0.8, [1.0, 0.0, 0.0]);
        gab.inject_shock(0.7, 0.5, 2.5, 0.8, [0.0, 0.0, 1.0]);
        for _ in 0..20 {
            ga.step_parallel(0.012, 2);
            gb.step_parallel(0.012, 2);
            gab.step_parallel(0.012, 4);
        }
        let max_diff = ga
            .u_curr
            .iter()
            .zip(&gb.u_curr)
            .zip(&gab.u_curr)
            .map(|((a, b), ab)| (a + b - ab).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_diff < 1e-4, "wave superposition residual = {max_diff}");
    }

    #[test]
    fn spacetime_metric_propagates_retarded_ripples_and_matches_across_threads() {
        let mut st = SpacetimeRippleField::new(16.0 / 9.0);
        st.wells.push(GravityWell {
            nx: 0.5,
            ny: 0.5,
            strength: 0.04,
            spin: 0.85,
            core_r: 0.045,
        });
        for i in 0..45 {
            let ph = i as f32 * 0.25;
            st.push_gw_state(0.016, 0.5, 0.5, ph.cos(), ph.sin(), 14.0);
        }
        let lat1 = st.evaluate_geodesic_lattice_parallel(32, 20, 1);
        let lat8 = st.evaluate_geodesic_lattice_parallel(32, 20, 8);
        assert_eq!(lat1, lat8, "spacetime geodesic lattice must match 1-thread bitwise");
        // Verify non-zero gravitational displacement & strain
        let max_strain = lat1.iter().map(|v| v[2]).fold(0.0_f32, f32::max);
        assert!(max_strain > 0.1 && max_strain.is_finite());

        // Verify diffeomorphic guarantee: every single cell quad retains strictly positive orientation
        // (zero folding or crossing lines even right next to a rapidly spinning Kerr black hole!)
        let cols = 32usize;
        let rows = 20usize;
        for r in 0..(rows - 1) {
            for c in 0..(cols - 1) {
                let p00 = lat1[r * cols + c];
                let p10 = lat1[r * cols + c + 1];
                let p01 = lat1[(r + 1) * cols + c];
                let cross = (p10[0] - p00[0]) * (p01[1] - p00[1])
                    - (p10[1] - p00[1]) * (p01[0] - p00[0]);
                assert!(
                    cross > 0.0,
                    "geodesic quad ({c},{r}) folded! cross={cross}, p00={p00:?}, p10={p10:?}, p01={p01:?}"
                );
            }
        }
    }
}
