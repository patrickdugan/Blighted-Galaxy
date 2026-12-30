//! Interactive 3D Procedural Astrophysics Lab: Colliding Neutron Stars,
//! Colliding Electron-Degenerate White Dwarfs, and Kerr Black Holes Eating Stars.
//!
//! Run interactively:
//!   cargo run --release --bin compact_merger_lab
//!   cargo run --release --bin compact_merger_lab -- --scenario bns-merger --particles 768
//!
//! Render deterministic multi-frame procedural animations offline:
//!   cargo run --release --bin compact_merger_lab -- --scenario bh-eats-wd --particles 640 \
//!       --render-anim ./frames_tde --frames 6 --steps-per-frame 85 --no-audio

use blighted_galaxy::compact_hydro::{CompactMergerSim, CompactScenario, GravitySolver};
use blighted_galaxy::compact_render::{CompactRenderer, OrbitCamera3D};
use blighted_galaxy::synth_audio::{LiveAudioHandle, SynthTrack};
use macroquad::prelude::*;
use std::path::PathBuf;

fn window_conf() -> Conf {
    Conf {
        window_title: "Blighted Galaxy // Compact Star Mergers & Black Hole TDE Lab".into(),
        window_width: 1440,
        window_height: 860,
        high_dpi: true,
        ..Default::default()
    }
}

struct CliOpts {
    scenario: CompactScenario,
    particles: usize,
    render_anim_dir: Option<PathBuf>,
    frames: usize,
    steps_per_frame: usize,
    no_audio: bool,
    clean_hud: bool,
}

fn parse_args() -> CliOpts {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = CliOpts {
        scenario: CompactScenario::BinaryNeutronStarMerger,
        particles: if cfg!(target_arch = "wasm32") { 384 } else { 640 },
        render_anim_dir: None,
        frames: 6,
        steps_per_frame: 75,
        no_audio: false,
        clean_hud: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--scenario" => {
                if let Some(v) = args.get(i + 1) {
                    if let Some(sc) = CompactScenario::from_slug(v) {
                        opts.scenario = sc;
                    }
                    i += 1;
                }
            }
            "--particles" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(n) = v.parse::<usize>() {
                        opts.particles = n.clamp(128, 3072);
                    }
                    i += 1;
                }
            }
            "--render-anim" => {
                if let Some(v) = args.get(i + 1) {
                    opts.render_anim_dir = Some(PathBuf::from(v));
                    opts.no_audio = true;
                    i += 1;
                }
            }
            "--frames" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(n) = v.parse::<usize>() {
                        opts.frames = n.clamp(1, 240);
                    }
                    i += 1;
                }
            }
            "--steps-per-frame" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(n) = v.parse::<usize>() {
                        opts.steps_per_frame = n.clamp(1, 1000);
                    }
                    i += 1;
                }
            }
            "--no-audio" => opts.no_audio = true,
            "--clean-hud" => opts.clean_hud = true,
            _ => {}
        }
        i += 1;
    }
    opts
}

