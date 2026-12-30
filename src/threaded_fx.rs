//! Multi-threaded dynamic lighting field, normal-mapped wave-front specular caustics,
//! warped spacetime geodesic lattice, and high-count lit gravitational particle engine.
//!
//! Architecture:
//! - `ThreadedFxCore` is 100% headless pure Rust running on `worker_pool::global_pool()`
//!   (persistent zero-crate worker pool, microsecond wake latency, bitwise-identical 1-vs-N).
//! - `ThreadedFxRenderer` wraps `ThreadedFxCore` with zero-allocation GPU texture streaming
//!   and chunked additive GLSL mesh batching for Macroquad.

use crate::wave_field::{GravityWell, SpacetimeRippleField, WaveFrontGrid};
use crate::worker_pool::global_pool;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
struct StageClock(std::time::Instant);

#[cfg(not(target_arch = "wasm32"))]
impl StageClock {
    fn now() -> Self {
        Self(std::time::Instant::now())
    }
    fn elapsed_ms(self) -> f32 {
        self.0.elapsed().as_secs_f32() * 1000.0
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
struct StageClock(f64);

#[cfg(target_arch = "wasm32")]
impl StageClock {
    fn now() -> Self {
        Self(macroquad::miniquad::date::now())
    }
    fn elapsed_ms(self) -> f32 {
        ((macroquad::miniquad::date::now() - self.0) * 1000.0) as f32
    }
}

pub const MAX_DYNAMIC_LIGHTS: usize = 64;
pub const MAX_LIT_PARTICLES: usize = 8_192;
pub const GEODESIC_COLS: usize = 52;
pub const GEODESIC_ROWS: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightingMode {
    Full,
    Subtle,
    Off,
}

impl LightingMode {
    pub fn next(self) -> Self {
        match self {
            Self::Full => Self::Subtle,
            Self::Subtle => Self::Off,
            Self::Off => Self::Full,
        }
    }

    pub fn gain(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Subtle => 0.45,
            Self::Off => 0.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "FULL",
            Self::Subtle => "SUBTLE",
            Self::Off => "OFF",
        }
    }
}

/// Real-time dynamic 2D/projected point light illuminating wave fronts, nebula dust, and particles.
#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    /// Normalized viewport position in [0, 1] x [0, 1].
    pub nx: f32,
    pub ny: f32,
    /// Characteristic falloff radius in normalized screen height units.
    pub radius: f32,
    /// Luminous intensity (typical 0.25 .. 2.5).
    pub intensity: f32,
    /// Linear RGB color.
    pub color: [f32; 3],
}

/// Dynamically lit particle pushed by gravity wells, Kerr swirl, and passing wave fronts.
#[derive(Clone, Copy, Debug)]
pub struct LitParticle {
    pub nx: f32,
    pub ny: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub max_age: f32,
    pub size_px: f32,
    pub base_rgb: [f32; 3],
    pub lit_rgb: [f32; 3],
    pub alpha: f32,
    pub drag: f32,
    pub wave_coupling: f32,
    pub gravity_coupling: f32,
}

/// Per-frame multi-threaded timing and field diagnostics.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThreadedFxStats {
    pub worker_threads: usize,
    pub wave_ms: f32,
    pub light_ms: f32,
    pub particle_ms: f32,
    pub lattice_ms: f32,
    pub total_ms: f32,
    pub active_lights: usize,
    pub active_particles: usize,
    pub peak_wave_amp: f32,
    pub peak_strain: f32,
}

#[derive(Clone, Copy)]
struct FastRng(u64);
impl FastRng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

/// Default worker thread count tuned for P-core throughput and minimal sync jitter.
pub fn default_worker_threads() -> usize {
    #[cfg(target_arch = "wasm32")]
    {
        1
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 8)
    }
}

/// Headless multi-threaded FX simulation core (wave PDE + spacetime ripples + dynamic lighting + lit particles).
pub struct ThreadedFxCore {
    pub worker_threads: usize,
    pub waves: WaveFrontGrid,
    pub spacetime: SpacetimeRippleField,
    pub lights: Vec<PointLight>,
    pub particles: Vec<LitParticle>,
    /// Output RGBA buffer for `waves.width x waves.height` volumetric light + wave specular + caustic field.
    pub rgba_buf: Vec<u8>,
    /// Displaced spacetime geodesic lattice `[nx, ny, strain_intensity, phase_hue]`.
    pub geodesic_lattice: Vec<[f32; 4]>,
    pub lighting_mode: LightingMode,
    pub show_spacetime_grid: bool,
    pub stats: ThreadedFxStats,
    pub time_s: f32,
    rng: FastRng,
}

