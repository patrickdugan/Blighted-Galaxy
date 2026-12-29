//! Multi-threaded scaling & determinism benchmark for BG-PHY-29:
//! - 2D Isotropic Wave-Front PDE (`224 x 128`)
//! - Dynamic Multi-Light Volumetric + Specular Wave + Spacetime Caustics (`24 lights`)
//! - Dynamically Lit Gravitational/Wave-Advected Particles (`6,144 particles`)
//! - Warped Spacetime Geodesic Lattice (`52 x 30`)
//! - Multi-threaded 3D SPH + Barnes-Hut Self-Gravity (`N = 1,024`)
//!
//! Usage:
//!   cargo run --release --bin threaded_fx_bench -- --csv data/bg-phy29/threaded-fx-scaling.csv

use blighted_galaxy::compact_hydro::{CompactMergerSim, CompactScenario, GravitySolver};
use blighted_galaxy::threaded_fx::{default_worker_threads, PointLight, ThreadedFxCore};
use blighted_galaxy::wave_field::GravityWell;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut csv_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--csv" {
            if let Some(v) = args.get(i + 1) {
                csv_path = Some(PathBuf::from(v));
                i += 1;
            }
        }
        i += 1;
    }

    let max_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let mut thread_list = vec![1usize];
    for t in [2usize, 4, 8, 12, 16] {
        if t <= max_cores {
            thread_list.push(t);
        }
    }
    if !thread_list.contains(&default_worker_threads()) {
        thread_list.push(default_worker_threads());
        thread_list.sort_unstable();
    }

    println!("=== BG-PHY-29: THREADED LIGHTING, WAVE FRONTS, SPACETIME RIPPLES & SPH BENCHMARK ===");
    println!("Logical CPUs detected: {max_cores} | Testing thread counts: {thread_list:?}");

    // Warm up persistent global worker pool once before timing runs.
    let pool = blighted_galaxy::worker_pool::global_pool();
    pool.par_scope_index(pool.max_workers(), |_, _| {});

    let mut csv = csv_path.map(|p| {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut f = File::create(&p).expect("create scaling csv");
        writeln!(
            f,
            "workload,threads,frames_or_steps,mean_ms,speedup_vs_1t,bitwise_match_1t,notes"
        )
        .unwrap();
        println!("WRITING CSV: {}", p.display());
        f
    });

    // 1. Threaded FX Pipeline (224x128 wave PDE + 24 dynamic lights + spacetime ripples + 6,144 lit particles)
    let fx_frames = 36usize;
    let mut base_fx_ms = 0.0_f64;
    let mut ref_rgba: Vec<u8> = Vec::new();
    let mut ref_lat: Vec<[f32; 4]> = Vec::new();

    for &t in &thread_list {
        let mut core = ThreadedFxCore::new(224, 128, 16.0 / 9.0);
        core.set_thread_count(t);
        core.add_gravity_well(GravityWell {
            nx: 0.48,
            ny: 0.50,
            strength: 0.055,
            spin: 0.92,
            core_r: 0.045,
        });
        core.add_gravity_well(GravityWell {
            nx: 0.62,
            ny: 0.48,
            strength: 0.025,
            spin: 0.35,
            core_r: 0.036,
        });
        for k in 0..24 {
            let ang = k as f32 * std::f32::consts::TAU / 24.0;
            let rad = 0.08 + (k % 3) as f32 * 0.09;
            core.add_light(PointLight {
                nx: 0.50 + ang.cos() * rad * 0.6,
                ny: 0.50 + ang.sin() * rad,
                radius: 0.22,
                intensity: 0.85,
                color: [
                    0.35 + 0.65 * (k % 2) as f32,
                    0.45 + 0.50 * ((k / 2) % 2) as f32,
                    0.95 - 0.55 * (k % 3) as f32 / 2.0,
                ],
            });
        }
        core.waves.inject_ring_wave(0.45, 0.50, 9.0, 2.4, 2.8, [0.3, 0.9, 1.0]);
        core.waves.inject_ring_wave(0.60, 0.50, 7.0, 2.0, 2.2, [1.0, 0.35, 0.8]);
        core.spawn_orbital_sparks(0.50, 0.50, 0.06, 0.32, 0.14, 6_144, [1.0, 0.72, 0.32]);

        let t0 = Instant::now();
        let mut sum_wave = 0.0_f64;
        let mut sum_light = 0.0_f64;
        let mut sum_part = 0.0_f64;
        for f_idx in 0..fx_frames {
            let ph = f_idx as f32 * 0.30;
            core.spacetime
                .push_gw_state(0.016, 0.50, 0.50, ph.cos(), ph.sin(), 12.0);
            core.step_and_shade(0.016);
            sum_wave += core.stats.wave_ms as f64;
            sum_light += core.stats.light_ms as f64;
            sum_part += core.stats.particle_ms as f64;
        }
        let mean_ms = t0.elapsed().as_secs_f64() * 1000.0 / fx_frames as f64;
        let mean_wave = sum_wave / fx_frames as f64;
        let mean_light = sum_light / fx_frames as f64;
        let mean_part = sum_part / fx_frames as f64;
        if t == 1 {
            base_fx_ms = mean_ms;
            ref_rgba = core.rgba_buf.clone();
            ref_lat = core.geodesic_lattice.clone();
        }
        let bitwise = core.rgba_buf == ref_rgba && core.geodesic_lattice == ref_lat;
        let speedup = base_fx_ms / mean_ms.max(1e-6);
        println!(
            "FX_PIPELINE (224x128, 24L, 6144P) | T={:2} | mean={:6.2} ms/frame | speedup={:4.2}x | bitwise={} (wave={:.2} light={:.2} part={:.2})",
            t, mean_ms, speedup, bitwise, mean_wave, mean_light, mean_part
        );
        assert!(bitwise, "Threaded FX output diverged at T={t}!");
        if let Some(f) = csv.as_mut() {
            writeln!(
                f,
                "fx_pipeline_224x128_24L_6144P,{},{},{:.4},{:.3},{},wave={:.2}ms_light={:.2}ms_part={:.2}ms",
                t, fx_frames, mean_ms, speedup, bitwise, mean_wave, mean_light, mean_part
            )
            .unwrap();
        }
    }

    // 2. Multi-threaded 3D SPH + Barnes-Hut Octree Self-Gravity (N = 1,024 BNS Merger)
    let sph_steps = 20usize;
    let mut base_sph_ms = 0.0_f64;
    let mut ref_rho_bits = 0u64;

    for &t in &thread_list {
        let mut sim = CompactMergerSim::new(CompactScenario::BinaryNeutronStarMerger, 1_024);
        sim.gravity = GravitySolver::BarnesHut { theta: 0.62 };
        sim.worker_threads = t;
        let t0 = Instant::now();
        for _ in 0..sph_steps {
            sim.step(Some(8.0e-6));
        }
        let mean_ms = t0.elapsed().as_secs_f64() * 1000.0 / sph_steps as f64;
        let rho_bits = sim.diag.peak_rho_kg_m3.to_bits();
        if t == 1 {
            base_sph_ms = mean_ms;
            ref_rho_bits = rho_bits;
        }
        let bitwise = rho_bits == ref_rho_bits;
        let speedup = base_sph_ms / mean_ms.max(1e-6);
        println!(
            "SPH3D_BARNES_HUT (N=1024 BNS)     | T={:2} | mean={:6.2} ms/step  | speedup={:4.2}x | bitwise={}",
            t, mean_ms, speedup, bitwise
        );
        assert!(bitwise, "Threaded 3D SPH diverged at T={t}!");
        if let Some(f) = csv.as_mut() {
            writeln!(
                f,
                "sph3d_barnes_hut_n1024_bns,{},{},{:.4},{:.3},{},peak_rho={:.4e}",
                t, sph_steps, mean_ms, speedup, bitwise, sim.diag.peak_rho_kg_m3
            )
            .unwrap();
        }
    }
}