fn track_for_scenario(sc: CompactScenario) -> SynthTrack {
    match sc {
        CompactScenario::BinaryNeutronStarMerger | CompactScenario::BlackHoleEatingNeutronStar => {
            SynthTrack::BigRipEschaton
        }
        CompactScenario::WhiteDwarfSuperShotgun | CompactScenario::ElectronStarBinaryMerger => {
            SynthTrack::RunSallyRun
        }
        CompactScenario::BlackHoleEatingWhiteDwarf | CompactScenario::BlackHoleEatingSunStar => {
            SynthTrack::ChamberOfGuf
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let opts = parse_args();
    let mut sim = CompactMergerSim::new(opts.scenario, opts.particles);
    let mut cam = OrbitCamera3D::for_scenario(opts.scenario);
    let mut renderer = CompactRenderer::new();
    renderer.show_hud = !opts.clean_hud;

    let mut audio = LiveAudioHandle::start(!opts.no_audio, track_for_scenario(opts.scenario));
    let mut paused = false;
    let mut sim_rate_mult = 1.0_f64;
    let mut accum_s = 0.0_f64;
    let mut last_mouse = mouse_position();

    // Offline deterministic multi-frame procedural animation export mode!
    if let Some(out_dir) = opts.render_anim_dir {
        let _ = std::fs::create_dir_all(&out_dir);
        let slug = opts.scenario.slug();
        // Warm up 2 frames so Macroquad swaps buffers cleanly before capture
        for _ in 0..2 {
            audio.update_context(track_for_scenario(sim.scenario), 0.85, 0.016);
            let tel = audio.telemetry();
            renderer.draw(&sim, &cam, &tel, false, 1.0, false);
            next_frame().await;
        }
        for frame_idx in 0..opts.frames {
            if frame_idx > 0 {
                for _ in 0..opts.steps_per_frame {
                    sim.step(None);
                }
                // Subtle cinematic camera orbit across animation sequence
                cam.yaw += 0.08;
                renderer.time_ui_s += 0.16;
                // Advance threaded lighting, wave fronts, and spacetime ripples cleanly over 4 sub-frames!
                for _ in 0..4 {
                    renderer.sync_and_step_fx(&sim, &cam, 0.032);
                }
            } else {
                renderer.sync_and_step_fx(&sim, &cam, 0.032);
            }
            audio.update_context(track_for_scenario(sim.scenario), 0.88, 0.032);
            let tel = audio.telemetry();
            renderer.draw(&sim, &cam, &tel, false, 1.0, false);
            let file_path = out_dir.join(format!("{slug}_f{frame_idx:03}.png"));
            get_screen_data().export_png(file_path.to_string_lossy().as_ref());
            next_frame().await;
        }
        return;
    }

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        let dt_real = get_frame_time().clamp(0.001, 0.05);
        renderer.time_ui_s += dt_real;

        // Scenario selector 1-6
        let picked = if is_key_pressed(KeyCode::Key1) {
            Some(CompactScenario::BinaryNeutronStarMerger)
        } else if is_key_pressed(KeyCode::Key2) {
            Some(CompactScenario::WhiteDwarfSuperShotgun)
        } else if is_key_pressed(KeyCode::Key3) {
            Some(CompactScenario::ElectronStarBinaryMerger)
        } else if is_key_pressed(KeyCode::Key4) {
            Some(CompactScenario::BlackHoleEatingWhiteDwarf)
        } else if is_key_pressed(KeyCode::Key5) {
            Some(CompactScenario::BlackHoleEatingNeutronStar)
        } else if is_key_pressed(KeyCode::Key6) {
            Some(CompactScenario::BlackHoleEatingSunStar)
        } else {
            None
        };
        if let Some(sc) = picked {
            sim = CompactMergerSim::new(sc, opts.particles);
            cam = OrbitCamera3D::for_scenario(sc);
            renderer.reset_fx();
            accum_s = 0.0;
            paused = false;
        }
        if is_key_pressed(KeyCode::R) {
            let sc = sim.scenario;
            sim = CompactMergerSim::new(sc, opts.particles);
            renderer.reset_fx();
            accum_s = 0.0;
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        if is_key_pressed(KeyCode::Q) {
            sim_rate_mult = (sim_rate_mult * 0.5).max(0.125);
        }
        if is_key_pressed(KeyCode::E) {
            sim_rate_mult = (sim_rate_mult * 2.0).min(8.0);
        }
        if is_key_pressed(KeyCode::V) {
            renderer.palette = renderer.palette.next();
        }
        if is_key_pressed(KeyCode::L) {
            renderer.fx.core.lighting_mode = renderer.fx.core.lighting_mode.next();
        }
        if is_key_pressed(KeyCode::O) {
            renderer.fx.core.show_spacetime_grid = !renderer.fx.core.show_spacetime_grid;
            renderer.show_ripples = renderer.fx.core.show_spacetime_grid;
        }
        if is_key_pressed(KeyCode::P) {
            renderer.trigger_test_wave_pulse(&sim);
        }
        if is_key_pressed(KeyCode::G) {
            sim.gravity = match sim.gravity {
                GravitySolver::DirectExact => GravitySolver::BarnesHut { theta: 0.62 },
                GravitySolver::BarnesHut { .. } => GravitySolver::DirectExact,
            };
        }
        if is_key_pressed(KeyCode::C) {
            cam.auto_orbit = !cam.auto_orbit;
        }
        if is_key_pressed(KeyCode::H) {
            renderer.show_hud = !renderer.show_hud;
        }
        if is_key_pressed(KeyCode::F7) {
            audio.cycle_track_manual();
        }
        if is_key_pressed(KeyCode::F8) {
            audio.toggle_mute();
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            audio.adjust_volume(-0.10);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            audio.adjust_volume(0.10);
        }

        // Smooth 3D orbit camera controls (WASD / Arrow keys / Mouse drag / Wheel)
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            cam.yaw -= 1.3 * dt_real;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            cam.yaw += 1.3 * dt_real;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            cam.pitch = (cam.pitch + 1.1 * dt_real).clamp(0.06, 1.54);
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            cam.pitch = (cam.pitch - 1.1 * dt_real).clamp(0.06, 1.54);
        }
        if is_key_down(KeyCode::Z) {
            cam.zoom = (cam.zoom / (1.0 + 1.2 * dt_real)).clamp(0.22, 6.0);
        }
        if is_key_down(KeyCode::X) {
            cam.zoom = (cam.zoom * (1.0 + 1.2 * dt_real)).clamp(0.22, 6.0);
        }
        let mpos = mouse_position();
        if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
            let dx = mpos.0 - last_mouse.0;
            let dy = mpos.1 - last_mouse.1;
            cam.yaw += dx * 0.008;
            cam.pitch = (cam.pitch + dy * 0.008).clamp(0.06, 1.54);
        }
        last_mouse = mpos;
        let (_, wheel_y) = mouse_wheel();
        if wheel_y.abs() > 0.01 {
            let factor = if wheel_y > 0.0 { 1.12 } else { 1.0 / 1.12 };
            cam.zoom = (cam.zoom * factor).clamp(0.22, 6.0);
        }
        if cam.auto_orbit {
            cam.yaw += 0.35 * dt_real;
        }

        // Advance astrophysics simulation in bounded real-time substeps
        if !paused {
            accum_s = (accum_s + dt_real as f64 * sim.default_sim_rate * sim_rate_mult)
                .min(sim.nominal_dt_s * 14.0);
            let mut substeps = 0usize;
            while accum_s >= sim.nominal_dt_s * 0.35 && substeps < 8 {
                let dt_step = sim.compute_cfl_dt().min(accum_s);
                sim.step(Some(dt_step));
                accum_s -= dt_step;
                substeps += 1;
            }
        }

        audio.update_context(track_for_scenario(sim.scenario), 0.85, dt_real as f64);
        renderer.sync_and_step_fx(&sim, &cam, dt_real);
        let tel = audio.telemetry();
        renderer.draw(&sim, &cam, &tel, paused, sim_rate_mult, false);
        next_frame().await;
    }
}