impl ThreadedFxCore {
    pub fn new(grid_w: usize, grid_h: usize, aspect: f32) -> Self {
        let waves = WaveFrontGrid::new(grid_w, grid_h);
        let len = waves.width * waves.height * 4;
        let threads = default_worker_threads();
        Self {
            worker_threads: threads,
            waves,
            spacetime: SpacetimeRippleField::new(aspect),
            lights: Vec::with_capacity(MAX_DYNAMIC_LIGHTS),
            particles: Vec::with_capacity(2048),
            rgba_buf: vec![0u8; len],
            geodesic_lattice: vec![[0.0; 4]; GEODESIC_COLS * GEODESIC_ROWS],
            lighting_mode: LightingMode::Full,
            show_spacetime_grid: true,
            stats: ThreadedFxStats {
                worker_threads: threads,
                ..Default::default()
            },
            time_s: 0.0,
            rng: FastRng::new(0x743E_ADED_F00D),
        }
    }

    pub fn set_thread_count(&mut self, threads: usize) {
        self.worker_threads = threads.clamp(1, 32);
        self.stats.worker_threads = self.worker_threads;
    }

    pub fn clear_all(&mut self) {
        self.waves.clear();
        self.spacetime.clear();
        self.lights.clear();
        self.particles.clear();
        self.rgba_buf.fill(0);
    }

    pub fn clear_frame_sources(&mut self) {
        self.lights.clear();
        self.spacetime.wells.clear();
    }

    pub fn add_light(&mut self, light: PointLight) {
        if self.lights.len() < MAX_DYNAMIC_LIGHTS
            && light.nx.is_finite()
            && light.ny.is_finite()
            && light.intensity > 0.0
        {
            self.lights.push(light);
        }
    }

    pub fn add_gravity_well(&mut self, well: GravityWell) {
        if self.spacetime.wells.len() < 8 && well.nx.is_finite() && well.ny.is_finite() {
            self.spacetime.wells.push(well);
        }
    }

