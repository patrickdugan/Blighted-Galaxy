//! Unified 3D thermal + degenerate SPH hydrodynamics engine for:
//! - Colliding Neutron Stars (SLy4 TOV equilibrium + 2.5PN GW inspiral + kilonova shocks)
//! - Colliding Electron Stars / White Dwarfs (Chandrasekhar Fermi EOS + C/O Type Ia ignition)
//! - Black Holes Eating Stars (Paczynski-Wiita + Kerr Lense-Thirring TDEs + conservative horizon accretion)
//!
//! Includes:
//! - Flat-grid O(N) compact-support SPH neighbor search with adaptive h_i = eta (m_i/rho_i)^(1/3)
//!   and grad-h Omega_i variational correction.
//! - Monaghan (1997) + Balsara (1995) shear-suppressed artificial viscosity and exact shock heating.
//! - Dual self-gravity backend: exact pair-symmetric Poisson-matched M4 (`DirectExact`, machine-precision
//!   momentum conservation) and flat-arena 3D Barnes-Hut octree (`BarnesHut`, O(N log N)).
//! - Exact velocity/acceleration mass-quadrupole gravitational-wave strain h_+(t), h_x(t) and 2.5PN
//!   Peters-Mathews inspiral reaction.

use crate::kerr::KerrGeometry;
use crate::neutron_star::{neutron_profile_for_mass, NeutronStarEos, NeutronStarProfile};
use crate::physics::{C_SI, G_SI, SOLAR_MASS_KG};
use crate::sph3::{self, V3};
use crate::sph_gravity_kernel;
use crate::white_dwarf::{
    profile_for_mass, ATOMIC_MASS_UNIT_KG, DegenerateElectrons, WhiteDwarfProfile,
};
use std::collections::{HashMap, VecDeque};
use std::f64::consts::PI;

pub const K_BOLTZMANN_SI: f64 = 1.380_649e-23;
pub const A_RAD_SI: f64 = 7.565_733_25e-16; // Radiation density constant (J m^-3 K^-4)
pub const SOLAR_RADIUS_M: f64 = 6.957e8;
pub const MPC_M: f64 = 3.085_677_581_491_367e22;
/// Reference distance for LIGO/Virgo-style strain scaling (GW170817 = 40 Mpc).
pub const GW_REF_DIST_M: f64 = 40.0 * MPC_M;
/// Eddington luminosity constant for electron scattering: 4 pi G m_p c / sigma_T (~1.26e31 W / M_sun).
pub const EDDINGTON_W_PER_MSUN: f64 = 1.257e31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactScenario {
    /// Two 1.40 + 1.35 M_sun SLy4 neutron stars spiraling in via 2.5PN GW emission & colliding.
    BinaryNeutronStarMerger,
    /// Two 0.95 + 0.85 M_sun electron-degenerate white dwarfs colliding ("White Dwarf Super Shotgun").
    WhiteDwarfSuperShotgun,
    /// Tight 0.80 + 0.55 M_sun electron-star binary: Roche-lobe overflow & double-degenerate merger.
    ElectronStarBinaryMerger,
    /// Spinning 1,000 M_sun Kerr IMBH devouring a 0.65 M_sun electron-degenerate white dwarf.
    BlackHoleEatingWhiteDwarf,
    /// Rapidly spinning 6.0 M_sun Kerr BH (a*=0.92) ripping apart & swallowing a 1.40 M_sun neutron star.
    BlackHoleEatingNeutronStar,
    /// Spinning 10^5 M_sun SMBH eating a 1.0 M_sun Lane-Emden solar-type star (classic luminous TDE).
    BlackHoleEatingSunStar,
}

