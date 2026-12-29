//! Headless astrophysics verification benchmark for:
//! - TOV Neutron-Star Mass-Radius & Hinderer Love Number `Lambda` (SLy4 + OV39)
//! - 3D Thermal-Degenerate SPH Collisions (NS+NS, WD Super Shotgun, WD+WD Spiral)
//! - Kerr Black Holes Eating Stars (BH+WD, BH+NS, BH+Sun TDEs)
//!
//! Usage:
//!   cargo run --release --bin compact_merger_bench -- --csv data/bg-phy28/compact-mergers.csv --tov-csv data/bg-phy28/tov-sly4.csv

use blighted_galaxy::compact_hydro::{CompactMergerSim, CompactScenario};
use blighted_galaxy::neutron_star::{tov_mass_radius_sequence, NeutronStarEos};
use blighted_galaxy::physics::SOLAR_MASS_KG;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut csv_path: Option<PathBuf> = None;
    let mut tov_csv_path: Option<PathBuf> = None;
    let mut particles = 384usize;
    let mut steps = 360usize;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--csv" => {
                if let Some(v) = args.get(i + 1) {
                    csv_path = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            "--tov-csv" => {
                if let Some(v) = args.get(i + 1) {
                    tov_csv_path = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            "--particles" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(n) = v.parse::<usize>() {
                        particles = n.clamp(128, 2048);
                    }
                    i += 1;
                }
            }
            "--steps" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(n) = v.parse::<usize>() {
                        steps = n.clamp(50, 2000);
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    println!("=== BG-PHY-28: COMPACT MERGERS & BLACK HOLE TDE BENCHMARK ===");
    // 1. TOV SLy4 & OV39 verification table
    let sly_seq = tov_mass_radius_sequence(NeutronStarEos::NuclearSly, 32);
    let ov_seq = tov_mass_radius_sequence(NeutronStarEos::RelativisticFermiNeutrons, 32);
    let ov_max = ov_seq
        .iter()
        .max_by(|a, b| a.grav_mass_kg.total_cmp(&b.grav_mass_kg))
        .unwrap();
    let sly_max = sly_seq
        .iter()
        .max_by(|a, b| a.grav_mass_kg.total_cmp(&b.grav_mass_kg))
        .unwrap();
    println!(
        "TOV OV39 ideal Fermi neutrons: M_max = {:.4} M_sun, R = {:.2} km, C = {:.4}",
        ov_max.mass_solar(),
        ov_max.radius_m / 1e3,
        ov_max.compactness
    );
    println!(
        "TOV SLy4 nuclear EOS:          M_max = {:.4} M_sun, R = {:.2} km, C = {:.4}, c_s/c = {:.3}",
        sly_max.mass_solar(),
        sly_max.radius_m / 1e3,
        sly_max.compactness,
        sly_max.central_cs_over_c
    );

    if let Some(p) = tov_csv_path {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut f = File::create(&p).expect("create tov csv");
        writeln!(
            f,
            "eos,rho_c_kg_m3,grav_mass_msun,baryon_mass_msun,radius_km,compactness,surface_g_m_s2,k2,lambda_tidal,cs_over_c"
        )
        .unwrap();
        for (tag, seq) in [("SLy4", &sly_seq), ("OV39_Fermi", &ov_seq)] {
            for s in seq {
                writeln!(
                    f,
                    "{},{:.6e},{:.6},{:.6},{:.4},{:.6},{:.6e},{:.6},{:.3},{:.5}",
                    tag,
                    s.rho_c_kg_m3,
                    s.mass_solar(),
                    s.baryon_mass_kg / SOLAR_MASS_KG,
                    s.radius_m / 1e3,
                    s.compactness,
                    s.surface_gravity_m_s2,
                    s.love_number_k2,
                    s.tidal_lambda,
                    s.central_cs_over_c
                )
                .unwrap();
            }
        }
        println!("WROTE TOV CSV: {}", p.display());
    }

    // 2. Evolve all 6 3D hydro scenarios and log diagnostics
    let mut csv_file = csv_path.map(|p| {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut f = File::create(&p).expect("create merger csv");
        writeln!(
            f,
            "scenario,particles,steps,time_s,alive,accreted_msun,peak_rho_kg_m3,peak_temp_k,max_v_over_c,mean_burn_frac,gw_peak_strain_40mpc,gw_freq_hz,lin_mom_err,ang_mom_err,energy_rel_drift"
        )
        .unwrap();
        println!("WRITING MERGER CSV: {}", p.display());
        f
    });

    for sc in CompactScenario::ALL {
        let mut sim = CompactMergerSim::new(sc, particles);
        let mut peak_t_overall = sim.diag.peak_temp_k;
        let mut peak_rho_overall = sim.diag.peak_rho_kg_m3;
        let mut max_v_overall = sim.diag.max_speed_over_c;
        for _ in 0..steps {
            sim.step(None);
            peak_t_overall = peak_t_overall.max(sim.diag.peak_temp_k);
            peak_rho_overall = peak_rho_overall.max(sim.diag.peak_rho_kg_m3);
            max_v_overall = max_v_overall.max(sim.diag.max_speed_over_c);
        }
        let acc_msun = sim
            .black_hole
            .map(|b| b.accreted_mass_kg / SOLAR_MASS_KG)
            .unwrap_or(0.0);
        println!(
            "{:14} | t={:9.3e}s | alive={:3}/{} | M_acc={:.4} Msun | T_pk={:.2e} K | v_max={:.3}c | burn={:4.1}% | h_pk={:.2e} | dP={:.1e} dL={:.1e}",
            sc.slug(),
            sim.diag.time_s,
            sim.diag.alive_particles,
            sim.particles.len(),
            acc_msun,
            peak_t_overall,
            max_v_overall,
            sim.diag.mean_burn_frac * 100.0,
            sim.diag.gw_peak_strain,
            sim.diag.linear_momentum_err,
            sim.diag.angular_momentum_err
        );
        if let Some(f) = csv_file.as_mut() {
            writeln!(
                f,
                "{},{},{},{:.6e},{},{:.6},{:.6e},{:.6e},{:.5},{:.5},{:.6e},{:.2},{:.4e},{:.4e},{:.4e}",
                sc.slug(),
                particles,
                steps,
                sim.diag.time_s,
                sim.diag.alive_particles,
                acc_msun,
                peak_rho_overall,
                peak_t_overall,
                max_v_overall,
                sim.diag.mean_burn_frac,
                sim.diag.gw_peak_strain,
                sim.diag.gw_freq_hz,
                sim.diag.linear_momentum_err,
                sim.diag.angular_momentum_err,
                sim.diag.energy_rel_drift
            )
            .unwrap();
        }
    }
}
