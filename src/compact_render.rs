//! Volumetric procedural 3D astrophysics renderer for colliding neutron stars,
//! colliding electron-degenerate white dwarfs, and Kerr black holes eating stars.
//!
//! Renders SPH fluid parcels as multi-layer soft radial Gaussian splats via
//! GPU-batched indexed Macroquad meshes, with relativistic Kerr shadow/photon-ring
//! lensing, Doppler beaming, collimated polar accretion jets, quadrupolar GW
//! spacetime ripples, live LIGO-style chirp / TDE feeding oscillographs, and
//! a unified Electron-Star + Neutron-Star + Black-Hole mass-radius diagram.

use crate::arcade_fx::{draw_arcade_panel, draw_synth_hud_bar};
use crate::compact_hydro::{CompactEos, CompactMergerSim, CompactScenario, HydroParticle};
use crate::neutron_star::{tov_mass_radius_sequence, NeutronStarEos};
use crate::physics::{C_SI, G_SI, SOLAR_MASS_KG};
use crate::sph3::V3;
use crate::synth_audio::AudioTelemetry;
use crate::threaded_fx::{PointLight, ThreadedFxRenderer};
use crate::wave_field::GravityWell;
use crate::white_dwarf::{solve_hydrostatic, DegenerateElectrons};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use std::f64::consts::PI;

const ADDITIVE_VERT: &str = "#version 100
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

const ADDITIVE_FRAG: &str = "#version 100
precision lowp float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    vec4 tex = texture2D(Texture, uv);
    gl_FragColor = vec4(tex.rgb * color.rgb, tex.a * color.a);
}
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderPalette {
    ThermalBlackbody,
    DensityLog,
    DopplerVelocity,
    StarProvenance,
}