impl CompactScenario {
    pub const ALL: [Self; 6] = [
        Self::BinaryNeutronStarMerger,
        Self::WhiteDwarfSuperShotgun,
        Self::ElectronStarBinaryMerger,
        Self::BlackHoleEatingWhiteDwarf,
        Self::BlackHoleEatingNeutronStar,
        Self::BlackHoleEatingSunStar,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::BinaryNeutronStarMerger => "bns-merger",
            Self::WhiteDwarfSuperShotgun => "wd-shotgun",
            Self::ElectronStarBinaryMerger => "wd-spiral",
            Self::BlackHoleEatingWhiteDwarf => "bh-eats-wd",
            Self::BlackHoleEatingNeutronStar => "bh-eats-ns",
            Self::BlackHoleEatingSunStar => "bh-eats-star",
        }
    }

    pub fn from_slug(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|sc| sc.slug() == low)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::BinaryNeutronStarMerger => "1 // BINARY NEUTRON STAR COLLISION (SLy4 TOV + 2.5PN GW)",
            Self::WhiteDwarfSuperShotgun => "2 // ELECTRON-STAR SUPER SHOTGUN (WD+WD TYPE Ia IGNITION)",
            Self::ElectronStarBinaryMerger => "3 // ELECTRON-STAR BINARY MERGER (ROCHE MASS TRANSFER)",
            Self::BlackHoleEatingWhiteDwarf => "4 // KERR BLACK HOLE EATING ELECTRON STAR (1000 M_SUN TDE)",
            Self::BlackHoleEatingNeutronStar => "5 // KERR BLACK HOLE EATING NEUTRON STAR (a*=0.95 TIDAL RIP)",
            Self::BlackHoleEatingSunStar => "6 // SUPERMASSIVE BLACK HOLE EATING SUN STAR (10^5 M_SUN TDE)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::BinaryNeutronStarMerger => "NS+NS MERGER",
            Self::WhiteDwarfSuperShotgun => "WD SHOTGUN",
            Self::ElectronStarBinaryMerger => "WD+WD SPIRAL",
            Self::BlackHoleEatingWhiteDwarf => "BH EATS WD",
            Self::BlackHoleEatingNeutronStar => "BH EATS NS",
            Self::BlackHoleEatingSunStar => "BH EATS STAR",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::BinaryNeutronStarMerger => {
                "1.40 + 1.35 M_sun SLy4 neutron stars | GW chirp + Kelvin-Helmholtz shear + kilonova tails"
            }
            Self::WhiteDwarfSuperShotgun => {
                "0.95 + 0.85 M_sun C/O white dwarfs | Chandrasekhar Fermi EOS + thermonuclear detonation"
            }
            Self::ElectronStarBinaryMerger => {
                "0.80 + 0.55 M_sun white dwarfs | Inverted R~M^(-1/3) Roche overflow + hot accretion belt"
            }
            Self::BlackHoleEatingWhiteDwarf => {
                "1,000 M_sun Kerr BH (a*=0.85) + 0.65 M_sun WD | Relativistic precession + shock circularization"
            }
            Self::BlackHoleEatingNeutronStar => {
                "4.2 M_sun Kerr BH (a*=0.95) + 1.40 M_sun NS | Foucart prograde ISCO tidal rip + GRB jet"
            }
            Self::BlackHoleEatingSunStar => {
                "10^5 M_sun Kerr SMBH (a*=0.75) + 1.0 M_sun star | Spaghettification + fallback Eddington disc"
            }
        }
    }

    pub fn has_black_hole(self) -> bool {
        matches!(
            self,
            Self::BlackHoleEatingWhiteDwarf
                | Self::BlackHoleEatingNeutronStar
                | Self::BlackHoleEatingSunStar
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CompactEos {
    /// Relativistic zero-temperature electron degeneracy + C/O ion/radiation thermal pressure.
    ElectronDegenerate {
        mu_e: f64,
        mu_ion: f64,
        allow_nuclear_burn: bool,
    },
    /// SLy4 nuclear-matter cold pressure (virially matched to TOV radius) + hybrid thermal Gamma_th.
    NeutronNuclear {
        eos: NeutronStarEos,
        /// Virial scale aligning Newtonian SPH self-gravity radius with the exact GR TOV radius.
        tov_virial_scale: f64,
        gamma_th: f64,
    },
    /// Pure thermal gamma=5/3 ideal-gas / radiation polytrope (for main-sequence stars).
    PolytropeThermal { gamma: f64, mu_ion: f64 },
}

impl CompactEos {
    pub fn cold_pressure_pa(self, rho: f64) -> f64 {
        if !rho.is_finite() || rho <= 0.0 {
            return 0.0;
        }
        match self {
            Self::ElectronDegenerate { mu_e, .. } => {
                DegenerateElectrons { mu_e }.pressure_pa(rho)
            }
            Self::NeutronNuclear {
                eos,
                tov_virial_scale,
                ..
            } => eos.pressure_pa(rho) / tov_virial_scale.max(0.1),
            Self::PolytropeThermal { .. } => 0.0,
        }
    }

    pub fn cold_internal_energy_j_kg(self, rho: f64) -> f64 {
        if !rho.is_finite() || rho <= 0.0 {
            return 0.0;
        }
        match self {
            Self::ElectronDegenerate { mu_e, .. } => {
                DegenerateElectrons { mu_e }.internal_energy_j_kg(rho)
            }
            Self::NeutronNuclear {
                eos,
                tov_virial_scale,
                ..
            } => eos.internal_energy_j_kg(rho) / tov_virial_scale.max(0.1),
            Self::PolytropeThermal { .. } => 0.0,
        }
    }

    pub fn cold_dp_drho(self, rho: f64) -> f64 {
        if !rho.is_finite() || rho <= 0.0 {
            return 0.0;
        }
        match self {
            Self::ElectronDegenerate { mu_e, .. } => {
                DegenerateElectrons { mu_e }.dp_drho_m2_s2(rho)
            }
            Self::NeutronNuclear {
                eos,
                tov_virial_scale,
                ..
            } => eos.dp_drho_m2_s2(rho) / tov_virial_scale.max(0.1),
            Self::PolytropeThermal { .. } => 0.0,
        }
    }

    /// Return `(P_total, P_thermal, c_sound, T_kelvin)` from density `rho` and specific thermal energy `u_th`.
    pub fn thermo_state(self, rho: f64, u_th: f64) -> (f64, f64, f64, f64) {
        let rho = rho.max(1e-12);
        let u = u_th.max(0.0);
        match self {
            Self::ElectronDegenerate { mu_ion, .. } => {
                let p_cold = self.cold_pressure_pa(rho);
                let cs2_cold = self.cold_dp_drho(rho);
                let temp = solve_ion_rad_temperature(rho, u, mu_ion);
                let p_ion = rho * K_BOLTZMANN_SI * temp / (mu_ion * ATOMIC_MASS_UNIT_KG);
                let p_rad = (1.0 / 3.0) * A_RAD_SI * temp.powi(4);
                let p_th = p_ion + p_rad;
                let p_tot = p_cold + p_th;
                let cs2_th = (5.0 / 3.0) * p_ion / rho + (4.0 / 3.0) * p_rad / rho;
                let cs = (cs2_cold + cs2_th).clamp(0.0, 0.85 * C_SI * C_SI).sqrt();
                (p_tot, p_th, cs, temp)
            }
            Self::NeutronNuclear { gamma_th, .. } => {
                let p_cold = self.cold_pressure_pa(rho);
                let cs2_cold = self.cold_dp_drho(rho);
                let p_th = (gamma_th - 1.0) * rho * u;
                let p_tot = p_cold + p_th;
                let cs2_th = gamma_th * p_th / rho;
                let cs = (cs2_cold + cs2_th).clamp(0.0, 0.92 * C_SI * C_SI).sqrt();
                // Map baryon thermal energy u_th (J/kg) into nuclear plasma temperature:
                // E_th/nucleon = u_th * m_n -> k_B T ~ (2/3) E_th (caps near 8e11 K ~ 70 MeV).
                let t_ideal = (2.0 / 3.0) * u * ATOMIC_MASS_UNIT_KG / K_BOLTZMANN_SI;
                let temp = (1.0e8 + t_ideal).min(8.0e11);
                (p_tot, p_th, cs, temp)
            }
            Self::PolytropeThermal { gamma, mu_ion } => {
                let p_th = (gamma - 1.0) * rho * u;
                let cs = (gamma * p_th / rho).clamp(0.0, 0.8 * C_SI * C_SI).sqrt();
                let temp = solve_ion_rad_temperature(rho, u, mu_ion);
                (p_th, p_th, cs, temp)
            }
        }
    }
}

/// Solve `u = (3/2)(k_B / (mu m_u)) T + (a_rad / rho) T^4` for `T >= 0` with damped Newton.
fn solve_ion_rad_temperature(rho: f64, u_th: f64, mu_ion: f64) -> f64 {
    if u_th <= 0.0 || !u_th.is_finite() {
        return 1.0e4;
    }
    let c_v = 1.5 * K_BOLTZMANN_SI / (mu_ion * ATOMIC_MASS_UNIT_KG);
    let b_rad = A_RAD_SI / rho.max(1e-12);
    let t_gas = u_th / c_v;
    let t_rad = (u_th / b_rad).powf(0.25);
    let mut t = t_gas.min(t_rad).max(1.0);
    for _ in 0..7 {
        let t3 = t * t * t;
        let f = c_v * t + b_rad * t3 * t - u_th;
        let df = c_v + 4.0 * b_rad * t3;
        if df <= 0.0 || !df.is_finite() {
            break;
        }
        let next = (t - f / df).max(1.0);
        if (next - t).abs() <= 1e-6 * next {
            t = next;
            break;
        }
        t = next;
    }
    t
}

/// Lane-Emden `n = 1.5` (gamma = 5/3) dimensionless stellar profile scaled to `(M, R)`.
#[derive(Clone, Debug)]
pub struct LaneEmdenProfile {
    pub mass_kg: f64,
    pub radius_m: f64,
    pub rho_c_kg_m3: f64,
    pub k_poly: f64,
    pub radii_m: Vec<f64>,
    pub enclosed_mass_kg: Vec<f64>,
    pub densities: Vec<f64>,
    pub pressures: Vec<f64>,
}

impl LaneEmdenProfile {
    pub fn solve_n15(mass_kg: f64, radius_m: f64) -> Self {
        let dxi = 0.002;
        let mut xi = 1e-4_f64;
        let mut theta = 1.0 - xi * xi / 6.0;
        let mut dtheta = -xi / 3.0;
        let mut xis = vec![0.0, xi];
        let mut thetas = vec![1.0, theta];
        let mut dthetas = vec![0.0, dtheta];
        for _ in 0..5000 {
            let deriv = |x: f64, th: f64, dth: f64| -> (f64, f64) {
                let th_pos = th.max(0.0);
                (dth, -2.0 * dth / x - th_pos.powf(1.5))
            };
            let (k1a, k1b) = deriv(xi, theta, dtheta);
            let (k2a, k2b) = deriv(xi + 0.5 * dxi, theta + 0.5 * dxi * k1a, dtheta + 0.5 * dxi * k1b);
            let (k3a, k3b) = deriv(xi + 0.5 * dxi, theta + 0.5 * dxi * k2a, dtheta + 0.5 * dxi * k2b);
            let (k4a, k4b) = deriv(xi + dxi, theta + dxi * k3a, dtheta + dxi * k3b);
            let th_n = theta + (dxi / 6.0) * (k1a + 2.0 * k2a + 2.0 * k3a + k4a);
            let dth_n = dtheta + (dxi / 6.0) * (k1b + 2.0 * k2b + 2.0 * k3b + k4b);
            if th_n <= 0.0 {
                let frac = (theta / (theta - th_n).max(1e-30)).clamp(0.0, 1.0);
                let xi_s = xi + dxi * frac;
                let dth_s = dtheta + (dth_n - dtheta) * frac;
                xis.push(xi_s);
                thetas.push(0.0);
                dthetas.push(dth_s);
                break;
            }
            xi += dxi;
            theta = th_n;
            dtheta = dth_n;
            xis.push(xi);
            thetas.push(theta);
            dthetas.push(dtheta);
        }
        let xi1 = *xis.last().unwrap();
        let neg_dtheta1 = -(*dthetas.last().unwrap());
        let rho_mean = mass_kg / ((4.0 / 3.0) * PI * radius_m.powi(3));
        // Classic Lane-Emden relation: rho_c / rho_mean = xi1 / (3 |theta'(xi1)|) ≈ 5.9907 for n=1.5.
        let rho_c = rho_mean * xi1 / (3.0 * neg_dtheta1);
        let alpha = radius_m / xi1;
        // alpha^2 = (n+1) K rho_c^(1/n - 1) / (4 pi G) -> for n=1.5: 2.5 K rho_c^(-1/3) / (4 pi G)
        let k_poly = (4.0 * PI * G_SI * alpha * alpha / 2.5) * rho_c.powf(1.0 / 3.0);

        let mut radii_m = Vec::with_capacity(xis.len());
        let mut enclosed_mass_kg = Vec::with_capacity(xis.len());
        let mut densities = Vec::with_capacity(xis.len());
        let mut pressures = Vec::with_capacity(xis.len());
        for i in 0..xis.len() {
            let r = xis[i] * alpha;
            let rho = rho_c * thetas[i].max(0.0).powf(1.5);
            let p = k_poly * rho.powf(5.0 / 3.0);
            let m = if i == 0 {
                0.0
            } else {
                4.0 * PI * alpha.powi(3) * rho_c * (-xis[i] * xis[i] * dthetas[i]).max(0.0)
            };
            radii_m.push(r);
            enclosed_mass_kg.push(m.min(mass_kg));
            densities.push(rho);
            pressures.push(p);
        }
        *enclosed_mass_kg.last_mut().unwrap() = mass_kg;
        Self {
            mass_kg,
            radius_m,
            rho_c_kg_m3: rho_c,
            k_poly,
            radii_m,
            enclosed_mass_kg,
            densities,
            pressures,
        }
    }

    pub fn radius_at_mass_fraction(&self, frac: f64) -> f64 {
        let f = frac.clamp(0.0, 1.0);
        if f <= 0.0 {
            return 0.0;
        }
        if f >= 1.0 {
            return self.radius_m;
        }
        let target = f * self.mass_kg;
        let i = self.enclosed_mass_kg.partition_point(|&m| m < target);
        if i == 0 {
            return self.radii_m[0];
        }
        if i >= self.radii_m.len() {
            return self.radius_m;
        }
        let dm = (self.enclosed_mass_kg[i] - self.enclosed_mass_kg[i - 1]).max(1e-30);
        let t = ((target - self.enclosed_mass_kg[i - 1]) / dm).clamp(0.0, 1.0);
        self.radii_m[i - 1] + (self.radii_m[i] - self.radii_m[i - 1]) * t
    }

    pub fn density_and_u_at(&self, r_m: f64) -> (f64, f64) {
        if r_m <= 0.0 {
            let rho = self.rho_c_kg_m3;
            let p = self.k_poly * rho.powf(5.0 / 3.0);
            return (rho, 1.5 * p / rho);
        }
        if r_m >= self.radius_m {
            return (0.0, 0.0);
        }
        let i = self.radii_m.partition_point(|&r| r < r_m);
        if i == 0 || i >= self.radii_m.len() {
            return (0.0, 0.0);
        }
        let dr = (self.radii_m[i] - self.radii_m[i - 1]).max(1e-30);
        let t = ((r_m - self.radii_m[i - 1]) / dr).clamp(0.0, 1.0);
        let rho = self.densities[i - 1] + (self.densities[i] - self.densities[i - 1]) * t;
        let p = self.pressures[i - 1] + (self.pressures[i] - self.pressures[i - 1]) * t;
        let u = if rho > 1e-12 { 1.5 * p / rho } else { 0.0 };
        (rho, u)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GravitySolver {
    /// Pair-symmetric exact O(N^2) Poisson-matched M4 self-gravity.
    DirectExact,
    /// Flat-arena 3D Barnes-Hut octree with opening angle `theta` (O(N log N)).
    BarnesHut { theta: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct HydroParticle {
    pub pos_m: V3,
    pub vel_m_s: V3,
    pub acc_m_s2: V3,
    pub mass_kg: f64,
    pub u_th_j_kg: f64,
    pub du_dt: f64,
    pub rho_kg_m3: f64,
    pub h_m: f64,
    pub omega: f64,
    pub pressure_pa: f64,
    pub p_thermal_pa: f64,
    pub sound_speed_m_s: f64,
    pub temp_k: f64,
    pub div_v: f64,
    pub curl_v: f64,
    pub burn_frac: f64,
    pub star_id: u8,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BlackHoleBody {
    pub pos_m: V3,
    pub vel_m_s: V3,
    pub acc_m_s2: V3,
    pub mass_kg: f64,
    pub initial_mass_kg: f64,
    /// Dimensionless Kerr spin a* in [-0.998, 0.998], aligned along +Z spin axis.
    pub spin: f64,
    /// Horizon swallowing radius (m).
    pub capture_radius_m: f64,
    pub accreted_mass_kg: f64,
    pub accreted_count: usize,
    /// Smoothed mass accretion rate dM/dt (kg/s).
    pub mdot_kg_s: f64,
    /// Radiative accretion luminosity L = eta_kerr(a*) * dM/dt * c^2 (W).
    pub luminosity_w: f64,
    /// Eddington ratio L / L_Edd.
    pub eddington_ratio: f64,
}

impl BlackHoleBody {
    pub fn new(mass_kg: f64, spin: f64, pos_m: V3, vel_m_s: V3, capture_scale_rs: f64) -> Self {
        let rs = 2.0 * G_SI * mass_kg / (C_SI * C_SI);
        Self {
            pos_m,
            vel_m_s,
            acc_m_s2: V3::default(),
            mass_kg,
            initial_mass_kg: mass_kg,
            spin: spin.clamp(-0.995, 0.995),
            capture_radius_m: rs * capture_scale_rs.max(1.05),
            accreted_mass_kg: 0.0,
            accreted_count: 0,
            mdot_kg_s: 0.0,
            luminosity_w: 0.0,
            eddington_ratio: 0.0,
        }
    }

    pub fn schwarzschild_radius_m(&self) -> f64 {
        2.0 * G_SI * self.mass_kg / (C_SI * C_SI)
    }

    pub fn kerr_geometry(&self) -> KerrGeometry {
        KerrGeometry::new(self.mass_kg, self.spin).unwrap()
    }

    /// Spin-calibrated pseudo-Newtonian horizon scale `r_pw = r_ISCO(a*) / 3` so that
    /// `Phi_PW(r) = -G M / (r - r_pw)` reproduces the exact Kerr prograde ISCO radius
    /// (`r_ISCO = 3 r_pw`; for `a* = 0`, `r_pw = 2 r_g = r_s` recovers exact Paczynski-Wiita).
    pub fn effective_pw_radius_m(&self) -> f64 {
        let k = self.kerr_geometry();
        let isco_rg = k.isco_rg(1).unwrap_or(6.0);
        (isco_rg / 3.0) * k.r_g_m
    }

    /// Kerr outer event horizon radius `r_+ = (1 + sqrt(1 - a*^2)) r_g` in metres.
    pub fn event_horizon_m(&self) -> f64 {
        let k = self.kerr_geometry();
        k.outer_horizon_rg() * k.r_g_m
    }

    /// Radiative efficiency eta = 1 - E_ISCO(a*) from exact Kerr geodesic energy.
    pub fn radiative_efficiency(&self) -> f64 {
        let k = self.kerr_geometry();
        if let Some(isco) = k.isco_rg(1) {
            if let Some(circ) = k.circular_timelike(isco + 1e-4, 1) {
                return (1.0 - circ.energy).clamp(0.057, 0.42);
            }
        }
        0.057
    }
}

/// Visual/physical bipolar jet plasma knot launched by active horizon accretion.
#[derive(Clone, Copy, Debug)]
pub struct JetKnot {
    pub pos_m: V3,
    pub vel_m_s: V3,
    pub age_s: f64,
    pub max_age_s: f64,
    pub intensity: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GwSample {
    pub time_s: f64,
    pub h_plus: f64,
    pub h_cross: f64,
    pub freq_hz: f64,
    pub lum_w: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AccretionSample {
    pub time_s: f64,
    pub mdot_kg_s: f64,
    pub eddington_ratio: f64,
    pub accreted_solar: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SimulationDiagnostics {
    pub time_s: f64,
    pub step_count: u64,
    pub dt_s: f64,
    pub alive_particles: usize,
    pub peak_rho_kg_m3: f64,
    pub peak_temp_k: f64,
    pub max_speed_over_c: f64,
    pub mean_burn_frac: f64,
    pub total_energy_j: f64,
    pub energy_rel_drift: f64,
    pub linear_momentum_err: f64,
    pub angular_momentum_err: f64,
    pub binary_separation_m: f64,
    pub gw_h_plus: f64,
    pub gw_h_cross: f64,
    pub gw_peak_strain: f64,
    pub gw_freq_hz: f64,
    pub gw_lum_w: f64,
    pub gw_inspiral_active: bool,
    pub tidal_beta: f64,
    pub tidal_radius_m: f64,
}

#[derive(Clone, Debug)]
pub struct CompactMergerSim {
    pub scenario: CompactScenario,
    pub eos: CompactEos,
    pub gravity: GravitySolver,
    pub particles: Vec<HydroParticle>,
    pub black_hole: Option<BlackHoleBody>,
    pub jet_knots: Vec<JetKnot>,
    pub gw_history: VecDeque<GwSample>,
    pub accretion_history: VecDeque<AccretionSample>,
    pub diag: SimulationDiagnostics,
    pub initial_energy_j: f64,
    pub initial_momentum: V3,
    pub initial_ang_momentum: V3,
    pub initial_mass_kg: f64,
    /// Visual reference scale (world metres corresponding to half-height of default camera view).
    pub view_radius_m: f64,
    /// Nominal per-step timestep and real-time playback speed (sim seconds per real second).
    pub nominal_dt_s: f64,
    pub default_sim_rate: f64,
    /// Adaptive SPH kernel parameter h_i = eta * (m_i / rho_i)^(1/3).
    pub eta: f64,
    pub min_h_m: f64,
    pub max_h_m: f64,
    pub visc_alpha: f64,
    pub visc_beta: f64,
    /// Optional gentle radiative cooling timescale for TDE discs (0 = strictly adiabatic).
    pub cooling_time_s: f64,
    /// Enables 2.5PN Peters-Mathews inspiral damping on binary COM separation prior to contact.
    pub gw_reaction_enabled: bool,
    pub gw_contact_radius_m: f64,
    /// Worker threads used for parallel SPH density/Balsara/Barnes-Hut passes.
    pub worker_threads: usize,
    /// Metadata for mass-radius diagram markers.
    pub body_markers: Vec<(&'static str, f64, f64, bool)>, // (label, M_sun, R_m, is_ns)
    /// Phase tracker for instantaneous GW frequency extraction.
    prev_gw_phase: f64,
    has_prev_gw_phase: bool,
    jet_rng: u64,
}

// ============================================================================
// 3D FLAT-ARENA BARNES-HUT OCTREE (O(N log N) SELF-GRAVITY)
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct OctNode {
    center: V3,
    half_size: f64,
    com: V3,
    mass: f64,
    h_mean: f64,
    /// -1 = empty, >=0 = leaf particle index, -2 = internal node with children.
    particle: i32,
    children: [i32; 8],
}

impl OctNode {
    fn empty(center: V3, half_size: f64) -> Self {
        Self {
            center,
            half_size,
            com: V3::default(),
            mass: 0.0,
            h_mean: 0.0,
            particle: -1,
            children: [-1; 8],
        }
    }
}

struct BarnesHutTree {
    nodes: Vec<OctNode>,
}

impl BarnesHutTree {
    fn build(particles: &[HydroParticle]) -> Self {
        let mut min_p = V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max_p = V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut alive_n = 0usize;
        for p in particles {
            if !p.alive {
                continue;
            }
            alive_n += 1;
            min_p.x = min_p.x.min(p.pos_m.x);
            min_p.y = min_p.y.min(p.pos_m.y);
            min_p.z = min_p.z.min(p.pos_m.z);
            max_p.x = max_p.x.max(p.pos_m.x);
            max_p.y = max_p.y.max(p.pos_m.y);
            max_p.z = max_p.z.max(p.pos_m.z);
        }
        if alive_n == 0 {
            return Self { nodes: Vec::new() };
        }
        let center = (min_p + max_p) * 0.5;
        let span = (max_p.x - min_p.x)
            .max(max_p.y - min_p.y)
            .max(max_p.z - min_p.z)
            .max(1.0);
        let mut tree = Self {
            nodes: Vec::with_capacity(alive_n * 3),
        };
        tree.nodes.push(OctNode::empty(center, span * 0.55));
        for (idx, p) in particles.iter().enumerate() {
            if p.alive {
                tree.insert(0, idx, particles, 0);
            }
        }
        tree.finalize(0);
        tree
    }

    fn octant(center: V3, pos: V3) -> usize {
        let mut o = 0;
        if pos.x >= center.x {
            o |= 1;
        }
        if pos.y >= center.y {
            o |= 2;
        }
        if pos.z >= center.z {
            o |= 4;
        }
        o
    }

    fn child_center(center: V3, half: f64, oct: usize) -> V3 {
        let q = half * 0.5;
        V3::new(
            center.x + if oct & 1 != 0 { q } else { -q },
            center.y + if oct & 2 != 0 { q } else { -q },
            center.z + if oct & 4 != 0 { q } else { -q },
        )
    }

    fn insert(&mut self, node_idx: usize, p_idx: usize, particles: &[HydroParticle], depth: usize) {
        let p = &particles[p_idx];
        let state = self.nodes[node_idx].particle;
        if state == -1 {
            // Empty leaf
            let n = &mut self.nodes[node_idx];
            n.particle = p_idx as i32;
            n.mass = p.mass_kg;
            n.com = p.pos_m * p.mass_kg;
            n.h_mean = p.h_m * p.mass_kg;
            return;
        }
        if depth >= 22 {
            // Coincident guard: accumulate into leaf monopole
            let n = &mut self.nodes[node_idx];
            n.mass += p.mass_kg;
            n.com += p.pos_m * p.mass_kg;
            n.h_mean += p.h_m * p.mass_kg;
            return;
        }
        if state >= 0 {
            // Subdivide leaf
            let old_p = state as usize;
            self.nodes[node_idx].particle = -2;
            let c = self.nodes[node_idx].center;
            let hs = self.nodes[node_idx].half_size;
            let old_oct = Self::octant(c, particles[old_p].pos_m);
            let child_idx = self.ensure_child(node_idx, old_oct, c, hs);
            self.insert(child_idx, old_p, particles, depth + 1);
        }
        // Accumulate monopole and descend
        {
            let n = &mut self.nodes[node_idx];
            n.mass += p.mass_kg;
            n.com += p.pos_m * p.mass_kg;
            n.h_mean += p.h_m * p.mass_kg;
        }
        let c = self.nodes[node_idx].center;
        let hs = self.nodes[node_idx].half_size;
        let oct = Self::octant(c, p.pos_m);
        let child_idx = self.ensure_child(node_idx, oct, c, hs);
        self.insert(child_idx, p_idx, particles, depth + 1);
    }

    fn ensure_child(&mut self, node_idx: usize, oct: usize, center: V3, half: f64) -> usize {
        let existing = self.nodes[node_idx].children[oct];
        if existing >= 0 {
            return existing as usize;
        }
        let idx = self.nodes.len();
        self.nodes
            .push(OctNode::empty(Self::child_center(center, half, oct), half * 0.5));
        self.nodes[node_idx].children[oct] = idx as i32;
        idx
    }

    fn finalize(&mut self, node_idx: usize) {
        let m = self.nodes[node_idx].mass;
        if m > 0.0 {
            self.nodes[node_idx].com = self.nodes[node_idx].com / m;
            self.nodes[node_idx].h_mean /= m;
        }
        let children = self.nodes[node_idx].children;
        for c in children {
            if c >= 0 {
                self.finalize(c as usize);
            }
        }
    }

    fn accel_and_phi(&self, p_idx: usize, pos: V3, h_i: f64, theta: f64) -> (V3, f64) {
        if self.nodes.is_empty() {
            return (V3::default(), 0.0);
        }
        let mut acc = V3::default();
        let mut phi = 0.0;
        let mut stack = [0usize; 96];
        let mut sp = 1usize;
        stack[0] = 0;

        while sp > 0 {
            sp -= 1;
            let n = &self.nodes[stack[sp]];
            if n.mass <= 0.0 {
                continue;
            }
            if n.particle == p_idx as i32 {
                continue;
            }
            let d = n.com - pos;
            let r2 = d.len_sq();
            let r = r2.sqrt();
            if n.particle >= 0 || (r > 0.0 && (2.0 * n.half_size) < theta * r) {
                if r > 1e-12 {
                    let h_eff = 0.5 * (h_i + n.h_mean);
                    let dphi_dr = sph_gravity_kernel::radial_derivative(r, h_eff);
                    acc += d * (G_SI * n.mass * dphi_dr / r);
                    phi += G_SI * n.mass * sph_gravity_kernel::potential(r, h_eff);
                }
            } else {
                for &c in &n.children {
                    if c >= 0 && sp < stack.len() {
                        stack[sp] = c as usize;
                        sp += 1;
                    }
                }
            }
        }
        (acc, phi)
    }
}

// ============================================================================
// COMPACT MERGER & TDE SIMULATION IMPLEMENTATION
// ============================================================================

/// Cross product for 3D vectors (angular momentum, curl, Lense-Thirring).
#[inline]
pub fn cross3(a: V3, b: V3) -> V3 {
    V3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

/// Seed a 3D spherical star from an arbitrary radius(mass_fraction) CDF using
/// antipodal Fibonacci-stratified shells (exact COM and zero net momentum).
fn seed_star_from_cdf<F>(
    total_mass_kg: f64,
    center_m: V3,
    vel_m_s: V3,
    count: usize,
    star_id: u8,
    radius_for_frac: F,
    u_th_for_radius: impl Fn(f64) -> f64,
) -> Vec<HydroParticle>
where
    F: Fn(f64) -> f64,
{
    let count = (count / 2).max(4) * 2;
    let half = count / 2;
    let golden = PI * (3.0 - 5.0_f64.sqrt());
    let m_each = total_mass_kg / count as f64;
    let r_outer = radius_for_frac(1.0).max(1.0);
    let h_init = (4.0 * PI * r_outer.powi(3) / (3.0 * count as f64)).cbrt() * 1.3;
    let mut out = Vec::with_capacity(count);
    for i in 0..half {
        let frac = (i as f64 + 0.5) / half as f64;
        // Golden spiral on the unit sphere; shell-stratified radius from CDF.
        let z = 1.0 - 2.0 * (((i * 2654435761usize) % half) as f64 + 0.5) / half as f64;
        let phi = i as f64 * golden;
        let xy = (1.0 - z * z).max(0.0).sqrt();
        let dir = V3::new(xy * phi.cos(), xy * phi.sin(), z);
        let r = radius_for_frac(frac) * 0.985;
        let disp = dir * r;
        let u0 = u_th_for_radius(r);
        for sign in [1.0, -1.0] {
            out.push(HydroParticle {
                pos_m: center_m + disp * sign,
                vel_m_s: vel_m_s,
                acc_m_s2: V3::default(),
                mass_kg: m_each,
                u_th_j_kg: u0,
                du_dt: 0.0,
                rho_kg_m3: 1.0,
                h_m: h_init,
                omega: 1.0,
                pressure_pa: 0.0,
                p_thermal_pa: 0.0,
                sound_speed_m_s: 1.0,
                temp_k: 1.0e5,
                div_v: 0.0,
                curl_v: 0.0,
                burn_frac: 0.0,
                star_id,
                alive: true,
            });
        }
    }
    out
}

/// Compute exact virial scale `3 * integral(P_TOV dV) / |W_Newt|` so an isolated TOV
/// neutron star sits in Newtonian-SPH hydrostatic equilibrium at its exact GR TOV radius.
fn compute_tov_virial_scale(profile: &NeutronStarProfile) -> f64 {
    let mut three_p_dv = 0.0;
    let mut w_newt = 0.0;
    for s in profile.shells.windows(2) {
        let r0 = s[0].radius_m;
        let r1 = s[1].radius_m;
        let dr = r1 - r0;
        let rm = 0.5 * (r0 + r1);
        if rm <= 0.0 || dr <= 0.0 {
            continue;
        }
        let pm = 0.5 * (s[0].pressure_pa + s[1].pressure_pa);
        let dv = 4.0 * PI * rm * rm * dr;
        three_p_dv += 3.0 * pm * dv;
        let dm = s[1].grav_mass_kg - s[0].grav_mass_kg;
        let m_enc = 0.5 * (s[0].grav_mass_kg + s[1].grav_mass_kg);
        w_newt += G_SI * m_enc * dm / rm;
    }
    if w_newt > 0.0 {
        (three_p_dv / w_newt).clamp(1.0, 2.6)
    } else {
        1.55
    }
}

/// Gently relax an isolated star (20 damped steps) so SPH particles settle onto a
/// low-noise glass equilibrium before entering a binary collision or BH encounter.
fn relax_isolated_star(
    particles: &mut [HydroParticle],
    eos: CompactEos,
    eta: f64,
    min_h: f64,
    max_h: f64,
    dt_s: f64,
    steps: usize,
) {
    if particles.len() < 4 || steps == 0 {
        return;
    }
    // Preserve original center and bulk velocity
    let mut total_m = 0.0;
    let mut com = V3::default();
    let mut vel = V3::default();
    for p in particles.iter() {
        total_m += p.mass_kg;
        com += p.pos_m * p.mass_kg;
        vel += p.vel_m_s * p.mass_kg;
    }
    com = com / total_m;
    vel = vel / total_m;
    for p in particles.iter_mut() {
        p.pos_m -= com;
        p.vel_m_s = V3::default();
    }
    let u_init: Vec<f64> = particles.iter().map(|p| p.u_th_j_kg).collect();
    for _ in 0..steps {
        let mut dummy_bh: Option<BlackHoleBody> = None;
        compute_forces_and_thermo(
            particles,
            &mut dummy_bh,
            eos,
            GravitySolver::BarnesHut { theta: 0.65 },
            eta,
            min_h,
            max_h,
            1.2,
            2.4,
            0.0,
            crate::threaded_fx::default_worker_threads(),
        );
        let damp = 0.65;
        for (i, p) in particles.iter_mut().enumerate() {
            p.vel_m_s = (p.vel_m_s + p.acc_m_s2 * dt_s) * damp;
            p.pos_m += p.vel_m_s * dt_s;
            p.u_th_j_kg = u_init[i];
        }
    }
    // Re-center exact COM and restore bulk velocity
    let mut new_com = V3::default();
    for p in particles.iter() {
        new_com += p.pos_m * p.mass_kg;
    }
    new_com = new_com / total_m;
    for p in particles.iter_mut() {
        p.pos_m = p.pos_m - new_com + com;
        p.vel_m_s = vel;
    }
}

/// Core O(N) SPH density/grad-h/pressure/Balsara-viscosity + self-gravity + BH potential pass.
/// Parallelizes adaptive density, Balsara divergence/curl, and Barnes-Hut octree traversal
/// across `worker_threads` with deterministic reduction order.
#[allow(clippy::too_many_arguments)]
fn compute_forces_and_thermo(
    particles: &mut [HydroParticle],
    black_hole: &mut Option<BlackHoleBody>,
    eos: CompactEos,
    gravity: GravitySolver,
    eta: f64,
    min_h_m: f64,
    max_h_m: f64,
    visc_alpha: f64,
    visc_beta: f64,
    cooling_time_s: f64,
    worker_threads: usize,
) -> f64 {
    let n = particles.len();
    if n == 0 {
        return 0.0;
    }

    // 1. Build O(N) spatial hash grid with cell edge = 2 * current max h.
    let mut cur_max_h = min_h_m;
    for p in particles.iter() {
        if p.alive {
            cur_max_h = cur_max_h.max(p.h_m);
        }
    }
    let edge = (2.0 * cur_max_h.clamp(min_h_m, max_h_m)).max(1.0);
    let cell_key = |pos: V3| -> (i64, i64, i64) {
        (
            (pos.x / edge).floor() as i64,
            (pos.y / edge).floor() as i64,
            (pos.z / edge).floor() as i64,
        )
    };
    let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::with_capacity(n);
    let mut keys = vec![(0i64, 0i64, 0i64); n];
    for (i, p) in particles.iter().enumerate() {
        if !p.alive {
            continue;
        }
        let k = cell_key(p.pos_m);
        keys[i] = k;
        grid.entry(k).or_default().push(i);
    }

    let workers = worker_threads.max(1);
    let pool = crate::worker_pool::global_pool();

    // Pre-gather local neighbor lists in parallel on the persistent worker pool.
    let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); n];
    let grid_ref = &grid;
    let keys_ref = &keys;
    let alive_flags: Vec<bool> = particles.iter().map(|p| p.alive).collect();
    let alive_ref = &alive_flags;
    let nbr_workers = if n >= 256 { workers } else { 1 };
    pool.par_chunks_mut(nbr_workers, &mut neighbors, 1, |_, start_i, chunk| {
        for (offset, list) in chunk.iter_mut().enumerate() {
            let i = start_i + offset;
            if !alive_ref[i] {
                continue;
            }
            let (cx, cy, cz) = keys_ref[i];
            for dz in -1..=1 {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if let Some(bucket) = grid_ref.get(&(
                            cx.saturating_add(dx),
                            cy.saturating_add(dy),
                            cz.saturating_add(dz),
                        )) {
                            list.extend_from_slice(bucket);
                        }
                    }
                }
            }
        }
    });

    // 2 & 3. Fused parallel pass: 4 coupled adaptive h_i / rho_i / Omega_i fixed-point iterations
    //        + EOS thermodynamics + Balsara div(v) / |curl(v)| shear switch!
    let pos_mass: Vec<(V3, f64)> = particles.iter().map(|p| (p.pos_m, p.mass_kg)).collect();
    let vel_snap: Vec<V3> = particles.iter().map(|p| p.vel_m_s).collect();
    let nbrs_ref = &neighbors;
    let pm_ref = &pos_mass;
    let vs_ref = &vel_snap;
    let sph_workers = if n >= 256 { workers } else { 1 };

    pool.par_chunks_mut(sph_workers, particles, 1, |_, start_i, chunk| {
        for (offset, p) in chunk.iter_mut().enumerate() {
            if !p.alive {
                continue;
            }
            let i = start_i + offset;
            let pos_i = p.pos_m;
            let nbr_list = &nbrs_ref[i];

            // 4 fixed-point h_i/rho_i/Omega_i iterations (independent across particles i)
            let mut h = p.h_m.clamp(min_h_m, max_h_m);
            let mut rho = p.rho_kg_m3.max(1e-18);
            let mut omega = 1.0;
            for _iter in 0..4 {
                let mut r_acc = 0.0;
                let mut drho_dh = 0.0;
                let inv_pi_h3 = 1.0 / (PI * h * h * h);
                for &j in nbr_list {
                    let (pos_j, m_j) = pm_ref[j];
                    let r = (pos_i - pos_j).len();
                    let q = r / h;
                    if q < 2.0 {
                        let (f, dfdq) = if q < 1.0 {
                            (1.0 - 1.5 * q * q + 0.75 * q * q * q, -3.0 * q + 2.25 * q * q)
                        } else {
                            let t = 2.0 - q;
                            (0.25 * t * t * t, -0.75 * t * t)
                        };
                        r_acc += m_j * inv_pi_h3 * f;
                        drho_dh += m_j * (-inv_pi_h3 / h) * (3.0 * f + q * dfdq);
                    }
                }
                rho = r_acc.max(1e-18);
                let target_h = (eta * (p.mass_kg / rho).cbrt()).clamp(min_h_m, max_h_m);
                let new_h = 0.55 * target_h + 0.45 * h;
                let capped = (new_h <= min_h_m * 1.0001) || (new_h >= max_h_m * 0.9999);
                omega = if capped {
                    1.0
                } else {
                    (1.0 + (h / (3.0 * rho)) * drho_dh).clamp(0.4, 2.5)
                };
                h = new_h;
            }
            p.rho_kg_m3 = rho;
            p.h_m = h;
            p.omega = omega;

            // EOS thermodynamics
            let (p_tot, p_th, cs, temp) = eos.thermo_state(rho, p.u_th_j_kg);
            p.pressure_pa = p_tot;
            p.p_thermal_pa = p_th;
            p.sound_speed_m_s = cs;
            p.temp_k = temp;
            p.acc_m_s2 = V3::default();
            p.du_dt = 0.0;

            // Balsara velocity divergence & curl
            let mut div_v = 0.0;
            let mut curl_vec = V3::default();
            let two_h = 2.0 * h;
            for &j in nbr_list {
                if j == i {
                    continue;
                }
                let (pos_j, m_j) = pm_ref[j];
                let dr = pos_i - pos_j;
                let r = dr.len();
                if r > 1e-12 && r < two_h {
                    let dw = sph3::spline_radial_derivative_3d(r, h);
                    let grad_w = dr * (dw / r);
                    let dv = vs_ref[j] - p.vel_m_s;
                    div_v += m_j * dv.dot(grad_w);
                    curl_vec += cross3(dv, grad_w) * m_j;
                }
            }
            let inv_rho = 1.0 / rho;
            p.div_v = div_v * inv_rho;
            p.curl_v = curl_vec.len() * inv_rho;
        }
    });

    // 4, 5 & 6. Fused parallel force pass:
    //   - Symmetric SPH pressure + Monaghan-Balsara artificial viscosity + shock heating
    //   - Optional radiative cooling
    //   - Self-gravity (DirectExact OR O(N log N) Barnes-Hut 3D Octree)
    //   - Central Kerr Black Hole Paczynski-Wiita + Lense-Thirring frame dragging
    // All reductions (`grav_potential_j`, `bh.acc_m_s2`) execute in deterministic particle order 0..n!
    let snap: Vec<HydroParticle> = particles.to_vec();
    let snap_ref = &snap;
    let bh_tree_opt = match gravity {
        GravitySolver::BarnesHut { .. } => Some(BarnesHutTree::build(snap_ref)),
        GravitySolver::DirectExact => None,
    };
    let tree_opt_ref = bh_tree_opt.as_ref();
    let bh_copy = *black_hole;
    let u_floor = match eos {
        CompactEos::ElectronDegenerate { .. } => 1.0e10,
        CompactEos::NeutronNuclear { .. } => 1.0e11,
        CompactEos::PolytropeThermal { .. } => 1.0e9,
    };
    let c2 = C_SI * C_SI;

    let chunk_outputs: Vec<Vec<(f64, V3)>> =
        pool.par_chunks_mut(sph_workers, particles, 1, |_, start_i, chunk| {
            let mut local_out = Vec::with_capacity(chunk.len());
            for (offset, p) in chunk.iter_mut().enumerate() {
                if !p.alive {
                    local_out.push((0.0, V3::default()));
                    continue;
                }
                let i = start_i + offset;
                let pi = snap_ref[i];
                let f_bal_i = pi.div_v.abs()
                    / (pi.div_v.abs()
                        + pi.curl_v
                        + 1e-4 * pi.sound_speed_m_s / pi.h_m.max(1.0)
                        + 1e-30);
                let p_term_i = pi.pressure_pa / (pi.omega * pi.rho_kg_m3 * pi.rho_kg_m3);
                let p_th_term_i = pi.p_thermal_pa / (pi.omega * pi.rho_kg_m3 * pi.rho_kg_m3);

                let mut acc_i = V3::default();
                let mut du_i = 0.0;
                let mut phi_i = 0.0;

                // 4. Symmetric SPH pressure + Monaghan-Balsara viscosity + shock heating
                for &j in &nbrs_ref[i] {
                    if j == i || !snap_ref[j].alive {
                        continue;
                    }
                    let pj = snap_ref[j];
                    let r_ij = pi.pos_m - pj.pos_m;
                    let r = r_ij.len();
                    if r <= 1e-12 {
                        continue;
                    }
                    let max_support = 2.0 * pi.h_m.max(pj.h_m);
                    if r >= max_support {
                        continue;
                    }

                    let dw_i = if r < 2.0 * pi.h_m {
                        sph3::spline_radial_derivative_3d(r, pi.h_m)
                    } else {
                        0.0
                    };
                    let dw_j = if r < 2.0 * pj.h_m {
                        sph3::spline_radial_derivative_3d(r, pj.h_m)
                    } else {
                        0.0
                    };
                    let dw_avg = 0.5 * (dw_i + dw_j);
                    let r_hat = r_ij / r;

                    let p_term_j = pj.pressure_pa / (pj.omega * pj.rho_kg_m3 * pj.rho_kg_m3);

                    let v_ij = pi.vel_m_s - pj.vel_m_s;
                    let v_dot_r = v_ij.dot(r_ij);
                    let pi_visc = if v_dot_r < 0.0 {
                        let h_bar = 0.5 * (pi.h_m + pj.h_m);
                        let c_bar = 0.5 * (pi.sound_speed_m_s + pj.sound_speed_m_s);
                        let rho_bar = 0.5 * (pi.rho_kg_m3 + pj.rho_kg_m3).max(1e-18);
                        let mu = h_bar * v_dot_r / (r * r + 0.01 * h_bar * h_bar);
                        let f_bal_j = pj.div_v.abs()
                            / (pj.div_v.abs()
                                + pj.curl_v
                                + 1e-4 * pj.sound_speed_m_s / pj.h_m.max(1.0)
                                + 1e-30);
                        let f_bal = 0.5 * (f_bal_i + f_bal_j);
                        ((-visc_alpha * c_bar * mu + visc_beta * mu * mu) / rho_bar) * f_bal
                    } else {
                        0.0
                    };

                    let force_scalar = p_term_i * dw_i + p_term_j * dw_j + pi_visc * dw_avg;
                    acc_i += r_hat * (-force_scalar * pj.mass_kg);

                    let v_dot_rhat = v_ij.dot(r_hat);
                    du_i += pj.mass_kg * (p_th_term_i * dw_i + 0.5 * pi_visc * dw_avg) * v_dot_rhat;
                }

                // Radiative cooling
                if cooling_time_s > 0.0 && pi.u_th_j_kg > u_floor {
                    du_i -= (pi.u_th_j_kg - u_floor) / cooling_time_s;
                }

                // 5. Self-gravity: DirectExact OR Barnes-Hut 3D Octree
                match gravity {
                    GravitySolver::DirectExact => {
                        for (j, pj) in snap_ref.iter().enumerate() {
                            if j == i || !pj.alive {
                                continue;
                            }
                            let d = pj.pos_m - pi.pos_m;
                            let r = d.len();
                            if r <= 1e-12 {
                                continue;
                            }
                            let h_eff = 0.5 * (pi.h_m + pj.h_m);
                            let dphi_dr = sph_gravity_kernel::radial_derivative(r, h_eff);
                            acc_i += d * (G_SI * pj.mass_kg * dphi_dr / r);
                            phi_i += 0.5
                                * G_SI
                                * pi.mass_kg
                                * pj.mass_kg
                                * sph_gravity_kernel::potential(r, h_eff);
                        }
                    }
                    GravitySolver::BarnesHut { theta } => {
                        if let Some(tree) = tree_opt_ref {
                            let (acc_g, phi_g) = tree.accel_and_phi(i, pi.pos_m, pi.h_m, theta);
                            acc_i += acc_g;
                            phi_i += 0.5 * pi.mass_kg * phi_g;
                        }
                    }
                }

                // 6. Central Kerr Black Hole Paczynski-Wiita + Lense-Thirring frame dragging
                let mut bh_recoil_i = V3::default();
                if let Some(bh) = bh_copy {
                    let r_pw = bh.effective_pw_radius_m();
                    let j_mag = bh.spin * G_SI * bh.mass_kg * bh.mass_kg / C_SI;
                    let j_vec = V3::new(0.0, 0.0, j_mag);
                    let r_vec = pi.pos_m - bh.pos_m;
                    let r = r_vec.len();
                    if r > 1e-6 {
                        let r_hat = r_vec / r;
                        let r_minus = (r - r_pw).max(0.25 * r_pw);
                        let a_pw_mag = G_SI * bh.mass_kg / (r_minus * r_minus);
                        let a_pw = r_hat * (-a_pw_mag);

                        let v_rel = pi.vel_m_s - bh.vel_m_s;
                        let b_lt = r_hat * (3.0 * j_vec.dot(r_hat)) - j_vec;
                        let a_lt = cross3(v_rel, b_lt)
                            * (2.0 * G_SI / (c2 * r.powi(3).max((1.4 * r_pw).powi(3))));

                        acc_i += a_pw + a_lt;
                        bh_recoil_i = a_pw * (-pi.mass_kg / bh.mass_kg);
                        phi_i -= G_SI * bh.mass_kg * pi.mass_kg / r_minus;
                    }
                }

                p.acc_m_s2 = acc_i;
                p.du_dt = du_i;
                local_out.push((phi_i, bh_recoil_i));
            }
            local_out
        });

    let mut grav_potential_j = 0.0;
    if let Some(bh) = black_hole.as_mut() {
        bh.acc_m_s2 = V3::default();
    }
    for chunk_vec in chunk_outputs {
        for (phi_i, bh_recoil_i) in chunk_vec {
            grav_potential_j += phi_i;
            if let Some(bh) = black_hole.as_mut() {
                bh.acc_m_s2 += bh_recoil_i;
            }
        }
    }

    grav_potential_j
}

/// Exact inbound tangential & radial velocities `(v_tan, v_rad_inward)` at radius `r0`
/// for a bound Paczynski-Wiita orbit with turning points `r_p` and `r_a` around mass `m_tot`.
fn pw_orbit_velocities(m_tot: f64, r_pw: f64, r_p: f64, r_a: f64, r0: f64) -> (f64, f64) {
    let mu = G_SI * m_tot;
    let inv_rp_s = 1.0 / (r_p - r_pw).max(0.2 * r_pw);
    let inv_ra_s = 1.0 / (r_a - r_pw).max(0.2 * r_pw);
    let denom = 1.0 / (r_p * r_p) - 1.0 / (r_a * r_a);
    let l2 = (2.0 * mu * (inv_rp_s - inv_ra_s) / denom.max(1e-30)).max(0.0);
    let energy = 0.5 * l2 / (r_p * r_p) - mu * inv_rp_s;
    let v_tan = l2.sqrt() / r0;
    let v2 = (2.0 * (energy + mu / (r0 - r_pw).max(0.2 * r_pw))).max(v_tan * v_tan);
    let v_rad = (v2 - v_tan * v_tan).max(0.0).sqrt();
    (v_tan, v_rad)
}

impl CompactMergerSim {
    pub fn new(scenario: CompactScenario, total_particles: usize) -> Self {
        let n_tot = total_particles.clamp(128, 3072);
        let gravity = if n_tot <= 512 {
            GravitySolver::DirectExact
        } else {
            GravitySolver::BarnesHut { theta: 0.62 }
        };

        let mut sim = match scenario {
            CompactScenario::BinaryNeutronStarMerger => Self::build_bns_merger(n_tot, gravity),
            CompactScenario::WhiteDwarfSuperShotgun => Self::build_wd_shotgun(n_tot, gravity),
            CompactScenario::ElectronStarBinaryMerger => Self::build_wd_spiral(n_tot, gravity),
            CompactScenario::BlackHoleEatingWhiteDwarf => Self::build_bh_eats_wd(n_tot, gravity),
            CompactScenario::BlackHoleEatingNeutronStar => Self::build_bh_eats_ns(n_tot, gravity),
            CompactScenario::BlackHoleEatingSunStar => Self::build_bh_eats_star(n_tot, gravity),
        };

        // Initial force evaluation + conservation baselines
        let pot0 = compute_forces_and_thermo(
            &mut sim.particles,
            &mut sim.black_hole,
            sim.eos,
            sim.gravity,
            sim.eta,
            sim.min_h_m,
            sim.max_h_m,
            sim.visc_alpha,
            sim.visc_beta,
            sim.cooling_time_s,
            sim.worker_threads,
        );
        sim.initial_mass_kg = sim.total_mass_kg();
        sim.initial_momentum = sim.total_momentum();
        sim.initial_ang_momentum = sim.total_angular_momentum();
        sim.initial_energy_j = sim.compute_total_energy(pot0);
        sim.update_diagnostics(pot0, sim.nominal_dt_s);
        sim
    }

    fn build_bns_merger(n_tot: usize, gravity: GravitySolver) -> Self {
        let eos_ns = NeutronStarEos::NuclearSly;
        let ns1 = neutron_profile_for_mass(1.40 * SOLAR_MASS_KG, eos_ns, 20.0).unwrap();
        let ns2 = neutron_profile_for_mass(1.35 * SOLAR_MASS_KG, eos_ns, 20.0).unwrap();
        let virial = 0.5 * (compute_tov_virial_scale(&ns1) + compute_tov_virial_scale(&ns2));
        let eos = CompactEos::NeutronNuclear {
            eos: eos_ns,
            tov_virial_scale: virial,
            gamma_th: 1.75,
        };
        let n1 = (n_tot / 2 / 2) * 2;
        let n2 = n1;
        let r_ref = ns1.radius_m;
        let eta = 1.25;
        let min_h = 0.08 * r_ref;
        let max_h = 1.6 * r_ref;

        // Tight final-inspiral binary at separation a = 35 km (~3.0 R_NS) so 2.5PN GW inspiral
        // drives rapid tidal locking, dramatic contact merger, KH vortices & kilonova spiral tails!
        let sep = 35_000.0;
        let m1 = ns1.grav_mass_kg;
        let m2 = ns2.grav_mass_kg;
        let mtot = m1 + m2;
        let r1 = sep * m2 / mtot;
        let r2 = sep * m1 / mtot;
        let v_orb = (G_SI * mtot / sep).sqrt() * 0.94;
        let v1 = v_orb * m2 / mtot;
        let v2 = v_orb * m1 / mtot;
        let v_rad = 0.08 * v_orb;

        let mut p1 = seed_star_from_cdf(
            m1,
            V3::new(-r1, 0.0, 0.0),
            V3::new(v_rad * (m2 / mtot), -v1, 0.0),
            n1,
            0,
            |f| ns1.radius_at_mass_fraction(f),
            |_| 1.0e11,
        );
        let mut p2 = seed_star_from_cdf(
            m2,
            V3::new(r2, 0.0, 0.0),
            V3::new(-v_rad * (m1 / mtot), v2, 0.0),
            n2,
            1,
            |f| ns2.radius_at_mass_fraction(f),
            |_| 1.0e11,
        );
        relax_isolated_star(&mut p1, eos, eta, min_h, max_h, 1.5e-5, 18);
        relax_isolated_star(&mut p2, eos, eta, min_h, max_h, 1.5e-5, 18);
        p1.extend(p2);

        Self {
            scenario: CompactScenario::BinaryNeutronStarMerger,
            eos,
            gravity,
            particles: p1,
            black_hole: None,
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::new(),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 62_000.0,
            nominal_dt_s: 8.0e-6,
            default_sim_rate: 8.0e-4, // 0.8 ms/s -> full merger unfolds over ~8-10 real seconds!
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.0,
            visc_beta: 2.0,
            cooling_time_s: 0.0,
            gw_reaction_enabled: true,
            gw_contact_radius_m: (ns1.radius_m + ns2.radius_m) * 1.08,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![
                ("NS-1 (1.40 Msun)", ns1.mass_solar(), ns1.radius_m, true),
                ("NS-2 (1.35 Msun)", ns2.mass_solar(), ns2.radius_m, true),
            ],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0xB1_5EED_1234,
        }
    }

    fn build_wd_shotgun(n_tot: usize, gravity: GravitySolver) -> Self {
        let e = DegenerateElectrons::new(2.0).unwrap();
        let wd1: WhiteDwarfProfile = profile_for_mass(0.95 * SOLAR_MASS_KG, e, 10_000.0).unwrap();
        let wd2: WhiteDwarfProfile = profile_for_mass(0.85 * SOLAR_MASS_KG, e, 10_000.0).unwrap();
        let eos = CompactEos::ElectronDegenerate {
            mu_e: 2.0,
            mu_ion: 14.0,
            allow_nuclear_burn: true,
        };
        let n1 = (n_tot / 2 / 2) * 2;
        let r_ref = wd1.radius_m;
        let eta = 1.25;
        let min_h = 0.09 * r_ref;
        let max_h = 2.0 * r_ref;

        // Grazing high-velocity White Dwarf Super Shotgun impact!
        // Impact parameter b = 0.38 (R1 + R2) creates breathtaking spiral shock + C/O ignition!
        let sep_x = (wd1.radius_m + wd2.radius_m) * 1.45;
        let impact_b = (wd1.radius_m + wd2.radius_m) * 0.32;
        let v_coll = 3.2e6; // 3,200 km/s closing speed each (total ~6,400 km/s + freefall!)

        let mut p1 = seed_star_from_cdf(
            wd1.mass_kg,
            V3::new(-0.5 * sep_x, -0.5 * impact_b, 0.0),
            V3::new(v_coll, 0.0, 0.0),
            n1,
            0,
            |f| wd1.radius_at_mass_fraction(f),
            |_| 1.0e10,
        );
        let mut p2 = seed_star_from_cdf(
            wd2.mass_kg,
            V3::new(0.5 * sep_x, 0.5 * impact_b, 0.0),
            V3::new(-v_coll * (wd1.mass_kg / wd2.mass_kg), 0.0, 0.0),
            n1,
            1,
            |f| wd2.radius_at_mass_fraction(f),
            |_| 1.0e10,
        );
        relax_isolated_star(&mut p1, eos, eta, min_h, max_h, 0.025, 16);
        relax_isolated_star(&mut p2, eos, eta, min_h, max_h, 0.025, 16);
        p1.extend(p2);

        Self {
            scenario: CompactScenario::WhiteDwarfSuperShotgun,
            eos,
            gravity,
            particles: p1,
            black_hole: None,
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::new(),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 3.4e7,
            nominal_dt_s: 0.015,
            default_sim_rate: 1.0,
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.1,
            visc_beta: 2.2,
            cooling_time_s: 0.0,
            gw_reaction_enabled: false,
            gw_contact_radius_m: wd1.radius_m + wd2.radius_m,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![
                ("WD-1 (0.95 Msun)", wd1.mass_solar(), wd1.radius_m, false),
                ("WD-2 (0.85 Msun)", wd2.mass_solar(), wd2.radius_m, false),
            ],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0xFD_5076_0001,
        }
    }

    fn build_wd_spiral(n_tot: usize, gravity: GravitySolver) -> Self {
        let e = DegenerateElectrons::new(2.0).unwrap();
        // Classic asymmetric double-degenerate binary: lighter 0.52 M_sun WD has LARGER radius
        // (9,520 km) than heavier 0.85 M_sun primary (6,600 km), so it overflows its Roche lobe first!
        let wd1 = profile_for_mass(0.85 * SOLAR_MASS_KG, e, 10_000.0).unwrap();
        let wd2 = profile_for_mass(0.52 * SOLAR_MASS_KG, e, 10_000.0).unwrap();
        let eos = CompactEos::ElectronDegenerate {
            mu_e: 2.0,
            mu_ion: 14.0,
            allow_nuclear_burn: true,
        };
        let n1 = (n_tot / 2 / 2) * 2;
        let eta = 1.25;
        let min_h = 0.09 * wd1.radius_m;
        let max_h = 2.4 * wd2.radius_m;

        let sep = (wd1.radius_m + wd2.radius_m) * 1.32; // Active Roche-lobe overflow!
        let m1 = wd1.mass_kg;
        let m2 = wd2.mass_kg;
        let mtot = m1 + m2;
        let r1 = sep * m2 / mtot;
        let r2 = sep * m1 / mtot;
        // Sub-Keplerian spiral triggers rapid tidal stripping, L1 stream bridge & coalescence
        let v_orb = (G_SI * mtot / sep).sqrt() * 0.78;
        let v1 = v_orb * m2 / mtot;
        let v2 = v_orb * m1 / mtot;

        let mut p1 = seed_star_from_cdf(
            m1,
            V3::new(-r1, 0.0, 0.0),
            V3::new(0.0, -v1, 0.0),
            n1,
            0,
            |f| wd1.radius_at_mass_fraction(f),
            |_| 1.0e10,
        );
        let mut p2 = seed_star_from_cdf(
            m2,
            V3::new(r2, 0.0, 0.0),
            V3::new(0.0, v2, 0.0),
            n1,
            1,
            |f| wd2.radius_at_mass_fraction(f),
            |_| 1.0e10,
        );
        relax_isolated_star(&mut p1, eos, eta, min_h, max_h, 0.03, 16);
        relax_isolated_star(&mut p2, eos, eta, min_h, max_h, 0.03, 16);
        p1.extend(p2);

        Self {
            scenario: CompactScenario::ElectronStarBinaryMerger,
            eos,
            gravity,
            particles: p1,
            black_hole: None,
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::new(),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 4.5e7,
            nominal_dt_s: 0.025,
            default_sim_rate: 2.0,
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.0,
            visc_beta: 2.0,
            cooling_time_s: 0.0,
            gw_reaction_enabled: false,
            gw_contact_radius_m: wd1.radius_m + wd2.radius_m,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![
                ("WD-1 (0.85 Msun)", wd1.mass_solar(), wd1.radius_m, false),
                ("WD-2 (0.52 Msun)", wd2.mass_solar(), wd2.radius_m, false),
            ],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0xEE_5912_0002,
        }
    }

    fn build_bh_eats_wd(n_tot: usize, gravity: GravitySolver) -> Self {
        let e = DegenerateElectrons::new(2.0).unwrap();
        let wd = profile_for_mass(0.65 * SOLAR_MASS_KG, e, 10_000.0).unwrap();
        let eos = CompactEos::ElectronDegenerate {
            mu_e: 2.0,
            mu_ion: 14.0,
            allow_nuclear_burn: true, // Deep tidal pancake compression can ignite tidal detonation!
        };
        let bh_mass = 1_000.0 * SOLAR_MASS_KG;
        let mut bh = BlackHoleBody::new(bh_mass, 0.85, V3::default(), V3::default(), 2.6);
        let r_pw = bh.effective_pw_radius_m();
        // Capture inside ~4.5 r_pw (~1.5 Kerr ISCO) so plunging TDE stream visibly feeds the BH & fires jets!
        bh.capture_radius_m = (r_pw * 5.2).max(bh.event_horizon_m() * 2.5);
        let r_t = wd.radius_m * (bh_mass / wd.mass_kg).cbrt(); // ~97,000 km
        let beta = 3.6;
        let r_p = r_t / beta; // ~27,000 km (deep pancake compression + massive stream precession!)
        let r_a = r_p * 4.4;
        let r0 = (1.12 * r_t).min(r_a * 0.88);
        let (v_tan, v_rad_in) = pw_orbit_velocities(bh_mass + wd.mass_kg, r_pw, r_p, r_a, r0);

        let eta = 1.25;
        let min_h = 0.08 * wd.radius_m;
        let max_h = 4.2 * wd.radius_m;
        let mut pts = seed_star_from_cdf(
            wd.mass_kg,
            V3::new(-r0, 0.0, 0.0),
            V3::new(v_rad_in, v_tan, 0.0),
            n_tot,
            0,
            |f| wd.radius_at_mass_fraction(f),
            |_| 1.5e10,
        );
        relax_isolated_star(&mut pts, eos, eta, min_h, max_h, 0.03, 16);

        let mut sim = Self {
            scenario: CompactScenario::BlackHoleEatingWhiteDwarf,
            eos,
            gravity,
            particles: pts,
            black_hole: Some(bh),
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::with_capacity(320),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 1.75e8,
            nominal_dt_s: 0.035,
            default_sim_rate: 3.5,
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.0,
            visc_beta: 2.0,
            cooling_time_s: 45.0,
            gw_reaction_enabled: false,
            gw_contact_radius_m: 0.0,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![("WD (0.65 Msun)", wd.mass_solar(), wd.radius_m, false)],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0xBA_0001_0003,
        };
        sim.diag.tidal_beta = beta;
        sim.diag.tidal_radius_m = r_t;
        sim
    }

    fn build_bh_eats_ns(n_tot: usize, gravity: GravitySolver) -> Self {
        let eos_ns = NeutronStarEos::NuclearSly;
        let ns = neutron_profile_for_mass(1.40 * SOLAR_MASS_KG, eos_ns, 20.0).unwrap();
        let virial = compute_tov_virial_scale(&ns);
        let eos = CompactEos::NeutronNuclear {
            eos: eos_ns,
            tov_virial_scale: virial,
            gamma_th: 1.75,
        };
        // Foucart (2012) tidal-disruption sweet spot: rapidly spinning 4.2 M_sun Kerr BH (a*=0.95)
        // has prograde ISCO = 12.0 km < tidal radius r_t = 16.9 km, so the 1.40 M_sun SLy4 NS
        // visibly shreds outside the horizon into a relativistic accretion arc + kilonova crescent!
        let bh_mass = 4.2 * SOLAR_MASS_KG;
        let mut bh = BlackHoleBody::new(bh_mass, 0.95, V3::default(), V3::default(), 0.90);
        // Capture cleanly inside Kerr plunging zone (~1.42 * r_+ ~ 11.5 km)
        bh.capture_radius_m = bh.event_horizon_m() * 1.42;
        let r_pw = bh.effective_pw_radius_m();
        let r_t = ns.radius_m * (bh_mass / ns.grav_mass_kg).cbrt(); // ~16.9 km
        let r_p = 13_400.0; // Between r_ISCO (12.0 km) and r_t (16.9 km): beta = 1.26!
        let r_a = 42_000.0;
        let beta = r_t / r_p;
        let r0 = 34_000.0;
        let (v_tan, v_rad_in) = pw_orbit_velocities(bh_mass + ns.grav_mass_kg, r_pw, r_p, r_a, r0);

        let eta = 1.25;
        let min_h = 0.08 * ns.radius_m;
        let max_h = 3.2 * ns.radius_m;
        let mut pts = seed_star_from_cdf(
            ns.grav_mass_kg,
            V3::new(-r0, 0.0, 0.0),
            V3::new(v_rad_in, v_tan, 0.0),
            n_tot,
            0,
            |f| ns.radius_at_mass_fraction(f),
            |_| 1.0e11,
        );
        relax_isolated_star(&mut pts, eos, eta, min_h, max_h, 1.5e-5, 16);
        // Balance center-of-mass velocity cleanly with the 4.2 M_sun BH
        let star_p = V3::new(v_rad_in, v_tan, 0.0) * ns.grav_mass_kg;
        bh.vel_m_s = star_p * (-1.0 / bh.mass_kg);

        let mut sim = Self {
            scenario: CompactScenario::BlackHoleEatingNeutronStar,
            eos,
            gravity,
            particles: pts,
            black_hole: Some(bh),
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::with_capacity(320),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 68_000.0,
            nominal_dt_s: 6.0e-6,
            default_sim_rate: 6.0e-4,
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.0,
            visc_beta: 2.0,
            cooling_time_s: 0.015,
            gw_reaction_enabled: false,
            gw_contact_radius_m: 0.0,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![("NS (1.40 Msun)", ns.mass_solar(), ns.radius_m, true)],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0xAA_9200_0004,
        };
        sim.diag.tidal_beta = beta;
        sim.diag.tidal_radius_m = r_t;
        sim
    }

    fn build_bh_eats_star(n_tot: usize, gravity: GravitySolver) -> Self {
        let star = LaneEmdenProfile::solve_n15(SOLAR_MASS_KG, SOLAR_RADIUS_M);
        let eos = CompactEos::PolytropeThermal {
            gamma: 5.0 / 3.0,
            mu_ion: 0.62, // Fully ionized solar hydrogen/helium plasma
        };
        let bh_mass = 1.0e5 * SOLAR_MASS_KG;
        let mut bh = BlackHoleBody::new(bh_mass, 0.75, V3::default(), V3::default(), 3.0);
        let r_pw = bh.effective_pw_radius_m();
        bh.capture_radius_m = (r_pw * 14.0).max(bh.event_horizon_m() * 6.0);
        let r_t = star.radius_m * (bh_mass / star.mass_kg).cbrt(); // ~3.23e10 m (46.4 R_sun)
        let beta = 4.6;
        let r_p = r_t / beta; // ~7.0e9 m -> dramatic spaghettification + tight circularizing disc + active feeding!
        let r_a = r_p * 3.8;
        let r0 = (0.98 * r_t).min(r_a * 0.90);
        let (v_tan, v_rad_in) = pw_orbit_velocities(bh_mass + star.mass_kg, r_pw, r_p, r_a, r0);

        let eta = 1.25;
        let min_h = 0.08 * star.radius_m;
        let max_h = 10.0 * star.radius_m;
        let mut pts = seed_star_from_cdf(
            star.mass_kg,
            V3::new(-r0, 0.0, 0.0),
            V3::new(v_rad_in, v_tan, 0.0),
            n_tot,
            0,
            |f| star.radius_at_mass_fraction(f),
            |r| star.density_and_u_at(r).1.max(1e9),
        );
        relax_isolated_star(&mut pts, eos, eta, min_h, max_h, 25.0, 14);

        let mut sim = Self {
            scenario: CompactScenario::BlackHoleEatingSunStar,
            eos,
            gravity,
            particles: pts,
            black_hole: Some(bh),
            jet_knots: Vec::new(),
            gw_history: VecDeque::with_capacity(320),
            accretion_history: VecDeque::with_capacity(320),
            diag: SimulationDiagnostics::default(),
            initial_energy_j: 0.0,
            initial_momentum: V3::default(),
            initial_ang_momentum: V3::default(),
            initial_mass_kg: 0.0,
            view_radius_m: 6.2e10,
            nominal_dt_s: 24.0,
            default_sim_rate: 2_600.0,
            eta,
            min_h_m: min_h,
            max_h_m: max_h,
            visc_alpha: 1.0,
            visc_beta: 2.0,
            cooling_time_s: 2.4e4,
            gw_reaction_enabled: false,
            gw_contact_radius_m: 0.0,
            worker_threads: crate::threaded_fx::default_worker_threads(),
            body_markers: vec![],
            prev_gw_phase: 0.0,
            has_prev_gw_phase: false,
            jet_rng: 0x501A_8000_0005,
        };
        sim.diag.tidal_beta = beta;
        sim.diag.tidal_radius_m = r_t;
        sim
    }

    pub fn total_mass_kg(&self) -> f64 {
        let mut m = self.black_hole.map(|b| b.mass_kg).unwrap_or(0.0);
        for p in &self.particles {
            if p.alive {
                m += p.mass_kg;
            }
        }
        m
    }

    pub fn total_momentum(&self) -> V3 {
        let mut mom = self
            .black_hole
            .map(|b| b.vel_m_s * b.mass_kg)
            .unwrap_or_default();
        for p in &self.particles {
            if p.alive {
                mom += p.vel_m_s * p.mass_kg;
            }
        }
        mom
    }

    pub fn total_angular_momentum(&self) -> V3 {
        let mut l = self
            .black_hole
            .map(|b| cross3(b.pos_m, b.vel_m_s * b.mass_kg))
            .unwrap_or_default();
        for p in &self.particles {
            if p.alive {
                l += cross3(p.pos_m, p.vel_m_s * p.mass_kg);
            }
        }
        l
    }

    fn compute_total_energy(&self, grav_potential_j: f64) -> f64 {
        let mut e = grav_potential_j;
        if let Some(bh) = self.black_hole {
            e += 0.5 * bh.mass_kg * bh.vel_m_s.len_sq();
        }
        for p in &self.particles {
            if !p.alive {
                continue;
            }
            let u_cold = self.eos.cold_internal_energy_j_kg(p.rho_kg_m3);
            e += p.mass_kg * (0.5 * p.vel_m_s.len_sq() + u_cold + p.u_th_j_kg);
        }
        e
    }

    /// Compute adaptive CFL timestep limited by acoustic wave crossing, velocity, and acceleration.
    pub fn compute_cfl_dt(&self) -> f64 {
        let mut min_dt = self.nominal_dt_s * 1.8;
        for p in &self.particles {
            if !p.alive {
                continue;
            }
            let sig = p.sound_speed_m_s + 1.2 * p.h_m * p.div_v.abs() + 1e-6;
            let dt_courant = 0.28 * p.h_m / sig;
            let a_len = p.acc_m_s2.len();
            let dt_acc = if a_len > 1e-9 {
                0.28 * (p.h_m / a_len).sqrt()
            } else {
                min_dt
            };
            min_dt = min_dt.min(dt_courant).min(dt_acc);
        }
        min_dt.clamp(self.nominal_dt_s * 0.12, self.nominal_dt_s * 1.8)
    }

    /// Advance the 3D fluid + black hole system by one Kick-Drift-Kick step with
    /// optional 2.5PN GW inspiral reaction, C/O thermonuclear ignition, and horizon accretion.
    pub fn step(&mut self, dt_override: Option<f64>) {
        let dt = dt_override.unwrap_or_else(|| self.compute_cfl_dt());
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let half_dt = 0.5 * dt;

        // 1. Half-step velocity & thermal kick + full-step position drift
        if let Some(bh) = self.black_hole.as_mut() {
            bh.vel_m_s += bh.acc_m_s2 * half_dt;
            bh.pos_m += bh.vel_m_s * dt;
        }
        for p in &mut self.particles {
            if !p.alive {
                continue;
            }
            p.vel_m_s += p.acc_m_s2 * half_dt;
            p.pos_m += p.vel_m_s * dt;
            p.u_th_j_kg = (p.u_th_j_kg + p.du_dt * half_dt).max(0.0);
        }

        // 2. Re-evaluate SPH forces, shock viscosity, self-gravity, and Kerr BH potential
        let grav_pot = compute_forces_and_thermo(
            &mut self.particles,
            &mut self.black_hole,
            self.eos,
            self.gravity,
            self.eta,
            self.min_h_m,
            self.max_h_m,
            self.visc_alpha,
            self.visc_beta,
            self.cooling_time_s,
            self.worker_threads,
        );

        // 3. Apply 2.5PN Peters-Mathews GW radiation-reaction orbital inspiral prior to contact
        self.apply_gw_radiation_reaction(dt);

        // 4. Complete second half-step kick + thermal update + C/O thermonuclear ignition
        if let Some(bh) = self.black_hole.as_mut() {
            bh.vel_m_s += bh.acc_m_s2 * half_dt;
        }
        let allow_burn = matches!(
            self.eos,
            CompactEos::ElectronDegenerate {
                allow_nuclear_burn: true,
                ..
            }
        );
        for p in &mut self.particles {
            if !p.alive {
                continue;
            }
            p.vel_m_s += p.acc_m_s2 * half_dt;
            // Relativistic speed ceiling strictly below c near black-hole horizon plunge
            let v_len = p.vel_m_s.len();
            if v_len > 0.94 * C_SI {
                p.vel_m_s = p.vel_m_s * (0.94 * C_SI / v_len);
            }
            p.u_th_j_kg = (p.u_th_j_kg + p.du_dt * half_dt).max(0.0);
            if allow_burn && p.burn_frac < 1.0 && p.temp_k >= 1.75e9 && p.rho_kg_m3 >= 1.8e8 {
                // Smooth carbon-oxygen -> Ni-56 thermonuclear release (Q_CO = 5.5e13 J/kg)
                let rate = ((p.temp_k / 1.75e9).powi(3) * 1.4).min(12.0);
                let df = ((1.0 - p.burn_frac) * rate * dt).min(1.0 - p.burn_frac);
                p.burn_frac += df;
                p.u_th_j_kg += df * 5.5e13;
                // Re-sync temperature immediately so flash renders on the detonation step
                let (pt, pth, cs, t_new) = self.eos.thermo_state(p.rho_kg_m3, p.u_th_j_kg);
                p.pressure_pa = pt;
                p.p_thermal_pa = pth;
                p.sound_speed_m_s = cs;
                p.temp_k = t_new;
            }
        }

        // 5. Conservative Black Hole horizon swallowing & relativistic polar jet emission
        self.process_horizon_accretion(dt);

        // 6. Update time, diagnostics, and quadrupole gravitational wave chirp
        self.diag.time_s += dt;
        self.diag.step_count += 1;
        self.update_diagnostics(grav_pot, dt);
    }

    /// 2.5PN Peters-Mathews (1964) quadrupole radiation-reaction inspiral damping applied
    /// strictly to the binary's relative COM separation during pre-contact inspiral.
    fn apply_gw_radiation_reaction(&mut self, dt: f64) {
        if !self.gw_reaction_enabled {
            self.diag.gw_inspiral_active = false;
            return;
        }
        let (mut m0, mut m1) = (0.0, 0.0);
        let (mut x0, mut x1) = (V3::default(), V3::default());
        let (mut v0, mut v1) = (V3::default(), V3::default());
        for p in &self.particles {
            if !p.alive {
                continue;
            }
            if p.star_id == 0 {
                m0 += p.mass_kg;
                x0 += p.pos_m * p.mass_kg;
                v0 += p.vel_m_s * p.mass_kg;
            } else {
                m1 += p.mass_kg;
                x1 += p.pos_m * p.mass_kg;
                v1 += p.vel_m_s * p.mass_kg;
            }
        }
        if m0 <= 0.0 || m1 <= 0.0 {
            self.diag.gw_inspiral_active = false;
            return;
        }
        x0 = x0 / m0;
        x1 = x1 / m1;
        v0 = v0 / m0;
        v1 = v1 / m1;
        let rel_r = x1 - x0;
        let r = rel_r.len();
        self.diag.binary_separation_m = r;
        if r <= self.gw_contact_radius_m {
            self.diag.gw_inspiral_active = false;
            return;
        }
        self.diag.gw_inspiral_active = true;
        // Exact Peters (1964) circular-orbit GW luminosity:
        // dE/dt = -(32/5) * (G^4 / c^5) * (m0^2 m1^2 (m0 + m1)) / r^5
        // Corresponding tangential drag acceleration on relative velocity:
        // F_drag = (dE/dt) / v_rel -> a_rel_drag = -(32/5) (G^3 m0 m1 (m0+m1) / (c^5 r^4)) * v_rel
        let mtot = m0 + m1;
        let damp_rate = (32.0 / 5.0) * G_SI.powi(3) * m0 * m1 * mtot
            / (C_SI.powi(5) * r.powi(4).max(1.0));
        let v_rel = v1 - v0;
        // Cap per-step fractional velocity damping for rock-solid numerical stability
        let frac = (damp_rate * dt).min(0.02);
        let dv_rel = v_rel * (-frac);
        let dv0 = dv_rel * (-m1 / mtot);
        let dv1 = dv_rel * (m0 / mtot);
        for p in &mut self.particles {
            if !p.alive {
                continue;
            }
            if p.star_id == 0 {
                p.vel_m_s += dv0;
            } else {
                p.vel_m_s += dv1;
            }
        }
    }

    fn next_rand(&mut self) -> f64 {
        self.jet_rng = self
            .jet_rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.jet_rng >> 33) as f64) / ((1u64 << 31) as f64)
    }

    fn process_horizon_accretion(&mut self, dt: f64) {
        let Some(mut bh) = self.black_hole else {
            return;
        };
        let mut dm_step = 0.0;
        let mut dp_step = V3::default();
        let mut swallowed = 0usize;
        for p in &mut self.particles {
            if !p.alive {
                continue;
            }
            let r = (p.pos_m - bh.pos_m).len();
            if r <= bh.capture_radius_m {
                p.alive = false;
                dm_step += p.mass_kg;
                dp_step += p.vel_m_s * p.mass_kg;
                swallowed += 1;
            }
        }
        if dm_step > 0.0 {
            let new_mass = bh.mass_kg + dm_step;
            bh.vel_m_s = (bh.vel_m_s * bh.mass_kg + dp_step) / new_mass;
            bh.mass_kg = new_mass;
            bh.accreted_mass_kg += dm_step;
            bh.accreted_count += swallowed;
        }
        // Exponentially smoothed mass accretion rate & Eddington luminosity
        let inst_mdot = dm_step / dt.max(1e-12);
        let tau_smooth = (self.nominal_dt_s * 18.0).max(dt);
        let alpha = (dt / tau_smooth).clamp(0.0, 1.0);
        bh.mdot_kg_s = bh.mdot_kg_s * (1.0 - alpha) + inst_mdot * alpha;
        let eta_rad = bh.radiative_efficiency();
        bh.luminosity_w = eta_rad * bh.mdot_kg_s * C_SI * C_SI;
        let l_edd = EDDINGTON_W_PER_MSUN * (bh.mass_kg / SOLAR_MASS_KG);
        bh.eddington_ratio = if l_edd > 0.0 {
            bh.luminosity_w / l_edd
        } else {
            0.0
        };

        // Advance and spawn relativistic polar jet plasma knots when actively feeding!
        let bh_pos = bh.pos_m;
        let bh_rs = bh.schwarzschild_radius_m();
        let edd = bh.eddington_ratio;
        let jet_speed = 0.45 * C_SI.min(self.view_radius_m / (self.nominal_dt_s * 35.0));
        self.jet_knots.retain_mut(|k| {
            k.pos_m += k.vel_m_s * dt;
            k.age_s += dt;
            k.age_s < k.max_age_s
        });
        if (swallowed > 0 || edd > 0.05) && self.jet_knots.len() < 160 {
            let spawn_n = (1 + swallowed.min(3)).min(4);
            for _ in 0..spawn_n {
                let sign = if self.next_rand() < 0.5 { 1.0 } else { -1.0 };
                let spread_x = (self.next_rand() - 0.5) * 0.14;
                let spread_y = (self.next_rand() - 0.5) * 0.14;
                let dir = V3::new(spread_x, spread_y, sign).normalized();
                let spd = jet_speed * (0.75 + 0.5 * self.next_rand());
                let max_age = (self.view_radius_m * 1.1 / spd.max(1.0)).max(dt * 12.0);
                self.jet_knots.push(JetKnot {
                    pos_m: bh_pos + dir * (bh_rs * 1.6),
                    vel_m_s: dir * spd,
                    age_s: 0.0,
                    max_age_s: max_age,
                    intensity: (0.45 + (edd.ln_1p() as f32) * 0.18).clamp(0.4, 1.0),
                });
            }
        }

        if self.diag.step_count % 2 == 0 {
            if self.accretion_history.len() >= 280 {
                self.accretion_history.pop_front();
            }
            self.accretion_history.push_back(AccretionSample {
                time_s: self.diag.time_s,
                mdot_kg_s: bh.mdot_kg_s,
                eddington_ratio: bh.eddington_ratio,
                accreted_solar: bh.accreted_mass_kg / SOLAR_MASS_KG,
            });
        }
        self.black_hole = Some(bh);
    }

    fn update_diagnostics(&mut self, grav_pot_j: f64, dt: f64) {
        let mut alive = 0usize;
        let mut peak_rho = 0.0_f64;
        let mut peak_temp = 0.0_f64;
        let mut max_v = 0.0_f64;
        let mut burn_sum = 0.0_f64;

        // Exact reduced mass-quadrupole second time derivative:
        // d^2 I_ab / dt^2 = 2 * sum_i m_i (v_a v_b + x_a a_b - (1/3) delta_ab (v^2 + x.a))
        // Evaluated around system COM for gauge invariance!
        let mut com = V3::default();
        let mut v_com = V3::default();
        let mut m_tot = 0.0;
        if let Some(bh) = self.black_hole {
            m_tot += bh.mass_kg;
            com += bh.pos_m * bh.mass_kg;
            v_com += bh.vel_m_s * bh.mass_kg;
        }
        let mut m0 = 0.0;
        let mut m1 = 0.0;
        let mut x0 = V3::default();
        let mut x1 = V3::default();
        for p in &self.particles {
            if !p.alive {
                continue;
            }
            alive += 1;
            peak_rho = peak_rho.max(p.rho_kg_m3);
            peak_temp = peak_temp.max(p.temp_k);
            max_v = max_v.max(p.vel_m_s.len());
            burn_sum += p.burn_frac;
            m_tot += p.mass_kg;
            com += p.pos_m * p.mass_kg;
            v_com += p.vel_m_s * p.mass_kg;
            if p.star_id == 0 {
                m0 += p.mass_kg;
                x0 += p.pos_m * p.mass_kg;
            } else {
                m1 += p.mass_kg;
                x1 += p.pos_m * p.mass_kg;
            }
        }
        if m0 > 0.0 && m1 > 0.0 {
            self.diag.binary_separation_m = (x1 / m1 - x0 / m0).len();
        } else {
            self.diag.binary_separation_m = 0.0;
        }
        if m_tot > 0.0 {
            com = com / m_tot;
            v_com = v_com / m_tot;
        }

        let mut iddot_xx = 0.0;
        let mut iddot_yy = 0.0;
        let mut iddot_xy = 0.0;
        let mut idot_xx = 0.0;
        let mut idot_yy = 0.0;
        let mut idot_xy = 0.0;
        for p in &self.particles {
            if !p.alive {
                continue;
            }
            let x = p.pos_m - com;
            let v = p.vel_m_s - v_com;
            let a = p.acc_m_s2;
            let m = p.mass_kg;
            iddot_xx += 2.0 * m * (v.x * v.x + x.x * a.x);
            iddot_yy += 2.0 * m * (v.y * v.y + x.y * a.y);
            iddot_xy += m * (2.0 * v.x * v.y + x.x * a.y + x.y * a.x);
            idot_xx += 2.0 * m * x.x * v.x;
            idot_yy += 2.0 * m * x.y * v.y;
            idot_xy += m * (x.x * v.y + x.y * v.x);
        }
        if let Some(bh) = self.black_hole {
            let x = bh.pos_m - com;
            let v = bh.vel_m_s - v_com;
            let a = bh.acc_m_s2;
            let m = bh.mass_kg;
            iddot_xx += 2.0 * m * (v.x * v.x + x.x * a.x);
            iddot_yy += 2.0 * m * (v.y * v.y + x.y * a.y);
            iddot_xy += m * (2.0 * v.x * v.y + x.x * a.y + x.y * a.x);
        }

        let pre = G_SI / (C_SI.powi(4) * GW_REF_DIST_M);
        let h_plus = pre * (iddot_xx - iddot_yy);
        let h_cross = pre * 2.0 * iddot_xy;
        let h_amp = (h_plus * h_plus + h_cross * h_cross).sqrt();

        // Instantaneous GW frequency from complex strain phase angle
        let phase = h_cross.atan2(h_plus);
        let mut freq_hz = self.diag.gw_freq_hz;
        if self.has_prev_gw_phase && dt > 0.0 && h_amp > 1e-35 {
            let mut dphi = phase - self.prev_gw_phase;
            while dphi > PI {
                dphi -= 2.0 * PI;
            }
            while dphi < -PI {
                dphi += 2.0 * PI;
            }
            let inst_f = dphi.abs() / (2.0 * PI * dt);
            if inst_f.is_finite() && inst_f < 25_000.0 {
                freq_hz = 0.85 * freq_hz + 0.15 * inst_f;
            }
        }
        self.prev_gw_phase = phase;
        self.has_prev_gw_phase = true;

        // Order-of-magnitude quadrupole GW luminosity L_GW ~ (c^3 / (4 G)) D^2 (2 pi f)^2 h^2
        let lum_w = if freq_hz > 0.0 {
            let omega = 2.0 * PI * freq_hz;
            (C_SI.powi(3) / (4.0 * G_SI)) * GW_REF_DIST_M * GW_REF_DIST_M * omega * omega * h_amp * h_amp
        } else {
            let _ = (idot_xx, idot_yy, idot_xy);
            0.0
        };

        let e_now = self.compute_total_energy(grav_pot_j);
        let p_now = self.total_momentum();
        let l_now = self.total_angular_momentum();
        let p_scale = (self.initial_mass_kg * (max_v.max(1.0))).max(1.0);
        let l_scale = self.initial_ang_momentum.len().max(1.0);

        self.diag.dt_s = dt;
        self.diag.alive_particles = alive;
        self.diag.peak_rho_kg_m3 = peak_rho;
        self.diag.peak_temp_k = peak_temp;
        self.diag.max_speed_over_c = max_v / C_SI;
        self.diag.mean_burn_frac = if alive > 0 {
            burn_sum / alive as f64
        } else {
            0.0
        };
        self.diag.total_energy_j = e_now;
        self.diag.energy_rel_drift = if self.initial_energy_j.abs() > 1.0 {
            (e_now - self.initial_energy_j).abs() / self.initial_energy_j.abs()
        } else {
            0.0
        };
        self.diag.linear_momentum_err = (p_now - self.initial_momentum).len() / p_scale;
        self.diag.angular_momentum_err = (l_now - self.initial_ang_momentum).len() / l_scale;
        self.diag.gw_h_plus = h_plus;
        self.diag.gw_h_cross = h_cross;
        self.diag.gw_peak_strain = self.diag.gw_peak_strain.max(h_amp);
        self.diag.gw_freq_hz = freq_hz;
        self.diag.gw_lum_w = lum_w;

        if self.diag.step_count % 2 == 0 {
            if self.gw_history.len() >= 280 {
                self.gw_history.pop_front();
            }
            self.gw_history.push_back(GwSample {
                time_s: self.diag.time_s,
                h_plus,
                h_cross,
                freq_hz,
                lum_w,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_emden_n15_reproduces_classic_central_concentration() {
        let sun = LaneEmdenProfile::solve_n15(SOLAR_MASS_KG, SOLAR_RADIUS_M);
        let rho_mean = SOLAR_MASS_KG / ((4.0 / 3.0) * PI * SOLAR_RADIUS_M.powi(3));
        let ratio = sun.rho_c_kg_m3 / rho_mean;
        // Exact analytical Lane-Emden n=1.5 value: rho_c / rho_mean = 5.99071
        assert!(
            (ratio - 5.99071).abs() < 0.02,
            "Lane-Emden n=1.5 rho_c/rho_mean = {ratio} (expected 5.99071)"
        );
        let r_half = sun.radius_at_mass_fraction(0.5);
        assert!(r_half > 0.3 * SOLAR_RADIUS_M && r_half < 0.65 * SOLAR_RADIUS_M);
    }

    #[test]
    fn barnes_hut_octree_matches_direct_exact_self_gravity() {
        let mut sim_direct = CompactMergerSim::new(CompactScenario::WhiteDwarfSuperShotgun, 192);
        sim_direct.gravity = GravitySolver::DirectExact;
        let mut bh_particles = sim_direct.particles.clone();
        let mut dummy1 = None;
        let mut dummy2 = None;
        compute_forces_and_thermo(
            &mut sim_direct.particles,
            &mut dummy1,
            sim_direct.eos,
            GravitySolver::DirectExact,
            sim_direct.eta,
            sim_direct.min_h_m,
            sim_direct.max_h_m,
            sim_direct.visc_alpha,
            sim_direct.visc_beta,
            0.0,
            1,
        );
        compute_forces_and_thermo(
            &mut bh_particles,
            &mut dummy2,
            sim_direct.eos,
            GravitySolver::BarnesHut { theta: 0.55 },
            sim_direct.eta,
            sim_direct.min_h_m,
            sim_direct.max_h_m,
            sim_direct.visc_alpha,
            sim_direct.visc_beta,
            0.0,
            4,
        );
        let mut err_sq = 0.0;
        let mut ref_sq = 0.0;
        for (a, b) in sim_direct.particles.iter().zip(bh_particles.iter()) {
            err_sq += (a.acc_m_s2 - b.acc_m_s2).len_sq();
            ref_sq += a.acc_m_s2.len_sq();
        }
        let rms_rel = (err_sq / ref_sq.max(1e-30)).sqrt();
        assert!(
            rms_rel < 0.015,
            "Barnes-Hut RMS relative acceleration error = {rms_rel:.4} (expected < 0.015)"
        );
    }

    #[test]
    fn direct_exact_collision_conserves_linear_and_angular_momentum_and_heats_shock() {
        let mut sim = CompactMergerSim::new(CompactScenario::WhiteDwarfSuperShotgun, 160);
        sim.gravity = GravitySolver::DirectExact;
        let t0 = sim.diag.peak_temp_k;
        for _ in 0..180 {
            sim.step(Some(0.015));
        }
        assert!(
            sim.diag.linear_momentum_err < 1e-11,
            "linear momentum drift = {:e}",
            sim.diag.linear_momentum_err
        );
        assert!(
            sim.diag.angular_momentum_err < 1e-10,
            "angular momentum drift = {:e}",
            sim.diag.angular_momentum_err
        );
        assert!(
            sim.diag.peak_temp_k > t0 * 5.0 && sim.diag.peak_temp_k > 1.5e9,
            "WD collision failed to shock-heat: T_peak = {:e} K (T0 = {:e})",
            sim.diag.peak_temp_k,
            t0
        );
        assert!(
            sim.diag.mean_burn_frac > 0.01,
            "White Dwarf Super Shotgun should ignite C/O burning, got burn_frac = {}",
            sim.diag.mean_burn_frac
        );
    }

    #[test]
    fn binary_neutron_star_merger_chirps_and_coalesces_cleanly() {
        let mut sim = CompactMergerSim::new(CompactScenario::BinaryNeutronStarMerger, 192);
        let sep0 = sim.diag.binary_separation_m;
        for _ in 0..220 {
            sim.step(None);
        }
        assert!(sim.diag.peak_rho_kg_m3.is_finite() && sim.diag.peak_rho_kg_m3 > 1e17);
        assert!(sim.diag.gw_peak_strain > 1e-23 && sim.diag.gw_peak_strain.is_finite());
        assert!(sim.gw_history.len() > 20);
        assert!(
            sim.diag.binary_separation_m < sep0 || !sim.diag.gw_inspiral_active,
            "2.5PN GW radiation reaction should shrink binary separation"
        );
    }

    #[test]
    fn black_holes_eating_stars_disrupt_shock_and_conservatively_accrete() {
        for sc in [
            CompactScenario::BlackHoleEatingWhiteDwarf,
            CompactScenario::BlackHoleEatingNeutronStar,
            CompactScenario::BlackHoleEatingSunStar,
        ] {
            let mut sim = CompactMergerSim::new(sc, 160);
            let m0 = sim.initial_mass_kg;
            for _ in 0..260 {
                sim.step(None);
            }
            // Total mass (BH + alive fluid) is conserved identically even across horizon capture!
            let m_now = sim.total_mass_kg();
            assert!(
                (m_now - m0).abs() / m0 < 1e-12,
                "{:?} total mass drift = {:e}",
                sc,
                (m_now - m0).abs() / m0
            );
            assert!(sim.diag.peak_temp_k.is_finite() && sim.diag.peak_temp_k > 1e5);
            let bh = sim.black_hole.unwrap();
            assert!(
                bh.mass_kg >= bh.initial_mass_kg,
                "{:?} BH mass must never shrink",
                sc
            );
        }
    }
}