    /// Spawn a burst of dynamically lit particles that respond to gravity wells, Kerr swirl & shock waves.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_lit_burst(
        &mut self,
        nx: f32,
        ny: f32,
        base_vx: f32,
        base_vy: f32,
        count: usize,
        speed_lo: f32,
        speed_hi: f32,
        rgb: [f32; 3],
        size_px: f32,
        max_age: f32,
        wave_coupling: f32,
        gravity_coupling: f32,
    ) {
        let aspect = self.spacetime.aspect.max(0.5);
        for _ in 0..count {
            if self.particles.len() >= MAX_LIT_PARTICLES {
                break;
            }
            let ang = self.rng.range(0.0, std::f32::consts::TAU);
            let spd = self.rng.range(speed_lo, speed_hi);
            let jitter = self.rng.range(0.85, 1.15);
            let c = [
                (rgb[0] * jitter).clamp(0.0, 1.0),
                (rgb[1] * jitter).clamp(0.0, 1.0),
                (rgb[2] * jitter).clamp(0.0, 1.0),
            ];
            self.particles.push(LitParticle {
                nx: nx + self.rng.range(-0.004, 0.004),
                ny: ny + self.rng.range(-0.004, 0.004),
                vx: base_vx + ang.cos() * spd / aspect,
                vy: base_vy + ang.sin() * spd,
                age: 0.0,
                max_age: max_age * self.rng.range(0.55, 1.25),
                size_px: size_px * self.rng.range(0.65, 1.35),
                base_rgb: c,
                lit_rgb: c,
                alpha: self.rng.range(0.65, 1.0),
                drag: 0.988,
                wave_coupling,
                gravity_coupling,
            });
        }
    }

    /// Spawn orbital corona / accretion sparks around a compact object or black hole.
    pub fn spawn_orbital_sparks(
        &mut self,
        cx: f32,
        cy: f32,
        r_lo: f32,
        r_hi: f32,
        tangential_speed: f32,
        count: usize,
        rgb: [f32; 3],
    ) {
        let aspect = self.spacetime.aspect.max(0.5);
        for _ in 0..count {
            if self.particles.len() >= MAX_LIT_PARTICLES {
                break;
            }
            let ang = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(r_lo, r_hi);
            let nx = cx + ang.cos() * r / aspect;
            let ny = cy + ang.sin() * r;
            let spd = tangential_speed / (r.sqrt().max(0.18));
            let vx = (-ang.sin() * spd) / aspect;
            let vy = ang.cos() * spd;
            self.particles.push(LitParticle {
                nx,
                ny,
                vx,
                vy,
                age: 0.0,
                max_age: self.rng.range(1.4, 3.2),
                size_px: self.rng.range(2.2, 5.2),
                base_rgb: rgb,
                lit_rgb: rgb,
                alpha: self.rng.range(0.55, 0.95),
                drag: 0.996,
                wave_coupling: 0.16,
                gravity_coupling: 1.0,
            });
        }
    }

    /// Execute all 4 multi-threaded stages in deterministic parallel chunks:
    /// 1. 2D isotropic wave-equation PDE
    /// 2. Volumetric multi-light + normal-mapped wave specular + spacetime caustic RGBA rasterizer
    /// 3. Gravity/Kerr/wavefront-coupled lit particle simulation & lighting accumulation
    /// 4. Warped spacetime geodesic coordinate lattice
    pub fn step_and_shade(&mut self, dt_s: f32) {
        let t_all = StageClock::now();
        let dt = dt_s.clamp(0.0, 0.05);
        self.time_s += dt;
        let threads = self.worker_threads.max(1);

        // Stage 1: Multi-threaded 2D wave-front PDE
        let t_wave = StageClock::now();
        self.waves.step_parallel(dt, threads);
        let wave_ms = t_wave.elapsed_ms();

        // Stage 2: Multi-threaded volumetric lighting + wave-front speculars + spacetime caustics
        let t_light = StageClock::now();
        self.shade_field_parallel(threads);
        let light_ms = t_light.elapsed_ms();

        // Stage 3: Multi-threaded lit particle advection & per-particle dynamic lighting
        let t_part = StageClock::now();
        self.step_particles_parallel(dt, threads);
        let particle_ms = t_part.elapsed_ms();

        // Stage 4: Multi-threaded spacetime geodesic lattice displacement
        let t_lat = StageClock::now();
        let mut peak_strain = 0.0_f32;
        if self.show_spacetime_grid {
            self.geodesic_lattice = self
                .spacetime
                .evaluate_geodesic_lattice_parallel(GEODESIC_COLS, GEODESIC_ROWS, threads);
            for v in &self.geodesic_lattice {
                peak_strain = peak_strain.max(v[2]);
            }
        }
        let lattice_ms = t_lat.elapsed_ms();

        self.stats = ThreadedFxStats {
            worker_threads: threads,
            wave_ms,
            light_ms,
            particle_ms,
            lattice_ms,
            total_ms: t_all.elapsed_ms(),
            active_lights: self.lights.len(),
            active_particles: self.particles.len(),
            peak_wave_amp: self.waves.peak_amplitude,
            peak_strain,
        };
    }

    fn shade_field_parallel(&mut self, threads: usize) {
        #[derive(Clone, Copy)]
        struct PreparedLight {
            nx: f32,
            ny: f32,
            inv_r2: f32,
            cutoff_d2: f32,
            intensity: f32,
            color: [f32; 3],
        }

        let w = self.waves.width;
        let h = self.waves.height;
        let light_gain = self.lighting_mode.gain();
        let show_st = self.show_spacetime_grid;
        let aspect = self.spacetime.aspect;
        let inv_w = 1.0 / (w as f32 - 1.0).max(1.0);
        let inv_h = 1.0 / (h as f32 - 1.0).max(1.0);

        let mut prep_lights = Vec::with_capacity(self.lights.len());
        if light_gain > 0.001 {
            for l in &self.lights {
                let r2 = (l.radius * l.radius).max(0.0004);
                prep_lights.push(PreparedLight {
                    nx: l.nx,
                    ny: l.ny,
                    inv_r2: 1.0 / r2,
                    cutoff_d2: r2 * 18.0,
                    intensity: l.intensity * light_gain,
                    color: l.color,
                });
            }
        }

        let u_curr = &self.waves.u_curr;
        let col_r = &self.waves.col_r;
        let col_g = &self.waves.col_g;
        let col_b = &self.waves.col_b;
        let spacetime = &self.spacetime;
        let rgba_buf = &mut self.rgba_buf;
        let lights_ref = &prep_lights;

        let workers = threads.min(h.max(1));
        let row_bytes = w * 4;

        global_pool().par_chunks_mut(workers, rgba_buf, row_bytes, |_, elem_start, out_rgba| {
            let y0 = elem_start / row_bytes;
            let n_rows = out_rgba.len() / row_bytes;
            for ly in 0..n_rows {
                let y = y0 + ly;
                let ny = y as f32 * inv_h;
                let row = y * w;
                let y_up = y.saturating_sub(1) * w;
                let y_dn = (y + 1).min(h - 1) * w;
                let dst_row = ly * row_bytes;

                for x in 0..w {
                    let nx = x as f32 * inv_w;
                    let idx = row + x;
                    let xl = x.saturating_sub(1);
                    let xr = (x + 1).min(w - 1);

                    // 1. Wave-front gradient & surface normal for specular lighting
                    let u = u_curr[idx];
                    let gx = 0.5 * (u_curr[row + xr] - u_curr[row + xl]);
                    let gy = 0.5 * (u_curr[y_dn + x] - u_curr[y_up + x]);
                    let slope2 = gx * gx + gy * gy;
                    let slope = slope2.sqrt();

                    let mut r_acc = 0.0_f32;
                    let mut g_acc = 0.0_f32;
                    let mut b_acc = 0.0_f32;

                    // 2. Dynamic multi-light volumetric scattering + wave-front Blinn-Phong speculars
                    if !lights_ref.is_empty() {
                        let dust = 0.62
                            + 0.24 * (nx * 9.3 + ny * 4.7).sin()
                            + 0.14 * (nx * 17.1 - ny * 13.4).cos();
                        let has_spec = slope > 0.012;
                        let (n_x, n_y, n_z) = if has_spec {
                            let inv_n = 1.0 / (slope2 * 7.8 + 1.0).sqrt();
                            (-gx * 2.8 * inv_n, -gy * 2.8 * inv_n, inv_n)
                        } else {
                            (0.0, 0.0, 1.0)
                        };
                        let slope_gain = (slope * 2.5).min(1.65) * 0.68;

                        for l in lights_ref {
                            let lx = (l.nx - nx) * aspect;
                            let ly_d = l.ny - ny;
                            let d2 = lx * lx + ly_d * ly_d;
                            if d2 > l.cutoff_d2 {
                                continue;
                            }
                            // Fast exact (1 + d^2/r^2)^(-3/2) attenuation via hardware sqrt (no slow powf!)
                            let inv = 1.0 / (1.0 + d2 * l.inv_r2);
                            let atten = l.intensity * inv * inv.sqrt();
                            let scatter = atten * 0.115 * dust;
                            r_acc += l.color[0] * scatter;
                            g_acc += l.color[1] * scatter;
                            b_acc += l.color[2] * scatter;

                            // Specular reflection off inclined shock wave-front crests!
                            if has_spec {
                                let inv_ld = 1.0 / (d2 + 0.0625).sqrt();
                                let hx = lx * inv_ld;
                                let hy = ly_d * inv_ld;
                                let hz = 0.25 * inv_ld + 1.0;
                                let inv_hvec = 1.0 / (hx * hx + hy * hy + hz * hz).sqrt();
                                let ndoth = (n_x * hx + n_y * hy + n_z * hz).max(0.0) * inv_hvec;
                                let n2 = ndoth * ndoth;
                                let spec = n2 * n2 * n2 * slope_gain * atten;
                                r_acc += l.color[0] * spec;
                                g_acc += l.color[1] * spec;
                                b_acc += l.color[2] * spec;
                            }
                        }
                    }

                    // 3. Chromatic wave-front crest & shock interference fringes
                    if slope > 0.006 || u.abs() > 0.015 {
                        let crest = (slope * 1.55 + u.abs() * 0.32).min(2.1);
                        let wr = col_r[idx];
                        let wg = col_g[idx];
                        let wb = col_b[idx];
                        let csum = (wr + wg + wb).max(0.001);
                        let nr = (wr / csum).clamp(0.15, 1.0);
                        let ng = (wg / csum).clamp(0.15, 1.0);
                        let nb = (wb / csum).clamp(0.15, 1.0);
                        let hot = (crest * crest * 0.15).min(0.45);
                        let wgain = 0.45 + 0.55 * light_gain;
                        r_acc += (nr * crest * 0.48 + hot) * wgain;
                        g_acc += (ng * crest * 0.48 + hot) * wgain;
                        b_acc += (nb * crest * 0.48 + hot) * wgain;
                    }

                    // 4. Retarded Spacetime Ripple Metric & Einstein Photon-Ring Caustics
                    if show_st {
                        let (hp, hx, curv_glow) = spacetime.evaluate_strain_and_glow(nx, ny);
                        let strain = (hp * hp + hx * hx).sqrt();
                        if strain > 0.02 || curv_glow > 0.02 {
                            let pos_p = hp.max(0.0);
                            let neg_p = (-hp).max(0.0);
                            let st_glow = (curv_glow * 0.25 + strain * 0.11).min(0.78);
                            r_acc += (0.56 * st_glow + 0.28 * neg_p + 0.18 * hx.abs()) * 0.46;
                            g_acc += (0.34 * st_glow + 0.24 * pos_p) * 0.46;
                            b_acc += (0.94 * st_glow + 0.38 * pos_p + 0.22 * neg_p) * 0.46;
                        }
                    }

                    // Balanced filmic tone-mapping preserving vibrant plasma color detail (no flat whiteout!)
                    let tr = (r_acc / (1.0 + 0.85 * r_acc)).clamp(0.0, 1.0);
                    let tg = (g_acc / (1.0 + 0.85 * g_acc)).clamp(0.0, 1.0);
                    let tb = (b_acc / (1.0 + 0.85 * b_acc)).clamp(0.0, 1.0);
                    let luma = tr.max(tg).max(tb);
                    let off = dst_row + x * 4;
                    out_rgba[off] = (tr * 255.0).round() as u8;
                    out_rgba[off + 1] = (tg * 255.0).round() as u8;
                    out_rgba[off + 2] = (tb * 255.0).round() as u8;
                    out_rgba[off + 3] = ((luma * 0.88).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        });
    }

    fn step_particles_parallel(&mut self, dt: f32, threads: usize) {
        if self.particles.is_empty() {
            return;
        }
        #[derive(Clone, Copy)]
        struct FastLight {
            nx: f32,
            ny: f32,
            inv_r2: f32,
            cutoff_d2: f32,
            intensity: f32,
            color: [f32; 3],
        }

        let light_gain = self.lighting_mode.gain();
        let mut fast_lights = Vec::with_capacity(self.lights.len());
        if light_gain > 0.001 {
            for l in &self.lights {
                let r2 = (l.radius * l.radius).max(0.0004);
                fast_lights.push(FastLight {
                    nx: l.nx,
                    ny: l.ny,
                    inv_r2: 1.0 / r2,
                    cutoff_d2: r2 * 16.0,
                    intensity: l.intensity * light_gain,
                    color: l.color,
                });
            }
        }

        let waves = &self.waves;
        let spacetime = &self.spacetime;
        let lights_ref = &fast_lights;
        let aspect = spacetime.aspect.max(0.5);
        let inv_aspect = 1.0 / aspect;
        let dt60 = dt * 60.0;
        let n = self.particles.len();
        let workers = threads.min((n / 2_048).max(1));

        global_pool().par_chunks_mut(workers, &mut self.particles, 1, |_, _, slice| {
            for p in slice.iter_mut() {
                p.age += dt;
                if p.age >= p.max_age {
                    continue;
                }
                let mut ax = 0.0_f32;
                let mut ay = 0.0_f32;
                let mut swallowed = false;

                // 1. Gravity wells + Kerr Lense-Thirring rotational swirl + BH event-horizon capture
                if p.gravity_coupling > 0.0 {
                    for w in &spacetime.wells {
                        let dx = (w.nx - p.nx) * aspect;
                        let dy = w.ny - p.ny;
                        let r2_true = dx * dx + dy * dy;
                        // Swallow particles crossing inside a strong black-hole event horizon!
                        if w.strength >= 0.04 {
                            let cap_r = w.core_r * 0.96;
                            if r2_true < cap_r * cap_r {
                                p.age = p.max_age;
                                swallowed = true;
                                break;
                            }
                        }
                        let r2 = r2_true + w.core_r * w.core_r;
                        let inv_r3 = 1.0 / (r2 * r2.sqrt()).max(1e-4);
                        let g_pull = w.strength * 2.2 * p.gravity_coupling * inv_r3;
                        ax += (dx * g_pull) * inv_aspect;
                        ay += dy * g_pull;
                        // Kerr azimuthal vortex kick
                        let swirl = w.spin * w.strength * 1.4 * p.gravity_coupling / (r2 + 0.004);
                        ax += (dy * swirl) * inv_aspect;
                        ay += -dx * swirl;
                    }
                }
                if swallowed {
                    continue;
                }

                // 2. Physical shock-wave gradient impulse (-grad u pushes sparks along wave crests!)
                if p.wave_coupling > 0.0 && waves.peak_amplitude > 0.01 {
                    let (gx, gy, _) = waves.sample_gradient(p.nx, p.ny);
                    ax += (-gx * p.wave_coupling * 0.45) * inv_aspect;
                    ay += -gy * p.wave_coupling * 0.45;
                }

                // 3. Integrate velocity & position (fast linearised drag)
                let drag_step = (1.0 - (1.0 - p.drag) * dt60).clamp(0.5, 1.0);
                p.vx = (p.vx + ax * dt) * drag_step;
                p.vy = (p.vy + ay * dt) * drag_step;
                p.nx += p.vx * dt;
                p.ny += p.vy * dt;

                // Post-step horizon check so fast infalling particles never land inside BH shadow
                if p.gravity_coupling > 0.0 {
                    for w in &spacetime.wells {
                        if w.strength >= 0.04 {
                            let dx = (w.nx - p.nx) * aspect;
                            let dy = w.ny - p.ny;
                            let cap_r = w.core_r * 0.96;
                            if dx * dx + dy * dy < cap_r * cap_r {
                                p.age = p.max_age;
                                swallowed = true;
                                break;
                            }
                        }
                    }
                }
                if swallowed {
                    continue;
                }

                // 4. Per-particle dynamic lighting accumulation from all live PointLights!
                let mut lr = 0.0_f32;
                let mut lg = 0.0_f32;
                let mut lb = 0.0_f32;
                for l in lights_ref {
                    let lx = (l.nx - p.nx) * aspect;
                    let ly = l.ny - p.ny;
                    let d2 = lx * lx + ly * ly;
                    if d2 > l.cutoff_d2 {
                        continue;
                    }
                    let inv = 1.0 / (1.0 + d2 * l.inv_r2);
                    let atten = l.intensity * inv * inv.sqrt();
                    lr += l.color[0] * atten;
                    lg += l.color[1] * atten;
                    lb += l.color[2] * atten;
                }
                p.lit_rgb = [
                    (p.base_rgb[0] * (0.58 + 0.55 * lr) + lr * 0.42).clamp(0.0, 1.0),
                    (p.base_rgb[1] * (0.58 + 0.55 * lg) + lg * 0.42).clamp(0.0, 1.0),
                    (p.base_rgb[2] * (0.58 + 0.55 * lb) + lb * 0.42).clamp(0.0, 1.0),
                ];
            }
        });

        // Compact expired/swallowed/offscreen particles
        self.particles.retain(|p| {
            p.age < p.max_age && p.nx > -0.15 && p.nx < 1.15 && p.ny > -0.15 && p.ny < 1.15
        });
    }
}

const FX_ADD_VERT: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
";

const FX_ADD_FRAG: &str = "#version 100
precision lowp float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    vec4 tex = texture2D(Texture, uv);
    gl_FragColor = vec4(tex.rgb * color.rgb, tex.a * color.a);
}
";

/// GPU presentation wrapper around `ThreadedFxCore` (texture upload, additive blend, spacetime lattice & lit splats).
pub struct ThreadedFxRenderer {
    pub core: ThreadedFxCore,
    field_tex: Texture2D,
    spark_tex: Texture2D,
    additive_mat: Option<Material>,
}

impl ThreadedFxRenderer {
    pub fn new(grid_w: usize, grid_h: usize) -> Self {
        #[cfg(target_arch = "wasm32")]
        let (grid_w, grid_h) = (grid_w.min(128), grid_h.min(72));
        let aspect = (screen_width() / screen_height().max(1.0)).clamp(0.8, 3.0);
        let core = ThreadedFxCore::new(grid_w, grid_h, aspect);
        let img = Image {
            bytes: core.rgba_buf.clone(),
            width: core.waves.width as u16,
            height: core.waves.height as u16,
        };
        let field_tex = Texture2D::from_image(&img);
        field_tex.set_filter(FilterMode::Linear);

        let spark_tex = build_spark_glow_tex(32);
        let additive_mat = load_material(
            ShaderSource::Glsl {
                vertex: FX_ADD_VERT,
                fragment: FX_ADD_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .ok();

        Self {
            core,
            field_tex,
            spark_tex,
            additive_mat,
        }
    }

    /// Step all threaded FX passes and upload the freshly shaded light/wave/caustic texture to GPU.
    pub fn update_and_upload(&mut self, dt_s: f32, sw: f32, sh: f32) {
        self.core.spacetime.aspect = (sw / sh.max(1.0)).clamp(0.8, 3.0);
        self.core.step_and_shade(dt_s);
        let img = Image {
            bytes: self.core.rgba_buf.clone(),
            width: self.core.waves.width as u16,
            height: self.core.waves.height as u16,
        };
        self.field_tex.update(&img);
    }

    /// Draw the warped spacetime geodesic coordinate mesh + additive volumetric light & wave-front layer.
    pub fn draw_backdrop_field(&self, sw: f32, sh: f32) {
        // 1. Warped Spacetime Geodesic Coordinate Lattice (diffeomorphic GR funnels, Kerr swirl & GW +/x ripples!)
        if self.core.show_spacetime_grid && self.core.geodesic_lattice.len() == GEODESIC_COLS * GEODESIC_ROWS {
            let lat = &self.core.geodesic_lattice;
            let seg_color = |s: f32, hue: f32| -> Color {
                let glow = (s * 0.58).clamp(0.0, 1.0);
                let r = 0.16 + 0.54 * glow * (0.45 + 0.55 * hue);
                let g = 0.24 + 0.40 * glow * (1.0 - 0.35 * hue);
                let b = 0.48 + 0.50 * glow;
                let a = 0.048 + 0.18 * glow;
                Color::new(r.min(1.0), g.min(1.0), b.min(1.0), a.min(0.28))
            };
            // Horizontal geodesic lines
            for r in 0..GEODESIC_ROWS {
                let row = r * GEODESIC_COLS;
                for c in 0..(GEODESIC_COLS - 1) {
                    let a = lat[row + c];
                    let b = lat[row + c + 1];
                    let s = 0.5 * (a[2] + b[2]);
                    let h = 0.5 * (a[3] + b[3]);
                    draw_line(
                        a[0] * sw,
                        a[1] * sh,
                        b[0] * sw,
                        b[1] * sh,
                        0.85 + 0.55 * s.min(1.0),
                        seg_color(s, h),
                    );
                }
            }
            // Vertical geodesic lines
            for c in 0..GEODESIC_COLS {
                for r in 0..(GEODESIC_ROWS - 1) {
                    let a = lat[r * GEODESIC_COLS + c];
                    let b = lat[(r + 1) * GEODESIC_COLS + c];
                    let s = 0.5 * (a[2] + b[2]);
                    let h = 0.5 * (a[3] + b[3]);
                    draw_line(
                        a[0] * sw,
                        a[1] * sh,
                        b[0] * sw,
                        b[1] * sh,
                        0.85 + 0.55 * s.min(1.0),
                        seg_color(s, h),
                    );
                }
            }
        }

        // 2. Multi-threaded Dynamic Volumetric Light + Specular Wave Fronts + Caustic Texture (Additive!)
        if let Some(mat) = &self.additive_mat {
            gl_use_material(mat);
        }
        draw_texture_ex(
            &self.field_tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(sw, sh)),
                ..Default::default()
            },
        );
        if self.additive_mat.is_some() {
            gl_use_default_material();
        }
    }

    /// Draw all dynamically lit threaded particles as chunked additive radial glow splats.
    pub fn draw_lit_particles(&self, sw: f32, sh: f32) {
        self.draw_lit_particles_masked(sw, sh, None);
    }

    /// Draw all dynamically lit threaded particles, optionally masking out a black-hole
    /// event horizon shadow circle `(center_px, radius_px)` so the horizon stays pitch-black.
    pub fn draw_lit_particles_masked(&self, sw: f32, sh: f32, bh_mask: Option<(Vec2, f32)>) {
        if self.core.particles.is_empty() {
            return;
        }
        if let Some(mat) = &self.additive_mat {
            gl_use_material(mat);
        }
        let mut verts: Vec<Vertex> = Vec::with_capacity(2400);
        let mut idxs: Vec<u16> = Vec::with_capacity(3600);
        let flush = |verts: &mut Vec<Vertex>, idxs: &mut Vec<u16>, tex: &Texture2D| {
            if !verts.is_empty() {
                draw_mesh(&Mesh {
                    vertices: std::mem::take(verts),
                    indices: std::mem::take(idxs),
                    texture: Some(tex.clone()),
                });
            }
        };
        for p in &self.core.particles {
            if verts.len() + 8 >= 2_400 {
                flush(&mut verts, &mut idxs, &self.spark_tex);
            }
            let u = (p.age / p.max_age).clamp(0.0, 1.0);
            let fade = (1.0 - u * u) * p.alpha;
            if fade <= 0.01 {
                continue;
            }
            let cx = p.nx * sw;
            let cy = p.ny * sh;
            if let Some((mc, mr)) = bh_mask {
                let dx = cx - mc.x;
                let dy = cy - mc.y;
                if dx * dx + dy * dy < mr * mr {
                    continue;
                }
            }
            let r = (p.size_px * (1.0 - 0.4 * u)).max(1.2);
            let col = Color::new(p.lit_rgb[0], p.lit_rgb[1], p.lit_rgb[2], fade * 0.72);
            let b = verts.len() as u16;
            verts.push(Vertex::new(cx - r, cy - r, 0.0, 0.0, 0.0, col));
            verts.push(Vertex::new(cx + r, cy - r, 0.0, 1.0, 0.0, col));
            verts.push(Vertex::new(cx + r, cy + r, 0.0, 1.0, 1.0, col));
            verts.push(Vertex::new(cx - r, cy + r, 0.0, 0.0, 1.0, col));
            idxs.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);

            // Hot lit pinpoint center
            let rc = r * 0.40;
            let core_c = Color::new(
                (p.lit_rgb[0] * 0.5 + 0.5).min(1.0),
                (p.lit_rgb[1] * 0.5 + 0.5).min(1.0),
                (p.lit_rgb[2] * 0.5 + 0.5).min(1.0),
                fade * 0.58,
            );
            let b2 = verts.len() as u16;
            verts.push(Vertex::new(cx - rc, cy - rc, 0.0, 0.0, 0.0, core_c));
            verts.push(Vertex::new(cx + rc, cy - rc, 0.0, 1.0, 0.0, core_c));
            verts.push(Vertex::new(cx + rc, cy + rc, 0.0, 1.0, 1.0, core_c));
            verts.push(Vertex::new(cx - rc, cy + rc, 0.0, 0.0, 1.0, core_c));
            idxs.extend_from_slice(&[b2, b2 + 1, b2 + 2, b2, b2 + 2, b2 + 3]);
        }
        flush(&mut verts, &mut idxs, &self.spark_tex);
        if self.additive_mat.is_some() {
            gl_use_default_material();
        }
    }
}

