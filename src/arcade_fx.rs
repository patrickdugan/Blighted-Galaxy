//! Stunning 2D arcade pixel-physics FX, GPU-batched debris, hit-stop, screen shake,
//! Doppler star streaks, animated astrophysical hazards, and beat-synced neon HUD.

use crate::particle_batch::{build_meshes, draw_billboards, ParticleBillboard};
use crate::si_bridge::CameraMeters;
use crate::synth_audio::AudioTelemetry;
use crate::V2;
use macroquad::prelude::*;
use std::f64::consts::TAU;

pub const MAX_PIXEL_PARTICLES: usize = 3_600;
const MAX_RINGS: usize = 64;
const MAX_POPUPS: usize = 32;

#[derive(Clone, Copy, Debug)]
pub struct PixelParticle {
    pub pos: V2,
    pub vel: V2,
    pub age: f32,
    pub max_age: f32,
    pub size_px: f32,
    pub color: Color,
    pub secondary: Color,
    pub drag: f64,
    pub gravity_scale: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct ShockRing {
    pub pos: V2,
    pub age: f32,
    pub max_age: f32,
    pub start_px: f32,
    pub end_px: f32,
    pub thickness: f32,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct DamagePopup {
    pub pos: V2,
    pub text: String,
    pub age: f32,
    pub max_age: f32,
    pub color: Color,
    pub font_size: f32,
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
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

/// Manages all arcade pixel physics debris, hit-stop, shake, combos, and beat-reactive juice.
pub struct ArcadeFx {
    pub particles: Vec<PixelParticle>,
    pub rings: Vec<ShockRing>,
    pub popups: Vec<DamagePopup>,
    pub shake_px: f32,
    pub hitstop_s: f32,
    pub flash_alpha: f32,
    pub flash_color: Color,
    pub combo_count: u32,
    pub combo_timer_s: f32,
    pub overdrive: f32,
    pub time_s: f32,
    rng: FastRng,
}

impl Default for ArcadeFx {
    fn default() -> Self {
        Self::new(0xB119_4700_D457)
    }
}

impl ArcadeFx {
    pub fn new(seed: u64) -> Self {
        Self {
            particles: Vec::with_capacity(1024),
            rings: Vec::with_capacity(32),
            popups: Vec::with_capacity(16),
            shake_px: 0.0,
            hitstop_s: 0.0,
            flash_alpha: 0.0,
            flash_color: Color::new(1.0, 0.2, 0.55, 1.0),
            combo_count: 0,
            combo_timer_s: 0.0,
            overdrive: 0.4,
            time_s: 0.0,
            rng: FastRng::new(seed),
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.rings.clear();
        self.popups.clear();
        self.shake_px = 0.0;
        self.hitstop_s = 0.0;
        self.flash_alpha = 0.0;
        self.combo_count = 0;
        self.combo_timer_s = 0.0;
    }

    pub fn add_shake(&mut self, px: f32) {
        self.shake_px = (self.shake_px + px).min(26.0);
    }

    pub fn trigger_hitstop(&mut self, seconds: f32, flash: Color, flash_alpha: f32) {
        self.hitstop_s = self.hitstop_s.max(seconds.clamp(0.0, 0.09));
        self.flash_color = flash;
        self.flash_alpha = self.flash_alpha.max(flash_alpha.clamp(0.0, 0.55));
    }

    pub fn register_combo_hit(&mut self, pos: V2, label: String, color: Color) {
        self.combo_count = self.combo_count.saturating_add(1);
        self.combo_timer_s = 4.5;
        self.overdrive = (self.overdrive + 0.14).min(1.0);
        let full = if self.combo_count >= 3 {
            format!("{label} x{}", self.combo_count)
        } else {
            label
        };
        self.spawn_popup(pos, full, color, if self.combo_count >= 4 { 21.0 } else { 17.0 });
    }

    pub fn spawn_popup(&mut self, pos: V2, text: impl Into<String>, color: Color, font_size: f32) {
        if self.popups.len() >= MAX_POPUPS {
            self.popups.remove(0);
        }
        self.popups.push(DamagePopup {
            pos,
            text: text.into(),
            age: 0.0,
            max_age: 1.35,
            color,
            font_size,
        });
    }

    pub fn spawn_ring(
        &mut self,
        pos: V2,
        start_px: f32,
        end_px: f32,
        max_age: f32,
        thickness: f32,
        color: Color,
    ) {
        if self.rings.len() >= MAX_RINGS {
            self.rings.remove(0);
        }
        self.rings.push(ShockRing {
            pos,
            age: 0.0,
            max_age: max_age.max(0.05),
            start_px,
            end_px,
            thickness,
            color,
        });
    }

    /// Burst of velocity-inheriting pixel debris & sparks (supports gravity pull).
    pub fn spawn_burst(
        &mut self,
        origin: V2,
        base_vel: V2,
        count: usize,
        min_speed: f64,
        max_speed: f64,
        primary: Color,
        secondary: Color,
        min_size: f32,
        max_size: f32,
        max_age: f32,
        gravity_scale: f64,
    ) {
        for _ in 0..count {
            let angle = self.rng.range(0.0, TAU);
            let speed = self.rng.range(min_speed, max_speed);
            let dir = V2::from_angle(angle);
            let life = self.rng.range(max_age as f64 * 0.45, max_age as f64) as f32;
            let sz = self.rng.range(min_size as f64, max_size as f64) as f32;
            self.particles.push(PixelParticle {
                pos: origin,
                vel: base_vel + dir * speed,
                age: 0.0,
                max_age: life,
                size_px: sz,
                color: primary,
                secondary,
                drag: 0.992,
                gravity_scale,
            });
        }
        if self.particles.len() > MAX_PIXEL_PARTICLES {
            let drop_n = self.particles.len() - MAX_PIXEL_PARTICLES;
            self.particles.drain(0..drop_n);
        }
    }

    /// Directional pixel thruster / railgun jet spray.
    pub fn spawn_jet(
        &mut self,
        origin: V2,
        base_vel: V2,
        dir: V2,
        spread_rad: f64,
        count: usize,
        speed: f64,
        primary: Color,
        secondary: Color,
        size_px: f32,
        max_age: f32,
    ) {
        let base_ang = dir.y.atan2(dir.x);
        for _ in 0..count {
            let ang = base_ang + self.rng.range(-spread_rad, spread_rad);
            let spd = speed * self.rng.range(0.65, 1.25);
            let life = self.rng.range(max_age as f64 * 0.5, max_age as f64) as f32;
            self.particles.push(PixelParticle {
                pos: origin,
                vel: base_vel + V2::from_angle(ang) * spd,
                age: 0.0,
                max_age: life,
                size_px,
                color: primary,
                secondary,
                drag: 0.985,
                gravity_scale: 0.0,
            });
        }
        if self.particles.len() > MAX_PIXEL_PARTICLES {
            let drop_n = self.particles.len() - MAX_PIXEL_PARTICLES;
            self.particles.drain(0..drop_n);
        }
    }

    /// Advance particle physics, optional central gravity attraction, shockwaves, and shake.
    /// Returns `true` if hit-stop is currently pausing the physics step.
    pub fn tick(
        &mut self,
        dt: f32,
        gravity_center: Option<(V2, f64)>,
    ) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        self.time_s += dt;
        self.shake_px = (self.shake_px * (1.0 - 9.5 * dt).max(0.0)).max(0.0);
        self.flash_alpha = (self.flash_alpha - 2.4 * dt).max(0.0);

        if self.combo_timer_s > 0.0 {
            self.combo_timer_s -= dt;
            if self.combo_timer_s <= 0.0 {
                self.combo_count = 0;
            }
        }

        if self.hitstop_s > 0.0 {
            self.hitstop_s = (self.hitstop_s - dt).max(0.0);
            if self.hitstop_s > 0.0 {
                return true;
            }
        }

        let dt64 = dt as f64;
        let p_len = self.particles.len();
        let workers = if p_len >= 512 {
            crate::threaded_fx::default_worker_threads().min(p_len / 128).max(1)
        } else {
            1
        };
        crate::worker_pool::global_pool().par_chunks_mut(
            workers,
            &mut self.particles,
            1,
            |_, _, chunk| {
                for p in chunk.iter_mut() {
                    p.age += dt;
                    if p.gravity_scale > 0.0 {
                        if let Some((center, gm)) = gravity_center {
                            let delta = center - p.pos;
                            let r2 = delta.len_sq().max(1.0e14);
                            let acc = delta * (gm * p.gravity_scale / (r2 * r2.sqrt()));
                            p.vel += acc * dt64;
                        }
                    }
                    p.vel = p.vel * p.drag;
                    p.pos += p.vel * dt64;
                }
            },
        );
        self.particles.retain(|p| p.age < p.max_age);

        for r in &mut self.rings {
            r.age += dt;
        }
        self.rings.retain(|r| r.age < r.max_age);

        for pop in &mut self.popups {
            pop.age += dt;
        }
        self.popups.retain(|p| p.age < p.max_age);

        false
    }

    pub fn shake_offset(&self) -> Vec2 {
        if self.shake_px < 0.25 {
            return Vec2::ZERO;
        }
        let t = self.time_s * 68.0;
        vec2(
            (t.sin() * 0.7 + (t * 2.3).cos() * 0.3) * self.shake_px,
            ((t * 1.4).cos() * 0.7 + (t * 2.9).sin() * 0.3) * self.shake_px,
        )
    }

    /// Render all pixel particles in batched GPU meshes + stepped shockwaves + popups.
    pub fn draw(&self, camera: &CameraMeters, screen_w: f32, screen_h: f32) {
        let shake = self.shake_offset();
        let to_screen = |world: V2| -> Vec2 {
            let p = camera.screen_of(world, screen_w as f64, screen_h as f64);
            vec2(p.x as f32 + shake.x, p.y as f32 + shake.y)
        };

        // 1. Batched crisp pixel quads
        if !self.particles.is_empty() {
            let mut quads = Vec::with_capacity(self.particles.len());
            for p in &self.particles {
                let s = to_screen(p.pos);
                if s.x < -20.0 || s.y < -20.0 || s.x > screen_w + 20.0 || s.y > screen_h + 20.0 {
                    continue;
                }
                let u = (p.age / p.max_age).clamp(0.0, 1.0);
                let col = lerp_color(p.color, p.secondary, u);
                let alpha = (1.0 - u * u).clamp(0.0, 1.0);
                let radius = (p.size_px * (1.0 - 0.55 * u)).max(1.0);
                // Snap to crisp 2-pixel arcade grid for authentic retro pixel-physics crunch!
                let sx = (s.x * 0.5).round() * 2.0;
                let sy = (s.y * 0.5).round() * 2.0;
                quads.push(ParticleBillboard {
                    center_px: vec2(sx, sy),
                    radius_px: radius,
                    tint: Color::new(col.r, col.g, col.b, alpha * col.a),
                    depth: 0.0,
                });
            }
            let meshes = build_meshes(&quads);
            draw_billboards(&meshes);
        }

        // 2. Crisp pixel-accented shockwave rings
        for r in &self.rings {
            let s = to_screen(r.pos);
            let u = (r.age / r.max_age).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - u).powi(3);
            let rad = r.start_px + (r.end_px - r.start_px) * ease;
            let alpha = (1.0 - u).powf(1.3);
            let col = Color::new(r.color.r, r.color.g, r.color.b, alpha * r.color.a);
            draw_circle_lines(s.x, s.y, rad, r.thickness * (1.0 - 0.4 * u), col);
            draw_circle_lines(
                s.x,
                s.y,
                (rad - 5.0).max(1.0),
                1.0,
                Color::new(1.0, 1.0, 1.0, alpha * 0.55),
            );
        }

        // 3. Floating arcade damage / event callouts
        for pop in &self.popups {
            let s = to_screen(pop.pos);
            let u = (pop.age / pop.max_age).clamp(0.0, 1.0);
            let lift = u * 44.0;
            let alpha = (1.0 - u * u).clamp(0.0, 1.0);
            let y = s.y - 18.0 - lift;
            draw_text(
                &pop.text,
                s.x - 24.0 + 1.5,
                y + 1.5,
                pop.font_size,
                Color::new(0.02, 0.01, 0.06, alpha * 0.9),
            );
            draw_text(
                &pop.text,
                s.x - 24.0,
                y,
                pop.font_size,
                Color::new(pop.color.r, pop.color.g, pop.color.b, alpha),
            );
        }

        // 4. Chromatic impact flash vignette
        if self.flash_alpha > 0.01 {
            let c = Color::new(
                self.flash_color.r,
                self.flash_color.g,
                self.flash_color.b,
                self.flash_alpha,
            );
            let edge = 18.0;
            draw_rectangle(0.0, 0.0, screen_w, edge, c);
            draw_rectangle(0.0, screen_h - edge, screen_w, edge, c);
            draw_rectangle(0.0, 0.0, edge, screen_h, c);
            draw_rectangle(screen_w - edge, 0.0, edge, screen_h, c);
        }
    }
}

#[inline]
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Darksynth retro-wave multi-layer parallax pixel starfield & nebula glow.
pub fn draw_darksynth_backdrop(
    camera_offset: Vec2,
    ship_vel_frac_c: Vec2,
    audio: &AudioTelemetry,
    time_s: f32,
    boss_tint: Color,
) {
    let sw = screen_width();
    let sh = screen_height();
    let kick = audio.kick_env;

    // Deep cosmic indigo-void base with subtle beat-reactive horizon bloom
    clear_background(Color::new(
        0.012 + kick * 0.018 * boss_tint.r,
        0.008 + kick * 0.008 * boss_tint.g,
        0.032 + kick * 0.024 * boss_tint.b,
        1.0,
    ));

    // Smooth feathered retro-wave nebula gradient (zero hard band edges)
    let band_y = sh * 0.52;
    for layer in 0..10 {
        let lf = layer as f32 / 9.0;
        let h = (sh * (0.72 - lf * 0.56)).max(24.0);
        let alpha = 0.014 + lf * 0.010 + kick * 0.008;
        let col = Color::new(
            boss_tint.r * (0.28 + lf * 0.35),
            0.03 + lf * 0.05,
            0.22 + boss_tint.b * (0.25 + lf * 0.18),
            alpha,
        );
        draw_rectangle(0.0, band_y - h * 0.5, sw, h, col);
    }

    // Multi-layer snapped pixel stars + relativistic Doppler streaks
    let speed = ship_vel_frac_c.length();
    for i in 0..260_u32 {
        let layer = (i % 3) as f32; // 0 = far, 1 = mid, 2 = near
        let parallax = 0.08 + layer * 0.18;
        let raw_x = ((i as i64 * 2207 + 3181) % 10_000) as f32 / 10_000.0 * sw
            - camera_offset.x * parallax;
        let raw_y = ((i as i64 * 3911 + 701) % 10_000) as f32 / 10_000.0 * sh
            - camera_offset.y * parallax;
        let x = raw_x.rem_euclid(sw);
        let y = raw_y.rem_euclid(sh);

        let twinkle = 0.65 + 0.35 * (time_s * (1.8 + (i % 7) as f32 * 0.4) + i as f32).sin();
        let sz = if i % 29 == 0 {
            3.0 + kick * 1.2
        } else if layer > 1.5 {
            2.0
        } else {
            1.5
        };

        let tone = if i % 11 == 0 {
            // Blight-red infrared occluded distant star
            Color::new(0.95, 0.20, 0.28, 0.45 * twinkle)
        } else if i % 7 == 0 {
            // Retro-wave electric cyan star
            Color::new(0.35, 0.90, 1.0, 0.55 * twinkle)
        } else if i % 13 == 0 {
            // Hot magenta / gold beacon star
            Color::new(1.0, 0.45, 0.82, 0.50 * twinkle)
        } else {
            Color::new(0.75, 0.84, 1.0, (0.28 + layer * 0.14) * twinkle)
        };

        let sx = (x * 0.5).round() * 2.0;
        let sy = (y * 0.5).round() * 2.0;
        if speed > 0.08 && layer >= 1.0 {
            // Relativistic aberration streak opposite velocity vector
            let streak = ship_vel_frac_c * (22.0 + layer * 18.0);
            draw_line(sx, sy, sx - streak.x, sy - streak.y, sz * 0.7, tone);
        }
        draw_rectangle(sx, sy, sz, sz, tone);
    }
}

/// Animated pixel-art Spinning Black Hole with relativistic Doppler accretion disk & beat corona.
pub fn draw_pixel_black_hole(center: Vec2, radius_px: f32, time_s: f32, kick: f32) {
    let pulse = 1.0 + kick * 0.12;
    let r = radius_px * pulse;

    // Outer gravitational lensing halo
    for ring in (1..=5).rev() {
        let rf = ring as f32;
        draw_circle(
            center.x,
            center.y,
            r * (1.2 + rf * 0.42),
            Color::new(1.0, 0.22 + rf * 0.06, 0.55, 0.035 + kick * 0.015),
        );
    }

    // Stepped pixel accretion spiral embers orbiting the photon ring
    for i in 0..44 {
        let fi = i as f32;
        let orbit_r = r * (1.25 + (i % 6) as f32 * 0.24);
        let speed = 2.6 / (1.0 + (i % 6) as f32 * 0.35);
        let a = time_s * speed + fi * 0.618 * std::f32::consts::TAU;
        let px = center.x + a.cos() * orbit_r;
        let py = center.y + a.sin() * orbit_r * 0.64; // tilted relativistic accretion plane
        // Doppler beaming: approaching side (left) shifts electric cyan-white, receding shifts crimson!
        let doppler = (0.5 - 0.5 * a.sin()).clamp(0.0, 1.0);
        let col = lerp_color(
            Color::new(1.0, 0.28, 0.18, 0.92),
            Color::new(0.45, 0.95, 1.0, 0.98),
            doppler,
        );
        let sz = if i % 4 == 0 { 4.0 } else { 2.5 };
        draw_rectangle((px * 0.5).round() * 2.0, (py * 0.5).round() * 2.0, sz, sz, col);
    }

    // Blazing photon ring + event horizon void
    draw_circle_lines(center.x, center.y, r * 1.18, 2.5, Color::new(1.0, 0.85, 0.35, 0.95));
    draw_circle_lines(center.x, center.y, r * 1.04, 2.0, WHITE);
    draw_circle(center.x, center.y, r * 0.92, Color::new(0.01, 0.005, 0.02, 1.0));
}

/// Animated pixel-art White Dwarf that visibly cracks with glowing magma/plasma as `tidal_q -> 1.0`.
pub fn draw_pixel_white_dwarf(center: Vec2, radius_px: f32, tidal_q: f64, bh_dir: Vec2, time_s: f32) {
    let stress = (tidal_q as f32).clamp(0.0, 1.2);
    // Outer degenerate star corona
    for k in (1..=4).rev() {
        let kf = k as f32;
        draw_circle(
            center.x,
            center.y,
            radius_px * (1.0 + kf * 0.32),
            Color::new(0.42 + stress * 0.45, 0.84 - stress * 0.25, 1.0, 0.055),
        );
    }
    // Tidal elongation along the direction toward the black hole!
    let stretch = 1.0 + stress * 0.35;
    let body_r = radius_px;
    let p_near = center + bh_dir * (body_r * 0.28 * stress);
    let p_far = center - bh_dir * (body_r * 0.28 * stress);
    draw_circle(p_near.x, p_near.y, body_r * 0.92, Color::new(0.75, 0.92, 1.0, 1.0));
    draw_circle(p_far.x, p_far.y, body_r * 0.92, Color::new(0.68, 0.86, 1.0, 1.0));
    draw_circle(center.x, center.y, body_r * stretch.min(1.12), Color::new(0.92, 0.97, 1.0, 1.0));

    // Glowing fracture lines once tidal ratio climbs above 0.15
    if stress > 0.15 {
        let cracks = ((stress * 7.0).ceil() as usize).clamp(2, 7);
        for i in 0..cracks {
            let a = i as f32 * std::f32::consts::TAU / cracks as f32 + (time_s * 0.8).sin() * 0.08;
            let len = body_r * (0.45 + 0.55 * stress.min(1.0));
            let col = lerp_color(
                Color::new(0.35, 0.92, 1.0, 0.85),
                Color::new(1.0, 0.32, 0.65, 1.0),
                stress.min(1.0),
            );
            draw_line(
                center.x,
                center.y,
                center.x + a.cos() * len,
                center.y + a.sin() * len,
                1.8,
                col,
            );
        }
    }
    draw_circle_lines(center.x, center.y, body_r + 2.0, 1.5, WHITE);
}

/// Clean retro-arcade framed panel with subtle corner ticks.
pub fn draw_arcade_panel(x: f32, y: f32, w: f32, h: f32, border: Color, bg_alpha: f32) {
    draw_rectangle(x, y, w, h, Color::new(0.014, 0.018, 0.044, bg_alpha));
    draw_rectangle_lines(x, y, w, h, 1.2, Color::new(border.r, border.g, border.b, 0.65));
    // Crisp 80s corner accents
    let tick = 8.0_f32.min(w * 0.2).min(h * 0.2);
    let hi = Color::new(border.r, border.g, border.b, 0.95);
    draw_line(x, y, x + tick, y, 2.2, hi);
    draw_line(x, y, x, y + tick, 2.2, hi);
    draw_line(x + w - tick, y, x + w, y, 2.2, hi);
    draw_line(x + w, y, x + w, y + tick, 2.2, hi);
    draw_line(x, y + h, x + tick, y + h, 2.2, hi);
    draw_line(x, y + h - tick, x, y + h, 2.2, hi);
    draw_line(x + w - tick, y + h, x + w, y + h, 2.2, hi);
    draw_line(x + w, y + h - tick, x + w, y + h, 2.2, hi);
}

/// Live 16-bar neon darksynth equalizer & soundtrack widget (adaptive, never clips!).
pub fn draw_synth_hud_bar(x: f32, y: f32, w: f32, h: f32, audio: &AudioTelemetry) {
    let border = if audio.muted {
        Color::new(0.45, 0.48, 0.56, 0.8)
    } else {
        lerp_color(
            Color::new(0.24, 0.86, 0.98, 1.0),
            Color::new(1.0, 0.20, 0.62, 1.0),
            audio.kick_env,
        )
    };
    draw_arcade_panel(x, y, w, h, border, 0.90);

    // Beat pulse LED
    let led_col = if audio.muted {
        DARKGRAY
    } else {
        Color::new(1.0, 0.18 + audio.kick_env * 0.65, 0.55 + audio.snare_env * 0.4, 1.0)
    };
    draw_rectangle(x + 9.0, y + 8.0, 8.0, 8.0, led_col);

    let mode_tag = if audio.muted {
        "MUTE"
    } else if audio.hardware_active {
        "PCM"
    } else {
        "SYNC"
    };
    let header = format!(
        "{} [{} {:>2.0}%]",
        audio.track.short_name(),
        mode_tag,
        audio.volume * 100.0
    );
    draw_text(&header, x + 22.0, y + 17.0, 13.5, WHITE);

    // 16 bouncing pixel EQ bars
    let eq_x = x + 10.0;
    let eq_y = y + 23.0;
    let eq_w = (w - 20.0).max(64.0);
    let eq_h = (h - 36.0).max(12.0);
    let bar_slot = eq_w / 16.0;
    let bar_w = (bar_slot - 2.0).max(2.0);
    for i in 0..16 {
        let lvl = if audio.muted { 0.06 } else { audio.bars[i].clamp(0.06, 1.0) };
        let bh = (lvl * eq_h).max(2.0);
        let bx = eq_x + i as f32 * bar_slot;
        let by = eq_y + eq_h - bh;
        let frac = i as f32 / 15.0;
        let col = if frac < 0.45 {
            lerp_color(Color::new(0.18, 0.92, 1.0, 0.95), Color::new(0.68, 0.30, 1.0, 0.95), frac / 0.45)
        } else {
            lerp_color(Color::new(0.68, 0.30, 1.0, 0.95), Color::new(1.0, 0.22, 0.60, 0.95), (frac - 0.45) / 0.55)
        };
        draw_rectangle(bx, by, bar_w, bh, col);
        draw_rectangle(bx, by, bar_w, 2.0, WHITE);
    }
    draw_text(
        "F7 TRACK  |  F8 MUTE  |  [ / ] VOL",
        x + 10.0,
        y + h - 4.0,
        12.5,
        Color::new(0.65, 0.78, 0.92, 0.90),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_particles_advance_under_gravity_and_expire() {
        let mut fx = ArcadeFx::new(42);
        fx.spawn_burst(
            V2::new(1.0e8, 0.0),
            V2::default(),
            40,
            1000.0,
            5000.0,
            SKYBLUE,
            MAGENTA,
            2.0,
            4.0,
            0.5,
            1.0,
        );
        assert_eq!(fx.particles.len(), 40);
        for _ in 0..10 {
            fx.tick(0.03, Some((V2::default(), 1.0e20)));
        }
        assert!(fx.particles.len() <= 40);
        for _ in 0..30 {
            fx.tick(0.05, Some((V2::default(), 1.0e20)));
        }
        assert!(fx.particles.is_empty());
    }

    #[test]
    fn hitstop_and_combo_track_cleanly() {
        let mut fx = ArcadeFx::new(7);
        fx.register_combo_hit(V2::default(), "4.6 EJ!".into(), GOLD);
        fx.register_combo_hit(V2::default(), "4.6 EJ!".into(), GOLD);
        fx.register_combo_hit(V2::default(), "4.6 EJ!".into(), GOLD);
        assert_eq!(fx.combo_count, 3);
        assert!(fx.popups.last().unwrap().text.contains("x3"));
        fx.trigger_hitstop(0.05, MAGENTA, 0.35);
        assert!(fx.tick(0.02, None));
        assert!(!fx.tick(0.05, None));
    }
}