impl RenderPalette {
    pub fn next(self) -> Self {
        match self {
            Self::ThermalBlackbody => Self::DensityLog,
            Self::DensityLog => Self::DopplerVelocity,
            Self::DopplerVelocity => Self::StarProvenance,
            Self::StarProvenance => Self::ThermalBlackbody,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ThermalBlackbody => "THERMAL BLACKBODY",
            Self::DensityLog => "LOG DENSITY",
            Self::DopplerVelocity => "DOPPLER VELOCITY",
            Self::StarProvenance => "STAR MIXING",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OrbitCamera3D {
    /// Azimuth around +Z orbital normal (radians).
    pub yaw: f32,
    /// Elevation angle from orbital XY plane (0 = edge-on, PI/2 = top-down).
    pub pitch: f32,
    /// Zoom multiplier (1.0 fits sim.view_radius_m cleanly inside screen half-height).
    pub zoom: f32,
    pub auto_orbit: bool,
}

impl OrbitCamera3D {
    pub fn for_scenario(sc: CompactScenario) -> Self {
        match sc {
            CompactScenario::BinaryNeutronStarMerger => Self {
                yaw: 0.35,
                pitch: 0.92,
                zoom: 1.05,
                auto_orbit: false,
            },
            CompactScenario::WhiteDwarfSuperShotgun => Self {
                yaw: 0.25,
                pitch: 1.08,
                zoom: 1.0,
                auto_orbit: false,
            },
            CompactScenario::ElectronStarBinaryMerger => Self {
                yaw: 0.40,
                pitch: 0.96,
                zoom: 1.0,
                auto_orbit: false,
            },
            CompactScenario::BlackHoleEatingWhiteDwarf => Self {
                yaw: 0.22,
                pitch: 0.72,
                zoom: 1.08,
                auto_orbit: false,
            },
            CompactScenario::BlackHoleEatingNeutronStar => Self {
                yaw: 0.28,
                pitch: 0.68,
                zoom: 1.08,
                auto_orbit: false,
            },
            CompactScenario::BlackHoleEatingSunStar => Self {
                yaw: 0.18,
                pitch: 0.74,
                zoom: 1.05,
                auto_orbit: false,
            },
        }
    }

    /// Transform world 3D vector into camera space `(right, up, depth_toward_viewer)`.
    #[inline]
    pub fn world_to_cam(&self, v: V3) -> (f64, f64, f64) {
        let cy = (self.yaw as f64).cos();
        let sy = (self.yaw as f64).sin();
        let x1 = v.x * cy - v.y * sy;
        let y1 = v.x * sy + v.y * cy;
        let z1 = v.z;

        let cp = (self.pitch as f64).cos();
        let sp = (self.pitch as f64).sin();
        // Pitch rotates Y/Z so pitch=PI/2 looks straight down +Z onto the XY orbital plane,
        // while pitch=0 views the orbital plane edge-on (Gargantua style!).
        let up = y1 * sp + z1 * cp;
        let depth = -y1 * cp + z1 * sp;
        (x1, up, depth)
    }

    /// Project a 3D world coordinate into `(screen_xy, depth_toward_viewer, px_per_m)`.
    #[inline]
    pub fn project(
        &self,
        pos_m: V3,
        center_m: V3,
        view_radius_m: f64,
        origin_px: Vec2,
        half_h_px: f32,
    ) -> (Vec2, f32, f32) {
        let (rx, uy, dz) = self.world_to_cam(pos_m - center_m);
        let base_scale = (half_h_px as f64 * self.zoom as f64) / view_radius_m.max(1.0);
        // Subtle perspective depth factor for authentic 3D parallax without distortion
        let cam_dist = view_radius_m * 4.4 / (self.zoom as f64).max(0.25);
        let persp = (cam_dist / (cam_dist - dz).max(cam_dist * 0.25)).clamp(0.45, 2.2);
        let px_per_m = base_scale * persp;
        let sx = origin_px.x + (rx * px_per_m) as f32;
        let sy = origin_px.y - (uy * px_per_m) as f32;
        (vec2(sx, sy), dz as f32, px_per_m as f32)
    }
}

/// Precomputed reference Mass-Radius curves for the HUD scientific panel.
pub struct CompactMrCurves {
    /// `(M_sun, R_m)` points along the Chandrasekhar cold electron-degenerate WD branch.
    pub wd_curve: Vec<(f64, f64)>,
    /// `(M_sun, R_m)` points along the GR TOV SLy4 neutron-star branch.
    pub ns_curve: Vec<(f64, f64)>,
}

impl CompactMrCurves {
    pub fn compute() -> Self {
        let e = DegenerateElectrons::new(2.0).unwrap();
        let mut wd_curve = Vec::with_capacity(28);
        for i in 0..28 {
            let rho = 10_f64.powf(7.4 + (i as f64 / 27.0) * 4.8);
            if let Some(p) = solve_hydrostatic(rho, e, 25_000.0) {
                wd_curve.push((p.mass_solar(), p.radius_m));
            }
        }
        let ns_seq = tov_mass_radius_sequence(NeutronStarEos::NuclearSly, 26);
        let ns_curve = ns_seq
            .into_iter()
            .map(|p| (p.mass_solar(), p.radius_m))
            .collect();
        Self { wd_curve, ns_curve }
    }
}

/// GPU textures & state for volumetric SPH procedural animation rendering +
/// multi-threaded dynamic lighting, wave-front PDE, and spacetime ripples.
pub struct CompactRenderer {
    pub glow_tex: Texture2D,
    pub additive_mat: Option<Material>,
    pub mr_curves: CompactMrCurves,
    pub fx: ThreadedFxRenderer,
    pub palette: RenderPalette,
    pub show_hud: bool,
    pub show_ripples: bool,
    pub time_ui_s: f32,
    prev_burn_frac: f64,
    prev_accreted: usize,
    wave_emit_accum: f32,
}

impl CompactRenderer {
    pub fn new() -> Self {
        let glow_tex = build_radial_glow_texture(64);
        let additive_mat = load_material(
            ShaderSource::Glsl {
                vertex: ADDITIVE_VERT,
                fragment: ADDITIVE_FRAG,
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
        let mr_curves = CompactMrCurves::compute();
        let fx = ThreadedFxRenderer::new(208, 118);
        Self {
            glow_tex,
            additive_mat,
            mr_curves,
            fx,
            palette: RenderPalette::ThermalBlackbody,
            show_hud: true,
            show_ripples: true,
            time_ui_s: 0.0,
            prev_burn_frac: 0.0,
            prev_accreted: 0,
            wave_emit_accum: 0.0,
        }
    }

    pub fn reset_fx(&mut self) {
        self.fx.core.clear_all();
        self.prev_burn_frac = 0.0;
        self.prev_accreted = 0;
        self.wave_emit_accum = 0.0;
    }

    /// Manually inject a relativistic shock-wave ring & lit spark burst (key `P`).
    pub fn trigger_test_wave_pulse(&mut self, sim: &CompactMergerSim) {
        let (cx, cy) = if self.show_hud { (0.455, 0.525) } else { (0.50, 0.50) };
        let col = if sim.black_hole.is_some() {
            [0.32, 0.88, 1.0]
        } else {
            [1.0, 0.36, 0.86]
        };
        self.fx.core.waves.inject_ring_wave(cx, cy, 8.0, 2.4, 2.8, col);
        self.fx.core.spawn_lit_burst(cx, cy, 0.0, 0.0, 140, 0.12, 0.38, col, 4.2, 1.6, 0.45, 0.8);
    }

    /// Synchronize multi-threaded dynamic point lights, Kerr/star gravity wells, retarded
    /// quadrupolar GW spacetime ripples, shock wave fronts, and lit plasma sparks from `sim`.
    pub fn sync_and_step_fx(
        &mut self,
        sim: &CompactMergerSim,
        cam: &OrbitCamera3D,
        dt_real: f32,
    ) {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let origin = if self.show_hud {
            vec2(sw * 0.455, sh * 0.525)
        } else {
            vec2(sw * 0.50, sh * 0.50)
        };
        let half_h = (sh * 0.44).max(160.0);

        let center_m = sim
            .black_hole
            .map(|b| b.pos_m)
            .unwrap_or_else(|| {
                let mut m = 0.0;
                let mut c = V3::default();
                for p in &sim.particles {
                    if p.alive {
                        m += p.mass_kg;
                        c += p.pos_m * p.mass_kg;
                    }
                }
                if m > 0.0 { c / m } else { V3::default() }
            });

        self.fx.core.clear_frame_sources();
        let proj_norm = |wpos: V3| -> (f32, f32) {
            let (px, _, _) = cam.project(wpos, center_m, sim.view_radius_m, origin, half_h);
            (px.x / sw, px.y / sh)
        };

        // 1. Gravity wells & core lights from Black Hole OR Binary Star COMs
        if let Some(bh) = sim.black_hole {
            let (bnx, bny) = proj_norm(bh.pos_m);
            let feed = (bh.eddington_ratio.ln_1p() as f32 * 0.25).clamp(0.0, 1.4);
            self.fx.core.add_gravity_well(GravityWell {
                nx: bnx,
                ny: bny,
                strength: 0.055,
                spin: bh.spin as f32,
                core_r: 0.045,
            });
            // Blazing golden-amber Kerr photon ring light (balanced to preserve accretion filament color)
            self.fx.core.add_light(PointLight {
                nx: bnx,
                ny: bny,
                radius: 0.24,
                intensity: 0.65 + 0.35 * feed,
                color: [1.0, 0.68, 0.28],
            });
            // Twin polar jet lights when actively feeding
            if bh.accreted_count > 0 || bh.eddington_ratio > 0.02 {
                let jet_len = sim.view_radius_m * 0.42;
                for sign in [-1.0_f64, 1.0_f64] {
                    let (jnx, jny) = proj_norm(bh.pos_m + V3::new(0.0, 0.0, sign * jet_len));
                    self.fx.core.add_light(PointLight {
                        nx: jnx,
                        ny: jny,
                        radius: 0.18,
                        intensity: 0.45 + 0.28 * feed,
                        color: [0.32, 0.84, 1.0],
                    });
                }
            }
            // Inject horizon accretion shock wave & glowing embers on new mass capture!
            if bh.accreted_count > self.prev_accreted {
                let delta = (bh.accreted_count - self.prev_accreted).min(12) as f32;
                self.fx.core.waves.inject_ring_wave(
                    bnx,
                    bny,
                    6.5,
                    2.0,
                    (1.1 + 0.22 * delta).min(2.6),
                    [1.0, 0.52, 0.22],
                );
                self.fx.core.spawn_orbital_sparks(
                    bnx,
                    bny,
                    0.075,
                    0.20,
                    0.18,
                    (delta as usize * 8).min(56),
                    [0.45, 0.88, 1.0],
                );
            }
            self.prev_accreted = bh.accreted_count;

            // Maintain swirling lit accretion corona sparks strictly OUTSIDE the event horizon shadow!
            if self.fx.core.particles.len() < 360 {
                let col = match sim.scenario {
                    CompactScenario::BlackHoleEatingNeutronStar => [0.78, 0.35, 1.0],
                    CompactScenario::BlackHoleEatingWhiteDwarf => [0.42, 0.84, 1.0],
                    _ => [1.0, 0.64, 0.22],
                };
                self.fx.core.spawn_orbital_sparks(bnx, bny, 0.078, 0.25, 0.15, 14, col);
            }
        } else {
            // Binary compact star gravity wells (both stars dimple & swirl spacetime!)
            let mut m = [0.0_f64; 2];
            let mut c = [V3::default(); 2];
            for p in &sim.particles {
                if p.alive {
                    let s = (p.star_id as usize).min(1);
                    m[s] += p.mass_kg;
                    c[s] += p.pos_m * p.mass_kg;
                }
            }
            for s in 0..2 {
                if m[s] > 0.0 {
                    let (snx, sny) = proj_norm(c[s] / m[s]);
                    self.fx.core.add_gravity_well(GravityWell {
                        nx: snx,
                        ny: sny,
                        strength: 0.026,
                        spin: if s == 0 { 0.45 } else { 0.35 },
                        core_r: 0.042,
                    });
                    let col = match sim.eos {
                        CompactEos::NeutronNuclear { .. } => {
                            if s == 0 { [0.35, 0.82, 1.0] } else { [1.0, 0.36, 0.78] }
                        }
                        _ => {
                            if s == 0 { [0.42, 0.84, 1.0] } else { [1.0, 0.76, 0.36] }
                        }
                    };
                    self.fx.core.add_light(PointLight {
                        nx: snx,
                        ny: sny,
                        radius: 0.22,
                        intensity: 0.68,
                        color: col,
                    });
                }
            }
        }

        // 2. Sample up to 6 well-separated hot / burning SPH fluid hotspots as dynamic PointLights
        //    (spatial spacing prevents stacked lights from washing out merged plasma cores to white!)
        let mut hot_indices: Vec<(usize, f64)> = Vec::new();
        let stride = (sim.particles.len() / 64).max(1);
        for (i, p) in sim.particles.iter().enumerate().step_by(stride) {
            if p.alive {
                let score = p.temp_k * (1.0 + 6.0 * p.burn_frac);
                hot_indices.push((i, score));
            }
        }
        hot_indices.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut added_hot = 0usize;
        for &(idx, _) in &hot_indices {
            if added_hot >= 6 {
                break;
            }
            let p = &sim.particles[idx];
            let (lnx, lny) = proj_norm(p.pos_m);
            let too_close = self.fx.core.lights.iter().any(|l| {
                let dx = l.nx - lnx;
                let dy = l.ny - lny;
                dx * dx + dy * dy < 0.055 * 0.055
            });
            if too_close {
                continue;
            }
            let col = if p.burn_frac > 0.05 {
                [0.72, 0.96, 1.0]
            } else {
                match sim.eos {
                    CompactEos::NeutronNuclear { .. } => [0.95, 0.42, 0.82],
                    CompactEos::ElectronDegenerate { .. } => [0.45, 0.82, 1.0],
                    CompactEos::PolytropeThermal { .. } => [1.0, 0.68, 0.24],
                }
            };
            self.fx.core.add_light(PointLight {
                nx: lnx,
                ny: lny,
                radius: 0.14,
                intensity: 0.26 + 0.30 * (p.burn_frac as f32),
                color: col,
            });
            added_hot += 1;
        }

        // 3. Push live retarded quadrupolar Gravitational-Wave state into SpacetimeRippleField!
        let (src_nx, src_ny) = proj_norm(center_m);
        let peak_h = sim.diag.gw_peak_strain.max(1e-30);
        let hp_norm = (sim.diag.gw_h_plus / peak_h) as f32;
        let hx_norm = (sim.diag.gw_h_cross / peak_h) as f32;
        // Map physical GW frequency (0.05 Hz WD to 2000 Hz NS) cleanly to visible ripple frequency
        let vis_omega = if sim.black_hole.is_some() {
            6.5 + (sim.diag.max_speed_over_c as f32 * 8.0)
        } else {
            (4.5 + (sim.diag.gw_freq_hz.ln_1p() as f32) * 1.45).clamp(4.5, 18.0)
        };
        let drive_amp = if sim.black_hole.is_some() { 0.72 } else { 1.15 };
        self.fx.core.spacetime.push_gw_state(
            dt_real,
            src_nx,
            src_ny,
            hp_norm * drive_amp,
            hx_norm * drive_amp,
            vis_omega,
        );

        // 4. Trigger physical 2D wave-equation shock fronts on Type Ia C/O ignition & hot merger shocks!
        let burn_delta = (sim.diag.mean_burn_frac - self.prev_burn_frac).max(0.0);
        if burn_delta > 0.015 {
            self.fx.core.waves.inject_ring_wave(
                src_nx,
                src_ny,
                6.0,
                2.6,
                (1.6 + burn_delta as f32 * 14.0).min(3.5),
                [0.68, 0.96, 1.0],
            );
            self.fx.core.spawn_lit_burst(
                src_nx,
                src_ny,
                0.0,
                0.0,
                110,
                0.10,
                0.42,
                [0.82, 0.96, 1.0],
                4.2,
                1.8,
                0.42,
                0.45,
            );
        }
        self.prev_burn_frac = sim.diag.mean_burn_frac;

        self.wave_emit_accum += dt_real;
        if self.wave_emit_accum >= 0.22 {
            self.wave_emit_accum = 0.0;
            let shock_hot = match sim.eos {
                CompactEos::NeutronNuclear { .. } => sim.diag.peak_temp_k > 4.0e9,
                CompactEos::ElectronDegenerate { .. } => sim.diag.peak_temp_k > 4.0e8,
                CompactEos::PolytropeThermal { .. } => sim.diag.peak_temp_k > 9.0e6,
            };
            if shock_hot {
                let wcol = match sim.eos {
                    CompactEos::NeutronNuclear { .. } => [1.0, 0.34, 0.78],
                    CompactEos::ElectronDegenerate { .. } => [0.32, 0.86, 1.0],
                    CompactEos::PolytropeThermal { .. } => [1.0, 0.66, 0.22],
                };
                self.fx.core.waves.inject_ring_wave(src_nx, src_ny, 6.0, 2.2, 1.45, wcol);
                if self.fx.core.particles.len() < 900 {
                    self.fx.core.spawn_lit_burst(
                        src_nx,
                        src_ny,
                        0.0,
                        0.0,
                        36,
                        0.07,
                        0.28,
                        wcol,
                        3.4,
                        1.7,
                        0.38,
                        0.85,
                    );
                }
            }
        }

        // 5. Run all 4 parallel CPU passes & stream shaded texture to GPU!
        self.fx.update_and_upload(dt_real, sw, sh);
    }

    pub fn draw(
        &self,
        sim: &CompactMergerSim,
        cam: &OrbitCamera3D,
        audio: &AudioTelemetry,
        paused: bool,
        sim_rate_mult: f64,
        in_game_embed: bool,
    ) {
        let sw = screen_width();
        let sh = screen_height();
        let origin = if self.show_hud {
            vec2(sw * 0.455, sh * 0.525)
        } else {
            vec2(sw * 0.50, sh * 0.50)
        };
        let half_h = (sh * 0.44).max(160.0);

        // 1. Deep cosmic background + subtle starfield + smooth radial nebula glow (zero horizontal banding!)
        draw_cosmic_backdrop(sw, sh, &self.glow_tex, sim.scenario, cam, audio, self.time_ui_s);

        // Camera anchor: BH position if present, otherwise system COM (kept near origin)
        let center_m = sim
            .black_hole
            .map(|b| b.pos_m)
            .unwrap_or_else(|| {
                let mut m = 0.0;
                let mut c = V3::default();
                for p in &sim.particles {
                    if p.alive {
                        m += p.mass_kg;
                        c += p.pos_m * p.mass_kg;
                    }
                }
                if m > 0.0 { c / m } else { V3::default() }
            });

        // 2. Multi-threaded Warped Spacetime Geodesic Lattice + Volumetric Lighting + Specular Wave Fronts!
        self.fx.draw_backdrop_field(sw, sh);
        if self.show_ripples {
            if sim.black_hole.is_some() {
                draw_tidal_reference_rings(sim, cam, center_m, origin, half_h);
            } else {
                draw_gw_spacetime_ripples(sim, cam, center_m, origin, half_h, self.time_ui_s);
            }
        }

        // 3. Project all alive SPH fluid parcels & sort back-to-front by camera depth
        let mut projected: Vec<(usize, Vec2, f32, f32, f32)> =
            Vec::with_capacity(sim.particles.len());
        let mut log_rho_max = f64::NEG_INFINITY;
        for p in &sim.particles {
            if p.alive && p.rho_kg_m3 > 0.0 {
                log_rho_max = log_rho_max.max(p.rho_kg_m3.log10());
            }
        }
        if !log_rho_max.is_finite() {
            log_rho_max = 10.0;
        }
        for (i, p) in sim.particles.iter().enumerate() {
            if !p.alive {
                continue;
            }
            let (pos_px, dz, px_per_m) =
                cam.project(p.pos_m, center_m, sim.view_radius_m, origin, half_h);
            // Line-of-sight velocity component toward viewer (for Doppler shift / beaming)
            let (_, _, v_los) = cam.world_to_cam(p.vel_m_s);
            let beta_los = (v_los / C_SI) as f32;
            projected.push((i, pos_px, dz, px_per_m, beta_los));
        }
        projected.sort_by(|a, b| a.2.total_cmp(&b.2));

        let bh_depth = sim
            .black_hole
            .map(|b| cam.project(b.pos_m, center_m, sim.view_radius_m, origin, half_h).1)
            .unwrap_or(f32::NEG_INFINITY);

        // Split back-side vs front-side particles around the black hole shadow plane!
        let split_idx = if sim.black_hole.is_some() {
            projected.partition_point(|item| item.2 < bh_depth)
        } else {
            projected.len()
        };

        // 4. Draw back-side volumetric fluid splats
        self.draw_sph_batch(sim, &projected[..split_idx], log_rho_max);

        // 5. Draw relativistic Kerr black hole (gravitationally lensed halo, shadow, photon ring, polar jets!)
        if let Some(bh) = sim.black_hole {
            self.draw_relativistic_black_hole(sim, bh, cam, center_m, origin, half_h, audio);
        }

        // 6. Draw front-side volumetric fluid splats passing cleanly in front of BH shadow
        if split_idx < projected.len() {
            self.draw_sph_batch(sim, &projected[split_idx..], log_rho_max);
        }

        // 6.5 Dynamically lit multi-threaded sparks & wave-advected embers (masked outside BH horizon shadow!)
        let bh_mask = sim.black_hole.map(|bh| {
            let (bh_px, _, px_per_m) =
                cam.project(bh.pos_m, center_m, sim.view_radius_m, origin, half_h);
            let rs_px = (bh.schwarzschild_radius_m() as f32 * px_per_m).max(11.0);
            let shadow_r = (rs_px * 1.35).clamp(15.0, 56.0);
            (bh_px, shadow_r * 1.02)
        });
        self.fx.draw_lit_particles_masked(sw, sh, bh_mask);

        // 7. Scientific telemetry HUD, GW chirp / TDE feeding curve, and unified M-R diagram
        if self.show_hud {
            self.draw_hud(sim, cam, audio, paused, sim_rate_mult, in_game_embed);
        } else {
            // Minimal unobtrusive corner watermark in clean cinematic mode
            draw_text(
                &format!(
                    "{}  |  t = {}  |  [H] SHOW HUD",
                    sim.scenario.short_label(),
                    format_sim_time(sim.diag.time_s)
                ),
                16.0,
                sh - 14.0,
                14.0,
                Color::new(0.75, 0.85, 0.98, 0.72),
            );
        }
    }

    fn draw_sph_batch(
        &self,
        sim: &CompactMergerSim,
        items: &[(usize, Vec2, f32, f32, f32)],
        log_rho_max: f64,
    ) {
        if items.is_empty() {
            return;
        }
        if let Some(mat) = &self.additive_mat {
            gl_use_material(mat);
        }
        // Build 3-layer volumetric Gaussian splat meshes in small chunks (<= 2,400 verts)
        // so Macroquad never exceeds its internal drawcall buffer!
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

        let push_quad = |cx: f32, cy: f32, r: f32, col: Color, verts: &mut Vec<Vertex>, idxs: &mut Vec<u16>| {
            let b = verts.len() as u16;
            verts.push(Vertex::new(cx - r, cy - r, 0.0, 0.0, 0.0, col));
            verts.push(Vertex::new(cx + r, cy - r, 0.0, 1.0, 0.0, col));
            verts.push(Vertex::new(cx + r, cy + r, 0.0, 1.0, 1.0, col));
            verts.push(Vertex::new(cx - r, cy + r, 0.0, 0.0, 1.0, col));
            idxs.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        };

        // Calibrated additive optical depth: rich colored filaments & Kelvin-Helmholtz swirls
        // inside dense merged cores without clipping into a flat white blob!
        let depth_scale = (450.0_f32 / (sim.particles.len().max(128) as f32)).sqrt().clamp(0.45, 1.20);

        for &(idx, pos_px, _dz, px_per_m, beta_los) in items {
            if verts.len() + 12 >= 2_400 {
                flush(&mut verts, &mut idxs, &self.glow_tex);
            }
            let p = &sim.particles[idx];
            let base_r = (p.h_m as f32 * px_per_m * 1.28).clamp(3.2, 34.0);
            let (mut halo_col, mut mid_col, mut core_col) =
                particle_colors(p, sim.eos, sim.scenario, self.palette, log_rho_max, beta_los);
            if self.additive_mat.is_some() {
                halo_col.a *= 0.16 * depth_scale;
                mid_col.a *= 0.17 * depth_scale;
                core_col.a *= 0.19 * depth_scale;
            }

            // Outer smooth SPH kernel overlap halo
            push_quad(pos_px.x, pos_px.y, base_r * 1.72, halo_col, &mut verts, &mut idxs);
            // Mid luminous fluid body
            push_quad(pos_px.x, pos_px.y, base_r * 0.85, mid_col, &mut verts, &mut idxs);
            // Incandescent hot core / shock highlight
            if core_col.a > 0.015 {
                push_quad(pos_px.x, pos_px.y, base_r * 0.36, core_col, &mut verts, &mut idxs);
            }
        }
        flush(&mut verts, &mut idxs, &self.glow_tex);
        if self.additive_mat.is_some() {
            gl_use_default_material();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_relativistic_black_hole(
        &self,
        sim: &CompactMergerSim,
        bh: crate::compact_hydro::BlackHoleBody,
        cam: &OrbitCamera3D,
        center_m: V3,
        origin: Vec2,
        half_h: f32,
        audio: &AudioTelemetry,
    ) {
        let (bh_px, _dz, px_per_m) =
            cam.project(bh.pos_m, center_m, sim.view_radius_m, origin, half_h);
        let rs_px = (bh.schwarzschild_radius_m() as f32 * px_per_m).max(11.0);
        // Relativistic photon shadow radius = sqrt(27)/2 * r_s ≈ 2.598 r_s (clamped visually)
        let shadow_r = (rs_px * 1.35).clamp(15.0, 56.0);
        let pulse = 1.0 + audio.kick_env * 0.08 + (bh.eddington_ratio.ln_1p() as f32 * 0.05).min(0.25);

        // 1. Gravitational-lensing Einstein glow + Gargantua-style warped accretion halo!
        let glow_r = shadow_r * 3.4 * pulse;
        let feed_boost = (0.35 + (bh.eddington_ratio.ln_1p() as f32) * 0.22).clamp(0.35, 1.0);
        draw_texture_ex(
            &self.glow_tex,
            bh_px.x - glow_r,
            bh_px.y - glow_r,
            Color::new(1.0, 0.52, 0.18, 0.28 * feed_boost),
            DrawTextureParams {
                dest_size: Some(vec2(glow_r * 2.0, glow_r * 2.0)),
                ..Default::default()
            },
        );

        // Upper & lower lensed photon-sphere warp arcs (emulating light bent over the poles!)
        let tilt_vis = (1.0 - (cam.pitch.sin().abs())).clamp(0.15, 1.0);
        for side in [-1.0_f32, 1.0_f32] {
            let segs = 28;
            for k in 0..segs {
                let t0 = k as f32 / segs as f32;
                let t1 = (k + 1) as f32 / segs as f32;
                let a0 = std::f32::consts::PI * (0.10 + 0.80 * t0);
                let a1 = std::f32::consts::PI * (0.10 + 0.80 * t1);
                let r_arc = shadow_r * (1.28 + 0.22 * tilt_vis);
                let p0 = vec2(bh_px.x - a0.cos() * r_arc, bh_px.y + side * a0.sin() * r_arc * 0.92);
                let p1 = vec2(bh_px.x - a1.cos() * r_arc, bh_px.y + side * a1.sin() * r_arc * 0.92);
                // Relativistic Doppler beaming: prograde approaching left side glows white-blue/gold!
                let doppler = (0.55 + 0.45 * (1.0 - t0)).clamp(0.25, 1.0);
                let col = Color::new(
                    1.0 * doppler,
                    (0.72 + 0.24 * doppler) * doppler,
                    (0.35 + 0.55 * doppler) * doppler,
                    (0.42 + 0.35 * feed_boost) * (1.0 - (2.0 * t0 - 1.0).powi(4)),
                );
                draw_line(p0.x, p0.y, p1.x, p1.y, 2.4 + 1.5 * feed_boost, col);
            }
        }

        // 2. Spinning Kerr Ergosphere frame-dragging swirls
        let spin_phase = self.time_ui_s * (2.6 + bh.spin.abs() as f32 * 4.5);
        for arm in 0..4 {
            let base_ang = spin_phase + arm as f32 * (std::f32::consts::TAU * 0.25);
            for s in 0..8 {
                let u0 = s as f32 / 8.0;
                let u1 = (s + 1) as f32 / 8.0;
                let r0 = shadow_r * (1.12 + 0.95 * u0);
                let r1 = shadow_r * (1.12 + 0.95 * u1);
                let th0 = base_ang - u0 * 1.1;
                let th1 = base_ang - u1 * 1.1;
                let q0 = vec2(bh_px.x + th0.cos() * r0, bh_px.y + th0.sin() * r0 * cam.pitch.sin().abs().max(0.32));
                let q1 = vec2(bh_px.x + th1.cos() * r1, bh_px.y + th1.sin() * r1 * cam.pitch.sin().abs().max(0.32));
                draw_line(
                    q0.x,
                    q0.y,
                    q1.x,
                    q1.y,
                    1.3,
                    Color::new(0.72, 0.38, 1.0, 0.28 * (1.0 - u0)),
                );
            }
        }

        // 3. Relativistic Polar Accretion Jets (collimated synchrotron beam + live plasma knots!)
        let jet_len_m = sim.view_radius_m * (0.28 + 0.65 * feed_boost as f64);
        for sign in [-1.0_f64, 1.0_f64] {
            let tip_m = bh.pos_m + V3::new(0.0, 0.0, sign * jet_len_m);
            let (tip_px, _, _) = cam.project(tip_m, center_m, sim.view_radius_m, origin, half_h);
            let jet_vis = (0.20 + 0.72 * feed_boost).clamp(0.18, 0.95);
            if bh.accreted_count > 0 || bh.eddington_ratio > 0.01 {
                draw_line(
                    bh_px.x,
                    bh_px.y,
                    tip_px.x,
                    tip_px.y,
                    6.5,
                    Color::new(0.35, 0.62, 1.0, 0.16 * jet_vis),
                );
                draw_line(
                    bh_px.x,
                    bh_px.y,
                    tip_px.x,
                    tip_px.y,
                    2.2,
                    Color::new(0.78, 0.94, 1.0, 0.55 * jet_vis),
                );
            }
        }
        for knot in &sim.jet_knots {
            let (kp, _, _) = cam.project(knot.pos_m, center_m, sim.view_radius_m, origin, half_h);
            let life = (1.0 - (knot.age_s / knot.max_age_s) as f32).clamp(0.0, 1.0);
            let kr = (4.5 + 8.5 * (1.0 - life)) * knot.intensity;
            draw_texture_ex(
                &self.glow_tex,
                kp.x - kr,
                kp.y - kr,
                Color::new(0.55, 0.86, 1.0, 0.75 * life * knot.intensity),
                DrawTextureParams {
                    dest_size: Some(vec2(kr * 2.0, kr * 2.0)),
                    ..Default::default()
                },
            );
        }

        // 4. Pitch-black Event Horizon Shadow + asymmetric Doppler-beamed Photon Ring
        draw_circle(bh_px.x, bh_px.y, shadow_r * 1.09, Color::new(1.0, 0.74, 0.30, 0.82));
        draw_circle(bh_px.x, bh_px.y, shadow_r * 1.03, Color::new(1.0, 0.95, 0.82, 0.95));
        draw_circle(bh_px.x, bh_px.y, shadow_r * 0.94, BLACK);
        // Prograde Doppler hot crescent on approaching limb
        for k in 0..14 {
            let a0 = std::f32::consts::FRAC_PI_2 + (k as f32 / 14.0) * std::f32::consts::PI;
            let a1 = std::f32::consts::FRAC_PI_2 + ((k + 1) as f32 / 14.0) * std::f32::consts::PI;
            let p0 = vec2(bh_px.x + a0.cos() * shadow_r * 1.02, bh_px.y + a0.sin() * shadow_r * 1.02);
            let p1 = vec2(bh_px.x + a1.cos() * shadow_r * 1.02, bh_px.y + a1.sin() * shadow_r * 1.02);
            let w = (1.0 - ((k as f32 - 7.0) / 7.0).powi(2)).max(0.0);
            draw_line(p0.x, p0.y, p1.x, p1.y, 2.8, Color::new(0.85, 0.96, 1.0, 0.85 * w));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_hud(
        &self,
        sim: &CompactMergerSim,
        cam: &OrbitCamera3D,
        audio: &AudioTelemetry,
        paused: bool,
        sim_rate_mult: f64,
        in_game_embed: bool,
    ) {
        let sw = screen_width();
        let sh = screen_height();

        // 1. Top-Left Title & Control Bar
        let right_w = 340.0_f32.min(sw * 0.31);
        let left_w = (sw - right_w - 34.0).max(380.0);
        draw_arcade_panel(12.0, 10.0, left_w, 86.0, Color::new(0.28, 0.78, 1.0, 0.82), 0.82);
        draw_text(&clip_str(sim.scenario.title(), left_w - 22.0, 18.0), 22.0, 32.0, 18.0, SKYBLUE);
        draw_text(
            &clip_str(sim.scenario.subtitle(), left_w - 22.0, 13.5),
            22.0,
            51.0,
            13.5,
            Color::new(0.95, 0.84, 0.56, 0.95),
        );
        let ctrl_line = if in_game_embed {
            "1-6 SCENARIO | SPACE PAUSE | Q/E RATE | WASD 3D CAM | V PALETTE | L LIGHT | O SPACETIME | P PULSE | H HUD | TAB GALAXY"
        } else {
            "1-6 SCENARIO | SPACE PAUSE | Q/E RATE | WASD 3D CAM | V PALETTE | L LIGHT | O SPACETIME | P PULSE | G GRAV | H HUD | R RESET"
        };
        draw_text(&clip_str(ctrl_line, left_w - 22.0, 12.0), 22.0, 71.0, 12.0, LIGHTGRAY);
        let st = self.fx.core.stats;
        draw_text(
            &clip_str(
                &format!(
                    "{} {:.2}x | {} | LIGHT:{} | THREADS:{} ({:.1}ms, {}L/{}P)",
                    if paused { "PAUSED" } else { "LIVE" },
                    sim_rate_mult,
                    self.palette.label(),
                    self.fx.core.lighting_mode.label(),
                    st.worker_threads,
                    st.total_ms,
                    st.active_lights,
                    st.active_particles,
                ),
                left_w - 22.0,
                12.4,
            ),
            22.0,
            88.0,
            12.4,
            if paused { GOLD } else { Color::new(0.45, 0.95, 0.72, 0.95) },
        );

        // 2. Top-Right Darksynth Audio EQ Bar
        let rx = sw - right_w - 12.0;
        draw_synth_hud_bar(rx, 10.0, right_w, 60.0, audio);

        // 3. Right-Mid Signal Plot: LIGO GW Strain Chirp OR Black Hole Feeding Curve!
        let plot_y = 78.0;
        let plot_h = 158.0;
        draw_arcade_panel(rx, plot_y, right_w, plot_h, Color::new(0.92, 0.32, 0.85, 0.78), 0.82);
        if sim.black_hole.is_some() {
            draw_accretion_plot(rx + 10.0, plot_y + 10.0, right_w - 20.0, plot_h - 20.0, sim);
        } else {
            draw_gw_strain_plot(rx + 10.0, plot_y + 10.0, right_w - 20.0, plot_h - 20.0, sim);
        }

        // 4. Right-Bottom Unified Compact-Star Mass-Radius Diagram (WD + NS + BH Horizon)
        let mr_y = plot_y + plot_h + 10.0;
        let mr_h = (sh - mr_y - 34.0).clamp(160.0, 240.0);
        if mr_y + mr_h < sh - 20.0 {
            draw_arcade_panel(rx, mr_y, right_w, mr_h, Color::new(0.32, 0.84, 0.98, 0.76), 0.82);
            draw_unified_mr_diagram(
                rx + 10.0,
                mr_y + 10.0,
                right_w - 20.0,
                mr_h - 20.0,
                &self.mr_curves,
                sim,
            );
        }

        // 5. Bottom-Left Live Physics & Conservation Telemetry
        let mut rows: Vec<(&str, String, Color)> = vec![
            ("SIM TIME", format_sim_time(sim.diag.time_s), WHITE),
            (
                "FLUID SPH",
                format!(
                    "{} / {} live (dt={})",
                    sim.diag.alive_particles,
                    sim.particles.len(),
                    format_sim_time(sim.diag.dt_s)
                ),
                SKYBLUE,
            ),
            ("PEAK RHO", format!("{:.2e} kg/m^3", sim.diag.peak_rho_kg_m3), GOLD),
            ("PEAK TEMP", format!("{:.2e} K", sim.diag.peak_temp_k), ORANGE),
            ("MAX SPEED", format!("{:.3} c", sim.diag.max_speed_over_c), Color::new(0.65, 0.92, 1.0, 1.0)),
        ];
        if let Some(bh) = sim.black_hole {
            rows.push((
                "KERR BH",
                format!(
                    "{:.1} Msun  a*={:.2}  r_s={}",
                    bh.mass_kg / SOLAR_MASS_KG,
                    bh.spin,
                    format_distance(bh.schwarzschild_radius_m())
                ),
                MAGENTA,
            ));
            rows.push((
                "ACCRETED",
                format!(
                    "{:.4} Msun ({} pcs)  L/Ledd={:.1e}",
                    bh.accreted_mass_kg / SOLAR_MASS_KG,
                    bh.accreted_count,
                    bh.eddington_ratio
                ),
                YELLOW,
            ));
            rows.push((
                "TIDAL BETA",
                format!(
                    "beta={:.2}  r_t={}",
                    sim.diag.tidal_beta,
                    format_distance(sim.diag.tidal_radius_m)
                ),
                SKYBLUE,
            ));
        } else {
            let freq_str = if sim.diag.gw_freq_hz < 10.0 {
                format!("{:.3} Hz", sim.diag.gw_freq_hz)
            } else {
                format!("{:.0} Hz", sim.diag.gw_freq_hz)
            };
            rows.push((
                "GW CHIRP",
                format!("f={}  h_pk={:.2e} (@40Mpc)", freq_str, sim.diag.gw_peak_strain),
                MAGENTA,
            ));
            if sim.diag.mean_burn_frac > 0.0 || matches!(sim.eos, CompactEos::ElectronDegenerate { allow_nuclear_burn: true, .. }) {
                rows.push((
                    "C/O IGNITION",
                    format!("{:.1}% burned (Type Ia proxy)", sim.diag.mean_burn_frac * 100.0),
                    if sim.diag.mean_burn_frac > 0.02 { YELLOW } else { LIGHTGRAY },
                ));
            } else {
                rows.push((
                    "SEPARATION",
                    format!(
                        "{}  (2.5PN {})",
                        format_distance(sim.diag.binary_separation_m),
                        if sim.diag.gw_inspiral_active { "ON" } else { "MERGED" }
                    ),
                    YELLOW,
                ));
            }
        }
        rows.push((
            "CONSERVE",
            format!(
                "dP={:.1e}  dL={:.1e}  dE={:.1e}",
                sim.diag.linear_momentum_err,
                sim.diag.angular_momentum_err,
                sim.diag.energy_rel_drift
            ),
            Color::new(0.62, 0.90, 0.75, 0.95),
        ));

        let row_h = 17.5_f32;
        let box_h = rows.len() as f32 * row_h + 14.0;
        let box_w = 342.0_f32;
        let start_y = (sh - box_h - 32.0).max(106.0);
        draw_arcade_panel(12.0, start_y - 6.0, box_w, box_h, Color::new(0.30, 0.56, 0.85, 0.75), 0.78);
        for (i, (k, v, c)) in rows.iter().enumerate() {
            let ry = start_y + 12.0 + i as f32 * row_h;
            draw_text(k, 20.0, ry, 13.0, Color::new(0.68, 0.78, 0.90, 0.95));
            draw_text(&clip_str(v, box_w - 114.0, 13.0), 116.0, ry, 13.0, *c);
        }

        // 6. Clean Bottom Footer with Camera Angle & Scenario Selector Hints
        draw_rectangle(0.0, sh - 24.0, sw, 24.0, Color::new(0.01, 0.014, 0.032, 0.88));
        let foot = format!(
            "CAM YAW {:.0}deg PITCH {:.0}deg ZOOM {:.2}x  //  SI UNITS: SLy4 TOV + CHANDRASEKHAR FERMI + PACZYNSKI-WIITA KERR + MONAGHAN-BALSARA SHOCKS",
            cam.yaw.to_degrees(),
            cam.pitch.to_degrees(),
            cam.zoom
        );
        draw_text(&clip_str(&foot, sw - 24.0, 12.5), 12.0, sh - 7.0, 12.5, Color::new(0.62, 0.72, 0.86, 0.92));
    }
}

/// Generate a silky smooth 64x64 RGBA radial Gaussian/Wendland splat texture in memory.
fn build_radial_glow_texture(size: usize) -> Texture2D {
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
                // Smooth Wendland-like compact falloff with crisp luminous core
                let t = 1.0 - r;
                let g = (-3.6 * r * r).exp() * t * t;
                g.clamp(0.0, 1.0)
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

fn lerp_rgb(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

/// Map physical particle thermodynamics (T, log rho, nuclear burn, Doppler velocity, star ID)
/// to `(outer_halo, mid_body, hot_core)` volumetric RGBA colors.
fn particle_colors(
    p: &HydroParticle,
    eos: CompactEos,
    scenario: CompactScenario,
    palette: RenderPalette,
    log_rho_max: f64,
    beta_los: f32,
) -> (Color, Color, Color) {
    let log_rho = p.rho_kg_m3.max(1e-12).log10();
    let rho_norm = ((log_rho - (log_rho_max - 4.2)) / 4.2).clamp(0.0, 1.0) as f32;

    match palette {
        RenderPalette::StarProvenance => {
            let base = if p.star_id == 0 {
                lerp_rgb((0.10, 0.45, 0.98), (0.65, 0.96, 1.0), rho_norm)
            } else {
                lerp_rgb((0.98, 0.22, 0.58), (1.0, 0.88, 0.42), rho_norm)
            };
            let burn = p.burn_frac as f32;
            let rgb = lerp_rgb(base, (1.0, 1.0, 0.96), burn * 0.75);
            (
                Color::new(rgb.0, rgb.1, rgb.2, 0.16 + 0.10 * rho_norm),
                Color::new(rgb.0, rgb.1, rgb.2, 0.62 + 0.25 * rho_norm),
                Color::new(1.0, 1.0, 1.0, 0.25 + 0.55 * burn.max(rho_norm * 0.7)),
            )
        }
        RenderPalette::DopplerVelocity => {
            // Scale Doppler contrast cleanly for both 0.01c WD and 0.35c NS/BH speeds
            let scale = match scenario {
                CompactScenario::BinaryNeutronStarMerger
                | CompactScenario::BlackHoleEatingNeutronStar => 6.0,
                _ => 28.0,
            };
            let shift = (beta_los * scale).clamp(-1.0, 1.0);
            let rgb = if shift >= 0.0 {
                lerp_rgb((0.88, 0.92, 0.98), (0.16, 0.72, 1.0), shift)
            } else {
                lerp_rgb((0.88, 0.92, 0.98), (1.0, 0.22, 0.14), -shift)
            };
            (
                Color::new(rgb.0, rgb.1, rgb.2, 0.16),
                Color::new(rgb.0, rgb.1, rgb.2, 0.68),
                Color::new(1.0, 0.98, 0.95, 0.30 * rho_norm),
            )
        }
        RenderPalette::DensityLog => {
            // Scientific Inferno/Magma log-density ramp
            let rgb = if rho_norm < 0.33 {
                lerp_rgb((0.18, 0.05, 0.38), (0.76, 0.16, 0.42), rho_norm / 0.33)
            } else if rho_norm < 0.68 {
                lerp_rgb((0.76, 0.16, 0.42), (0.98, 0.62, 0.16), (rho_norm - 0.33) / 0.35)
            } else {
                lerp_rgb((0.98, 0.62, 0.16), (1.0, 0.98, 0.88), (rho_norm - 0.68) / 0.32)
            };
            (
                Color::new(rgb.0, rgb.1, rgb.2, 0.16 + 0.08 * rho_norm),
                Color::new(rgb.0, rgb.1, rgb.2, 0.65 + 0.22 * rho_norm),
                Color::new(1.0, 1.0, 0.95, 0.50 * rho_norm * rho_norm),
            )
        }
        RenderPalette::ThermalBlackbody => {
            // Relativistic Doppler brightness boost for realistic beaming
            let beam = (1.0 + beta_los * 2.5).clamp(0.72, 1.35);
            match eos {
                CompactEos::NeutronNuclear { .. } => {
                    // Neutron star + kilonova ejecta:
                    // Deep indigo-violet / magenta tidal arms -> blazing electric cyan-gold core!
                    let t_norm = ((p.temp_k.max(1e8).log10() - 8.8) / 2.6).clamp(0.0, 1.0) as f32;
                    let star_tint = if p.star_id == 0 {
                        lerp_rgb((0.18, 0.24, 1.0), (0.12, 0.86, 1.0), rho_norm)
                    } else {
                        lerp_rgb((0.96, 0.14, 0.54), (0.68, 0.36, 1.0), rho_norm)
                    };
                    let hot_kilonova = if t_norm < 0.52 {
                        lerp_rgb(star_tint, (1.0, 0.38, 0.16), t_norm / 0.52)
                    } else {
                        lerp_rgb((1.0, 0.60, 0.22), (0.72, 0.94, 1.0), (t_norm - 0.52) / 0.48)
                    };
                    let rgb = (
                        (hot_kilonova.0 * beam).min(1.0),
                        (hot_kilonova.1 * beam).min(1.0),
                        (hot_kilonova.2 * beam).min(1.0),
                    );
                    (
                        Color::new(rgb.0, rgb.1, rgb.2, 0.38 + 0.16 * t_norm),
                        Color::new(rgb.0, rgb.1, rgb.2, 0.56 + 0.26 * rho_norm.max(t_norm)),
                        Color::new(0.84, 0.96, 1.0, 0.18 + 0.52 * t_norm),
                    )
                }
                CompactEos::ElectronDegenerate { .. } => {
                    // Electron-degenerate white dwarf:
                    // Sapphire-ice degenerate fluid -> golden shock -> blinding cyan-white C/O Type Ia detonation!
                    let t_norm = ((p.temp_k.max(1e6).log10() - 6.8) / 2.8).clamp(0.0, 1.0) as f32;
                    let burn = p.burn_frac as f32;
                    let cold_col = if p.star_id == 0 {
                        lerp_rgb((0.18, 0.54, 0.98), (0.72, 0.92, 1.0), rho_norm)
                    } else {
                        lerp_rgb((0.36, 0.68, 1.0), (0.92, 0.96, 1.0), rho_norm)
                    };
                    let shocked = if t_norm < 0.55 {
                        lerp_rgb(cold_col, (1.0, 0.68, 0.25), t_norm / 0.55)
                    } else {
                        lerp_rgb((1.0, 0.72, 0.32), (0.92, 0.98, 1.0), (t_norm - 0.55) / 0.45)
                    };
                    let rgb = lerp_rgb(shocked, (0.85, 0.98, 1.0), burn * 0.85);
                    let rgb = (
                        (rgb.0 * beam).min(1.0),
                        (rgb.1 * beam).min(1.0),
                        (rgb.2 * beam).min(1.0),
                    );
                    (
                        Color::new(rgb.0, rgb.1, rgb.2, 0.15 + 0.14 * burn.max(t_norm)),
                        Color::new(rgb.0, rgb.1, rgb.2, 0.58 + 0.34 * rho_norm.max(burn)),
                        Color::new(1.0, 1.0, 1.0, (0.28 + 0.70 * burn.max(t_norm * 0.85)).min(1.0)),
                    )
                }
                CompactEos::PolytropeThermal { .. } => {
                    // Solar-type main-sequence star eaten by SMBH:
                    // Deep solar crimson-amber tidal tail -> blazing golden core -> searing blue-white accretion shock!
                    let t_norm = ((p.temp_k.max(1e4).log10() - 4.8) / 3.2).clamp(0.0, 1.0) as f32;
                    let base = if t_norm < 0.38 {
                        lerp_rgb((0.82, 0.20, 0.08), (1.0, 0.56, 0.12), t_norm / 0.38)
                    } else if t_norm < 0.74 {
                        lerp_rgb((1.0, 0.56, 0.12), (1.0, 0.92, 0.58), (t_norm - 0.38) / 0.36)
                    } else {
                        lerp_rgb((1.0, 0.92, 0.58), (0.78, 0.94, 1.0), (t_norm - 0.74) / 0.26)
                    };
                    let rgb = (
                        (base.0 * beam).min(1.0),
                        (base.1 * beam).min(1.0),
                        (base.2 * beam).min(1.0),
                    );
                    (
                        Color::new(rgb.0, rgb.1, rgb.2, 0.17 + 0.12 * t_norm),
                        Color::new(rgb.0, rgb.1, rgb.2, 0.62 + 0.28 * t_norm.max(rho_norm)),
                        Color::new(1.0, 0.98, 0.92, 0.25 + 0.65 * t_norm),
                    )
                }
            }
        }
    }
}

fn draw_cosmic_backdrop(
    sw: f32,
    sh: f32,
    glow_tex: &Texture2D,
    scenario: CompactScenario,
    cam: &OrbitCamera3D,
    audio: &AudioTelemetry,
    time_s: f32,
) {
    clear_background(Color::new(0.007, 0.010, 0.022, 1.0));
    let tint = match scenario {
        CompactScenario::BinaryNeutronStarMerger => (0.38, 0.16, 0.72),
        CompactScenario::WhiteDwarfSuperShotgun | CompactScenario::ElectronStarBinaryMerger => {
            (0.14, 0.36, 0.78)
        }
        CompactScenario::BlackHoleEatingNeutronStar => (0.56, 0.16, 0.58),
        CompactScenario::BlackHoleEatingWhiteDwarf => (0.24, 0.24, 0.70),
        CompactScenario::BlackHoleEatingSunStar => (0.62, 0.26, 0.12),
    };
    let beat = 1.0 + audio.kick_env * 0.25 + audio.bass_env * 0.14;
    // Silky smooth radial nebula clouds (zero horizontal stripe banding!)
    let clouds = [
        (sw * 0.44, sh * 0.50, sh * 0.72, 0.14 * beat),
        (sw * 0.22, sh * 0.34, sh * 0.48, 0.08 * beat),
        (sw * 0.64, sh * 0.66, sh * 0.50, 0.07 * beat),
    ];
    for (cx, cy, rad, alpha) in clouds {
        draw_texture_ex(
            glow_tex,
            cx - rad,
            cy - rad,
            Color::new(tint.0, tint.1, tint.2, alpha),
            DrawTextureParams {
                dest_size: Some(vec2(rad * 2.0, rad * 2.0)),
                ..Default::default()
            },
        );
    }
    // Parallax background starfield rotating cleanly with 3D camera yaw/pitch
    let shift_x = cam.yaw * 160.0;
    let shift_y = cam.pitch * 110.0;
    for i in 0..240 {
        let sx = (((i * 2741 + 913) % 2000) as f32 / 2000.0 * sw + shift_x * (0.25 + (i % 3) as f32 * 0.22)).rem_euclid(sw);
        let sy = (((i * 3877 + 521) % 2000) as f32 / 2000.0 * sh + shift_y * (0.25 + (i % 3) as f32 * 0.22)).rem_euclid(sh);
        let tw = 0.45 + 0.35 * (time_s * 1.4 + i as f32 * 0.7).sin();
        let sz = if i % 11 == 0 { 1.7 } else { 1.0 };
        let col = if i % 5 == 0 {
            Color::new(0.68, 0.84, 1.0, 0.42 * tw)
        } else if i % 7 == 0 {
            Color::new(1.0, 0.82, 0.68, 0.36 * tw)
        } else {
            Color::new(0.86, 0.90, 0.98, 0.32 * tw)
        };
        draw_rectangle(sx, sy, sz, sz, col);
    }
}

fn draw_tidal_reference_rings(
    sim: &CompactMergerSim,
    cam: &OrbitCamera3D,
    center_m: V3,
    origin: Vec2,
    half_h: f32,
) {
    let Some(bh) = sim.black_hole else { return };
    let r_t = sim.diag.tidal_radius_m;
    let k = bh.kerr_geometry();
    let r_isco = k.isco_rg(1).unwrap_or(6.0) * k.r_g_m;

    let draw_3d_ring = |radius_m: f64, col: Color, thickness: f32, label: &str| {
        if radius_m <= 0.0 {
            return;
        }
        let segs = 64;
        let mut label_pt = None;
        for s in 0..segs {
            let a0 = (s as f64 / segs as f64) * 2.0 * PI;
            let a1 = ((s + 1) as f64 / segs as f64) * 2.0 * PI;
            let w0 = bh.pos_m + V3::new(radius_m * a0.cos(), radius_m * a0.sin(), 0.0);
            let w1 = bh.pos_m + V3::new(radius_m * a1.cos(), radius_m * a1.sin(), 0.0);
            let (p0, _, _) = cam.project(w0, center_m, sim.view_radius_m, origin, half_h);
            let (p1, _, _) = cam.project(w1, center_m, sim.view_radius_m, origin, half_h);
            if s % 2 == 0 {
                draw_line(p0.x, p0.y, p1.x, p1.y, thickness, col);
            }
            if s == 8 {
                label_pt = Some(p0);
            }
        }
        if let Some(lp) = label_pt {
            draw_text(label, lp.x + 4.0, lp.y - 4.0, 11.5, col);
        }
    };

    draw_3d_ring(r_t, Color::new(0.45, 0.80, 1.0, 0.36), 1.2, "R_TIDAL (ROCHE)");
    if r_isco > 0.0 && r_isco * 2.5 < sim.view_radius_m && r_isco > sim.view_radius_m * 0.08 {
        draw_3d_ring(r_isco, Color::new(1.0, 0.56, 0.28, 0.45), 1.3, "KERR ISCO");
    }
}

fn draw_gw_spacetime_ripples(
    sim: &CompactMergerSim,
    cam: &OrbitCamera3D,
    center_m: V3,
    origin: Vec2,
    half_h: f32,
    time_ui_s: f32,
) {
    let strain_drive = if sim.diag.gw_peak_strain > 0.0 {
        let inst = (sim.diag.gw_h_plus.hypot(sim.diag.gw_h_cross) / sim.diag.gw_peak_strain) as f32;
        (0.25 + 0.75 * inst).clamp(0.20, 1.0)
    } else {
        0.25
    };
    let phase = time_ui_s * (2.2 + (sim.diag.gw_freq_hz as f32 * 0.005).min(6.0));
    // Two smooth spiral quadrupolar (m = 2) gravitational-wave arms propagating outward!
    for arm in 0..2 {
        let arm_off = arm as f64 * PI;
        let steps = 128;
        let mut prev: Option<Vec2> = None;
        for s in 8..steps {
            let u = s as f64 / steps as f64;
            let r = sim.view_radius_m * (0.20 + 1.38 * u);
            let phi = arm_off + phase as f64 - u * 4.6 * PI;
            let w = center_m + V3::new(r * phi.cos(), r * phi.sin(), 0.0);
            let (p, _, _) = cam.project(w, center_m, sim.view_radius_m, origin, half_h);
            if let Some(q) = prev {
                let fade = (1.0 - u as f32).powf(1.35) * strain_drive;
                draw_line(
                    q.x,
                    q.y,
                    p.x,
                    p.y,
                    1.5 + 1.3 * fade,
                    Color::new(0.60, 0.36, 1.0, 0.32 * fade),
                );
            }
            prev = Some(p);
        }
    }
}

fn draw_gw_strain_plot(x: f32, y: f32, w: f32, h: f32, sim: &CompactMergerSim) {
    draw_text("GRAVITATIONAL WAVE STRAIN h+(t) @ 40 Mpc", x, y + 12.0, 12.5, MAGENTA);
    let py0 = y + 22.0;
    let ph = h - 38.0;
    let mid_y = py0 + ph * 0.5;
    draw_rectangle(x, py0, w, ph, Color::new(0.02, 0.025, 0.055, 0.85));
    draw_line(x, mid_y, x + w, mid_y, 1.0, Color::new(0.35, 0.42, 0.60, 0.5));
    let n = sim.gw_history.len();
    if n >= 2 {
        let mut peak = 1e-30_f64;
        for s in &sim.gw_history {
            peak = peak.max(s.h_plus.abs()).max(s.h_cross.abs());
        }
        for i in 1..n {
            let a = &sim.gw_history[i - 1];
            let b = &sim.gw_history[i];
            let x0 = x + ((i - 1) as f32 / (n - 1) as f32) * w;
            let x1 = x + (i as f32 / (n - 1) as f32) * w;
            let y0_x = mid_y - ((a.h_cross / peak) as f32).clamp(-1.0, 1.0) * (ph * 0.44);
            let y1_x = mid_y - ((b.h_cross / peak) as f32).clamp(-1.0, 1.0) * (ph * 0.44);
            draw_line(x0, y0_x, x1, y1_x, 1.2, Color::new(0.38, 0.82, 1.0, 0.45));
            let y0_p = mid_y - ((a.h_plus / peak) as f32).clamp(-1.0, 1.0) * (ph * 0.44);
            let y1_p = mid_y - ((b.h_plus / peak) as f32).clamp(-1.0, 1.0) * (ph * 0.44);
            draw_line(x0, y0_p, x1, y1_p, 1.9, Color::new(1.0, 0.42, 0.88, 0.96));
        }
    }
    let freq_str = if sim.diag.gw_freq_hz < 10.0 {
        format!("{:.3} Hz", sim.diag.gw_freq_hz)
    } else {
        format!("{:.0} Hz", sim.diag.gw_freq_hz)
    };
    draw_text(
        &format!(
            "f_GW = {}  |  h_peak = {:.2e}",
            freq_str, sim.diag.gw_peak_strain
        ),
        x,
        y + h - 2.0,
        12.0,
        Color::new(0.84, 0.90, 1.0, 0.92),
    );
}

fn draw_accretion_plot(x: f32, y: f32, w: f32, h: f32, sim: &CompactMergerSim) {
    draw_text("BLACK HOLE FEEDING RATE dM/dt & L/L_EDD", x, y + 12.0, 12.5, GOLD);
    let py0 = y + 22.0;
    let ph = h - 38.0;
    draw_rectangle(x, py0, w, ph, Color::new(0.02, 0.025, 0.055, 0.85));
    let n = sim.accretion_history.len();
    if n >= 2 {
        let mut peak_mdot = 1e-30_f64;
        for s in &sim.accretion_history {
            peak_mdot = peak_mdot.max(s.mdot_kg_s);
        }
        for i in 1..n {
            let a = &sim.accretion_history[i - 1];
            let b = &sim.accretion_history[i];
            let x0 = x + ((i - 1) as f32 / (n - 1) as f32) * w;
            let x1 = x + (i as f32 / (n - 1) as f32) * w;
            let y0 = py0 + ph - ((a.mdot_kg_s / peak_mdot) as f32).clamp(0.0, 1.0) * (ph * 0.88) - 2.0;
            let y1 = py0 + ph - ((b.mdot_kg_s / peak_mdot) as f32).clamp(0.0, 1.0) * (ph * 0.88) - 2.0;
            draw_line(x0, y0, x1, y1, 2.0, Color::new(1.0, 0.68, 0.24, 0.96));
        }
    }
    let bh = sim.black_hole.unwrap();
    draw_text(
        &format!(
            "dM/dt={:.2e} kg/s  |  M_acc={:.4} Msun",
            bh.mdot_kg_s,
            bh.accreted_mass_kg / SOLAR_MASS_KG
        ),
        x,
        y + h - 2.0,
        12.0,
        Color::new(0.95, 0.86, 0.64, 0.94),
    );
}

fn draw_unified_mr_diagram(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    curves: &CompactMrCurves,
    sim: &CompactMergerSim,
) {
    draw_text("COMPACT STAR M-R: ELECTRON (WD) vs NEUTRON (TOV)", x, y + 12.0, 11.8, SKYBLUE);
    let px0 = x + 34.0;
    let py0 = y + 22.0;
    let pw = (w - 40.0).max(80.0);
    let ph = (h - 42.0).max(60.0);
    draw_rectangle(px0, py0, pw, ph, Color::new(0.018, 0.024, 0.052, 0.88));

    // X: Mass 0 .. 2.3 M_sun, Y: log10(R [km]) from 0.4 (2.5 km) to 4.4 (25,000 km)
    let to_pt = |m_sun: f64, r_m: f64| -> Vec2 {
        let u = (m_sun / 2.35).clamp(0.0, 1.0) as f32;
        let log_r_km = (r_m / 1000.0).max(1.0).log10();
        let v = ((log_r_km - 0.35) / 4.05).clamp(0.0, 1.0) as f32;
        vec2(px0 + u * pw, py0 + ph - v * ph)
    };

    // Schwarzschild BH horizon line R_s = 2 G M / c^2
    for i in 1..20 {
        let m0 = 0.2 + (i - 1) as f64 * 0.11;
        let m1 = 0.2 + i as f64 * 0.11;
        let r0 = 2.0 * G_SI * m0 * SOLAR_MASS_KG / (C_SI * C_SI);
        let r1 = 2.0 * G_SI * m1 * SOLAR_MASS_KG / (C_SI * C_SI);
        let a = to_pt(m0, r0);
        let b = to_pt(m1, r1);
        draw_line(a.x, a.y, b.x, b.y, 1.4, Color::new(0.85, 0.30, 0.35, 0.72));
    }

    // Electron-star (WD) curve
    for w_pair in curves.wd_curve.windows(2) {
        let a = to_pt(w_pair[0].0, w_pair[0].1);
        let b = to_pt(w_pair[1].0, w_pair[1].1);
        draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(0.32, 0.84, 1.0, 0.95));
    }
    // Neutron-star (SLy4 TOV) curve
    for n_pair in curves.ns_curve.windows(2) {
        let a = to_pt(n_pair[0].0, n_pair[0].1);
        let b = to_pt(n_pair[1].0, n_pair[1].1);
        draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.48, 0.92, 0.96));
    }

    // Active simulation body markers
    for &(label, m_sun, r_m, is_ns) in &sim.body_markers {
        let pt = to_pt(m_sun, r_m);
        draw_circle(pt.x, pt.y, 4.5, if is_ns { MAGENTA } else { GOLD });
        draw_circle_lines(pt.x, pt.y, 6.2, 1.2, WHITE);
        let _ = label;
    }

    // Axis ticks & legend
    draw_text("10Mm", x, py0 + 14.0, 10.5, LIGHTGRAY);
    draw_text("100km", x, py0 + ph * 0.52, 10.5, LIGHTGRAY);
    draw_text("10km", x, py0 + ph - 2.0, 10.5, LIGHTGRAY);
    draw_text("0", px0, py0 + ph + 13.0, 10.5, LIGHTGRAY);
    draw_text("1.44", px0 + pw * 0.56, py0 + ph + 13.0, 10.5, SKYBLUE);
    draw_text("2.3 Msun", px0 + pw - 48.0, py0 + ph + 13.0, 10.5, LIGHTGRAY);
    draw_text("WD", px0 + 8.0, py0 + 15.0, 10.5, SKYBLUE);
    draw_text("NS (TOV)", px0 + pw * 0.46, py0 + ph - 22.0, 10.5, MAGENTA);
    draw_text("BH R_s", px0 + pw * 0.14, py0 + ph - 7.0, 10.5, Color::new(0.95, 0.45, 0.45, 0.9));
}

pub fn format_sim_time(t_s: f64) -> String {
    if t_s.abs() < 0.05 {
        format!("{:.3} ms", t_s * 1e3)
    } else if t_s.abs() < 1_000.0 {
        format!("{:.2} s", t_s)
    } else {
        format!("{:.2} hr", t_s / 3600.0)
    }
}

pub fn format_distance(m: f64) -> String {
    let a = m.abs();
    if a < 1.0e6 {
        format!("{:.1} km", m / 1e3)
    } else if a < 1.0e9 {
        format!("{:.2} Mm", m / 1e6)
    } else {
        format!("{:.2} Gm", m / 1e9)
    }
}

fn clip_str(s: &str, max_px: f32, font_size: f32) -> String {
    if measure_text(s, None, font_size as u16, 1.0).width <= max_px {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        out.push(ch);
        let probe = format!("{out}...");
        if measure_text(&probe, None, font_size as u16, 1.0).width > max_px {
            out.pop();
            break;
        }
    }
    format!("{out}...")
}