fn build_spark_glow_tex(size: usize) -> Texture2D {
    let mut bytes = vec![0u8; size * size * 4];
    let half = (size as f32 - 1.0) * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let a = if r >= 1.0 {
                0.0
            } else {
                let t = 1.0 - r;
                ((-4.2 * r * r).exp() * t * t).clamp(0.0, 1.0)
            };
            let off = (y * size + x) * 4;
            bytes[off] = 255;
            bytes[off + 1] = 255;
            bytes[off + 2] = 255;
            bytes[off + 3] = (a * 255.0).round() as u8;
        }
    }
    let img = Image {
        bytes,
        width: size as u16,
        height: size as u16,
    };
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_threaded_fx_pipeline_is_bitwise_identical_between_1_and_8_threads() {
        let mut c1 = ThreadedFxCore::new(128, 72, 16.0 / 9.0);
        let mut c8 = ThreadedFxCore::new(128, 72, 16.0 / 9.0);
        c1.set_thread_count(1);
        c8.set_thread_count(8);

        for c in [&mut c1, &mut c8] {
            c.add_gravity_well(GravityWell {
                nx: 0.5,
                ny: 0.5,
                strength: 0.045,
                spin: 0.9,
                core_r: 0.04,
            });
            c.add_light(PointLight {
                nx: 0.45,
                ny: 0.48,
                radius: 0.24,
                intensity: 1.6,
                color: [0.3, 0.85, 1.0],
            });
            c.add_light(PointLight {
                nx: 0.60,
                ny: 0.54,
                radius: 0.22,
                intensity: 1.3,
                color: [1.0, 0.42, 0.85],
            });
            c.waves.inject_ring_wave(0.5, 0.5, 8.0, 2.2, 2.2, [0.3, 0.9, 1.0]);
            c.spawn_orbital_sparks(0.5, 0.5, 0.08, 0.25, 0.14, 512, [1.0, 0.72, 0.35]);
        }

        for i in 0..16 {
            let ph = i as f32 * 0.35;
            c1.spacetime.push_gw_state(0.016, 0.5, 0.5, ph.cos(), ph.sin(), 12.0);
            c8.spacetime.push_gw_state(0.016, 0.5, 0.5, ph.cos(), ph.sin(), 12.0);
            c1.step_and_shade(0.016);
            c8.step_and_shade(0.016);
        }

        assert_eq!(c1.rgba_buf, c8.rgba_buf, "threaded light+wave RGBA output must match 1-thread bitwise");
        assert_eq!(c1.geodesic_lattice, c8.geodesic_lattice);
        assert_eq!(c1.particles.len(), c8.particles.len());
        for (a, b) in c1.particles.iter().zip(c8.particles.iter()) {
            assert_eq!(a.nx.to_bits(), b.nx.to_bits());
            assert_eq!(a.ny.to_bits(), b.ny.to_bits());
            assert_eq!(a.lit_rgb[0].to_bits(), b.lit_rgb[0].to_bits());
        }
        // Verify non-empty shaded light/caustic field and illuminated particles
        let nonzero_px = c8.rgba_buf.chunks_exact(4).filter(|px| px[3] > 8).count();
        assert!(nonzero_px > 500, "shaded light/wave texture should be visibly lit, got {nonzero_px}");
    }

    #[test]
    fn dynamic_lights_brighten_nearby_particles_over_distant_ones() {
        let mut core = ThreadedFxCore::new(64, 48, 16.0 / 9.0);
        core.add_light(PointLight {
            nx: 0.5,
            ny: 0.5,
            radius: 0.14,
            intensity: 2.0,
            color: [1.0, 0.8, 0.4],
        });
        let make_p = |nx: f32| LitParticle {
            nx,
            ny: 0.5,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            max_age: 2.0,
            size_px: 3.0,
            base_rgb: [0.3, 0.3, 0.4],
            lit_rgb: [0.3, 0.3, 0.4],
            alpha: 1.0,
            drag: 1.0,
            wave_coupling: 0.0,
            gravity_coupling: 0.0,
        };
        core.particles.push(make_p(0.51)); // right next to light
        core.particles.push(make_p(0.95)); // far from light
        core.step_and_shade(0.016);
        assert!(
            core.particles[0].lit_rgb[0] > core.particles[1].lit_rgb[0] + 0.35,
            "near particle should be strongly illuminated by point light: near={:?}, far={:?}",
            core.particles[0].lit_rgb,
            core.particles[1].lit_rgb
        );
    }

    #[test]
    fn black_hole_horizon_swallows_infalling_lit_particles() {
        let mut core = ThreadedFxCore::new(64, 48, 16.0 / 9.0);
        core.add_gravity_well(GravityWell {
            nx: 0.5,
            ny: 0.5,
            strength: 0.055,
            spin: 0.9,
            core_r: 0.045,
        });
        core.particles.push(LitParticle {
            nx: 0.505,
            ny: 0.505,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            max_age: 2.0,
            size_px: 3.0,
            base_rgb: [1.0, 0.8, 0.4],
            lit_rgb: [1.0, 0.8, 0.4],
            alpha: 1.0,
            drag: 0.99,
            wave_coupling: 0.0,
            gravity_coupling: 1.0,
        });
        core.step_and_shade(0.016);
        assert!(
            core.particles.is_empty(),
            "particle inside black hole event horizon must be swallowed cleanly"
        );
    }
}
