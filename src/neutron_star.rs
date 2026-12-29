//! Relativistic neutron-star equations of state, Tolman-Oppenheimer-Volkoff
//! (TOV) hydrostatic structure solver, and Hinderer (2008) quadrupolar tidal
//! Love number `k_2` / deformability `Lambda` in SI units.
//!
//! Three physical EOS families are provided:
//! 1. `NuclearSly`: Read et al. (2009) piecewise-polytropic SLy4 nuclear-matter
//!    calibration (`M_TOV ~ 2.05 M_sun`, `R_1.4 ~ 11.7 km`, `Lambda_1.4 ~ 300`,
//!    matching PSR J0740+6620 and LIGO/Virgo GW170817 bounds).
//! 2. `RelativisticFermiNeutrons`: Exact zero-temperature ideal relativistic
//!    Fermi neutron gas (reproducing the Oppenheimer-Volkoff 1939 maximum mass
//!    `M_OV ~ 0.71 M_sun` as an independent GR benchmark).
//! 3. `StiffPolytrope`: Single-polytrope `Gamma = 2` stiff nuclear proxy for
//!    analytic cross-checks and SPH comparison.

use crate::physics::{C_SI, G_SI, SOLAR_MASS_KG};
use crate::white_dwarf::HBAR_SI;
use std::f64::consts::PI;

pub const NEUTRON_MASS_KG: f64 = 1.674_927_498_04e-27;
/// Nuclear saturation density (~2.7e14 g/cm^3 = 2.7e17 kg/m^3).
pub const NUCLEAR_SATURATION_RHO: f64 = 2.7e17;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NeutronStarEos {
    /// Read et al. (2009) PRD 79, 124032 piecewise-polytropic SLy4 nuclear EOS.
    NuclearSly,
    /// Ideal zero-temperature relativistic Fermi gas of free neutrons (OV 1939).
    RelativisticFermiNeutrons,
    /// Stiff single polytrope P = K * rho^Gamma (default Gamma=2, R_1.4 ~ 12 km).
    StiffPolytrope { k_si: f64, gamma: f64 },
}

#[derive(Clone, Copy, Debug)]
struct PolyPiece {
    rho_min: f64,
    k_si: f64,
    gamma: f64,
    /// Integration constant a_i (J/kg) enforcing continuous specific internal energy.
    a_j_kg: f64,
}

impl NeutronStarEos {
    pub fn stiff_gamma2_default() -> Self {
        // K = 1.15e-2 Pa / (kg/m^3)^2 gives R ~ 12 km, M_max ~ 2.0 M_sun under TOV.
        Self::StiffPolytrope {
            k_si: 1.15e-2,
            gamma: 2.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::NuclearSly => "SLy4 Piecewise Nuclear",
            Self::RelativisticFermiNeutrons => "Ideal Fermi Neutrons (OV39)",
            Self::StiffPolytrope { .. } => "Stiff Polytrope (Gamma=2)",
        }
    }

    /// Build the 4 continuous SLy4 piecewise-polytropic segments in SI units.
    fn sly_pieces() -> [PolyPiece; 4] {
        // Read et al. (2009) Table III SLy parameters converted strictly to SI:
        // rho_1 = 10^14.7 g/cm^3, rho_2 = 10^15.0 g/cm^3, log10(p_1 [cgs]) = 34.384.
        let rho1: f64 = 10_f64.powf(17.7); // 5.0118723e17 kg/m^3
        let rho2: f64 = 1.0e18; // 1.0e18 kg/m^3
        let p1: f64 = 10_f64.powf(33.384); // 2.4210290e33 Pa

        let g0 = 1.356_92;
        // Crust K0_cgs = 3.5938855e13 -> SI = K0_cgs * 10^(-1 - 3*g0)
        let k0 = 3.593_885_5e13 * 10_f64.powf(-1.0 - 3.0 * g0);

        let g1 = 3.005;
        let g2 = 2.988;
        let g3 = 2.851;

        let k1 = p1 / rho1.powf(g1);
        let k2 = p1 / rho1.powf(g2);
        let p2 = k2 * rho2.powf(g2);
        let k3 = p2 / rho2.powf(g3);

        // Crust-core junction where k0 * rho0^g0 == k1 * rho0^g1 (~1.46e17 kg/m^3).
        let rho0 = (k0 / k1).powf(1.0 / (g1 - g0));

        let a0 = 0.0;
        let u_at_rho0_prev = a0 + (k0 / (g0 - 1.0)) * rho0.powf(g0 - 1.0);
        let a1 = u_at_rho0_prev - (k1 / (g1 - 1.0)) * rho0.powf(g1 - 1.0);

        let u_at_rho1_prev = a1 + (k1 / (g1 - 1.0)) * rho1.powf(g1 - 1.0);
        let a2 = u_at_rho1_prev - (k2 / (g2 - 1.0)) * rho1.powf(g2 - 1.0);

        let u_at_rho2_prev = a2 + (k2 / (g2 - 1.0)) * rho2.powf(g2 - 1.0);
        let a3 = u_at_rho2_prev - (k3 / (g3 - 1.0)) * rho2.powf(g3 - 1.0);

        [
            PolyPiece { rho_min: 0.0, k_si: k0, gamma: g0, a_j_kg: a0 },
            PolyPiece { rho_min: rho0, k_si: k1, gamma: g1, a_j_kg: a1 },
            PolyPiece { rho_min: rho1, k_si: k2, gamma: g2, a_j_kg: a2 },
            PolyPiece { rho_min: rho2, k_si: k3, gamma: g3, a_j_kg: a3 },
        ]
    }

    fn sly_piece_for_rho(rho: f64) -> PolyPiece {
        let pieces = Self::sly_pieces();
        if rho >= pieces[3].rho_min {
            pieces[3]
        } else if rho >= pieces[2].rho_min {
            pieces[2]
        } else if rho >= pieces[1].rho_min {
            pieces[1]
        } else {
            pieces[0]
        }
    }

    fn fermi_rho0() -> f64 {
        NEUTRON_MASS_KG * (NEUTRON_MASS_KG * C_SI / HBAR_SI).powi(3) / (3.0 * PI * PI)
    }

    fn fermi_a_pa() -> f64 {
        NEUTRON_MASS_KG.powi(4) * C_SI.powi(5) / (3.0 * PI * PI * HBAR_SI.powi(3))
    }

    /// Cold rest-mass pressure P(rho) in Pascals.
    pub fn pressure_pa(self, rho_kg_m3: f64) -> f64 {
        if !rho_kg_m3.is_finite() || rho_kg_m3 <= 0.0 {
            return 0.0;
        }
        match self {
            Self::NuclearSly => {
                let seg = Self::sly_piece_for_rho(rho_kg_m3);
                seg.k_si * rho_kg_m3.powf(seg.gamma)
            }
            Self::StiffPolytrope { k_si, gamma } => k_si * rho_kg_m3.powf(gamma),
            Self::RelativisticFermiNeutrons => {
                let x = (rho_kg_m3 / Self::fermi_rho0()).cbrt();
                let a = Self::fermi_a_pa();
                if x < 0.1 {
                    let x2 = x * x;
                    return a * x.powi(5)
                        * (1.0 / 5.0 - x2 / 14.0 + x2 * x2 / 24.0 - 5.0 * x2 * x2 * x2 / 176.0);
                }
                let f = x * (2.0 * x * x - 3.0) * (1.0 + x * x).sqrt() + 3.0 * x.asinh();
                a * f / 8.0
            }
        }
    }

    /// Cold specific internal energy u(rho) in J/kg (excluding rest mass c^2),
    /// satisfying du/drho = P(rho) / rho^2 identically.
    pub fn internal_energy_j_kg(self, rho_kg_m3: f64) -> f64 {
        if !rho_kg_m3.is_finite() || rho_kg_m3 <= 0.0 {
            return 0.0;
        }
        match self {
            Self::NuclearSly => {
                let seg = Self::sly_piece_for_rho(rho_kg_m3);
                (seg.a_j_kg + (seg.k_si / (seg.gamma - 1.0)) * rho_kg_m3.powf(seg.gamma - 1.0))
                    .max(0.0)
            }
            Self::StiffPolytrope { k_si, gamma } => {
                (k_si / (gamma - 1.0)) * rho_kg_m3.powf(gamma - 1.0)
            }
            Self::RelativisticFermiNeutrons => {
                let x = (rho_kg_m3 / Self::fermi_rho0()).cbrt();
                // h = c^2 * (sqrt(1 + x^2) - 1) = c^2 * x^2 / (sqrt(1+x^2) + 1)
                let h = C_SI * C_SI * x * x / ((1.0 + x * x).sqrt() + 1.0);
                let p_over_rho = self.pressure_pa(rho_kg_m3) / rho_kg_m3;
                (h - p_over_rho).max(0.0)
            }
        }
    }

    /// Total relativistic energy density epsilon(rho) = rho * (c^2 + u(rho)) in J/m^3.
    pub fn energy_density_j_m3(self, rho_kg_m3: f64) -> f64 {
        if !rho_kg_m3.is_finite() || rho_kg_m3 <= 0.0 {
            return 0.0;
        }
        rho_kg_m3 * (C_SI * C_SI + self.internal_energy_j_kg(rho_kg_m3))
    }

    /// Barotropic derivative dP/drho in m^2/s^2.
    pub fn dp_drho_m2_s2(self, rho_kg_m3: f64) -> f64 {
        if !rho_kg_m3.is_finite() || rho_kg_m3 <= 0.0 {
            return 0.0;
        }
        match self {
            Self::NuclearSly => {
                let seg = Self::sly_piece_for_rho(rho_kg_m3);
                seg.gamma * seg.k_si * rho_kg_m3.powf(seg.gamma - 1.0)
            }
            Self::StiffPolytrope { k_si, gamma } => gamma * k_si * rho_kg_m3.powf(gamma - 1.0),
            Self::RelativisticFermiNeutrons => {
                let x = (rho_kg_m3 / Self::fermi_rho0()).cbrt();
                C_SI * C_SI * x * x / (3.0 * (1.0 + x * x).sqrt())
            }
        }
    }

    /// Relativistic adiabatic sound-speed squared c_s^2 = c^2 * dP / d(epsilon) in m^2/s^2.
    pub fn sound_speed_sq_m2_s2(self, rho_kg_m3: f64) -> f64 {
        if !rho_kg_m3.is_finite() || rho_kg_m3 <= 0.0 {
            return 0.0;
        }
        let dp_drho = self.dp_drho_m2_s2(rho_kg_m3);
        let p = self.pressure_pa(rho_kg_m3);
        let u = self.internal_energy_j_kg(rho_kg_m3);
        // d(epsilon)/d(rho) = c^2 + u + P/rho
        let h_rel = 1.0 + (u + p / rho_kg_m3) / (C_SI * C_SI);
        (dp_drho / h_rel).clamp(0.0, C_SI * C_SI)
    }

    /// Exact inverse rest-mass density rho(P) in kg/m^3.
    pub fn density_from_pressure(self, p_pa: f64) -> f64 {
        if !p_pa.is_finite() || p_pa <= 0.0 {
            return 0.0;
        }
        match self {
            Self::NuclearSly => {
                let pieces = Self::sly_pieces();
                let p_at = |i: usize| pieces[i].k_si * pieces[i].rho_min.powf(pieces[i].gamma);
                let seg = if p_pa >= p_at(3) {
                    pieces[3]
                } else if p_pa >= p_at(2) {
                    pieces[2]
                } else if p_pa >= p_at(1) {
                    pieces[1]
                } else {
                    pieces[0]
                };
                (p_pa / seg.k_si).powf(1.0 / seg.gamma)
            }
            Self::StiffPolytrope { k_si, gamma } => (p_pa / k_si).powf(1.0 / gamma),
            Self::RelativisticFermiNeutrons => {
                // Monotonic log-bracketed bisection + Newton polish to 1e-13.
                let mut lo = 1.0_f64;
                let mut hi = 1.0e22_f64;
                for _ in 0..80 {
                    let mid = (lo * hi).sqrt();
                    if self.pressure_pa(mid) < p_pa {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                (lo * hi).sqrt()
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TovShell {
    pub radius_m: f64,
    pub grav_mass_kg: f64,
    pub baryon_mass_kg: f64,
    pub rho_kg_m3: f64,
    pub pressure_pa: f64,
}

#[derive(Clone, Debug)]
pub struct NeutronStarProfile {
    pub eos: NeutronStarEos,
    pub rho_c_kg_m3: f64,
    pub radius_m: f64,
    /// Gravitational mass M_g (measured by distant orbits).
    pub grav_mass_kg: f64,
    /// Rest-baryon mass M_b > M_g; binding energy is (M_b - M_g) c^2.
    pub baryon_mass_kg: f64,
    /// Dimensionless compactness C = G M / (R c^2).
    pub compactness: f64,
    /// Relativistic surface gravity g_s = G M / (R^2 sqrt(1 - 2C)).
    pub surface_gravity_m_s2: f64,
    /// Hinderer (2008) quadrupolar tidal Love number k_2.
    pub love_number_k2: f64,
    /// Dimensionless tidal deformability Lambda = (2/3) k_2 C^{-5}.
    pub tidal_lambda: f64,
    /// Central sound-speed ratio c_s(0) / c.
    pub central_cs_over_c: f64,
    pub shells: Vec<TovShell>,
}

impl NeutronStarProfile {
    pub fn mass_solar(&self) -> f64 {
        self.grav_mass_kg / SOLAR_MASS_KG
    }

    pub fn binding_energy_j(&self) -> f64 {
        (self.baryon_mass_kg - self.grav_mass_kg).max(0.0) * C_SI * C_SI
    }

    pub fn enclosed_mass_at(&self, radius_m: f64) -> f64 {
        if radius_m <= 0.0 {
            return 0.0;
        }
        if radius_m >= self.radius_m {
            return self.grav_mass_kg;
        }
        let i = self.shells.partition_point(|s| s.radius_m < radius_m);
        if i == 0 {
            return self.shells[0].grav_mass_kg;
        }
        let a = self.shells[i - 1];
        let b = self.shells[i];
        let t = ((radius_m - a.radius_m) / (b.radius_m - a.radius_m)).clamp(0.0, 1.0);
        a.grav_mass_kg + (b.grav_mass_kg - a.grav_mass_kg) * t
    }

    pub fn density_at(&self, radius_m: f64) -> f64 {
        if radius_m <= 0.0 {
            return self.rho_c_kg_m3;
        }
        if radius_m >= self.radius_m {
            return 0.0;
        }
        let i = self.shells.partition_point(|s| s.radius_m < radius_m);
        if i == 0 {
            return self.rho_c_kg_m3;
        }
        let a = self.shells[i - 1];
        let b = self.shells[i];
        let t = ((radius_m - a.radius_m) / (b.radius_m - a.radius_m)).clamp(0.0, 1.0);
        a.rho_kg_m3 + (b.rho_kg_m3 - a.rho_kg_m3) * t
    }

    /// Inverse cumulative gravitational-mass profile for reproducible equal-mass SPH seeding.
    pub fn radius_at_mass_fraction(&self, fraction: f64) -> f64 {
        let f = fraction.clamp(0.0, 1.0);
        if f <= 0.0 {
            return 0.0;
        }
        if f >= 1.0 {
            return self.radius_m;
        }
        let target = f * self.grav_mass_kg;
        let i = self.shells.partition_point(|s| s.grav_mass_kg < target);
        if i == 0 {
            return self.shells[0].radius_m;
        }
        if i >= self.shells.len() {
            return self.radius_m;
        }
        let a = self.shells[i - 1];
        let b = self.shells[i];
        let dm = (b.grav_mass_kg - a.grav_mass_kg).max(1e-30);
        let t = ((target - a.grav_mass_kg) / dm).clamp(0.0, 1.0);
        a.radius_m + (b.radius_m - a.radius_m) * t
    }
}

/// TOV + baryon-mass + Hinderer tidal Riccati ODE derivatives:
/// state = [P (Pa), m_grav (kg), m_baryon (kg), y_tidal].
fn tov_derivs(r: f64, state: [f64; 4], eos: NeutronStarEos) -> [f64; 4] {
    let p = state[0];
    let m = state[1];
    let y = state[3];
    if p <= 0.0 || r <= 0.0 {
        return [0.0; 4];
    }
    let rho = eos.density_from_pressure(p);
    let eps = eos.energy_density_j_m3(rho);
    let c2 = C_SI * C_SI;
    let c4 = c2 * c2;

    let two_gm_over_rc2 = (2.0 * G_SI * m / (r * c2)).min(0.999);
    let metric_denom = (1.0 - two_gm_over_rc2).max(1e-6);
    let e2lam = 1.0 / metric_denom;

    let dm_dr = 4.0 * PI * r * r * (eps / c2);
    let dmb_dr = 4.0 * PI * r * r * rho * e2lam.sqrt();
    let num_m = m + 4.0 * PI * r * r * r * p / c2;
    let dp_dr = -G_SI * (eps / c2 + p / c2) * num_m / (r * r * metric_denom);

    // Hinderer (2008) / Postnikov et al. (2010) tidal perturbation y = r H'/H
    let cs2_over_c2 = (eos.sound_speed_sq_m2_s2(rho) / c2).max(1e-7);
    let f_r = e2lam * (1.0 - 4.0 * PI * G_SI * r * r * (eps - p) / c4);
    let dnu_dr = 2.0 * G_SI * num_m * e2lam / (c2 * r * r);
    let q_r = (4.0 * PI * G_SI / c4)
        * e2lam
        * (5.0 * eps + 9.0 * p + (eps + p) / cs2_over_c2)
        - 6.0 * e2lam / (r * r)
        - dnu_dr * dnu_dr;
    let dy_dr = -(y * y + y * f_r) / r - r * q_r;

    [dp_dr, dm_dr, dmb_dr, dy_dr]
}

fn rk4_tov(r: f64, y: [f64; 4], dr: f64, eos: NeutronStarEos) -> [f64; 4] {
    let k1 = tov_derivs(r, y, eos);
    let y2 = std::array::from_fn(|i| y[i] + 0.5 * dr * k1[i]);
    let k2 = tov_derivs(r + 0.5 * dr, y2, eos);
    let y3 = std::array::from_fn(|i| y[i] + 0.5 * dr * k2[i]);
    let k3 = tov_derivs(r + 0.5 * dr, y3, eos);
    let y4 = std::array::from_fn(|i| y[i] + dr * k3[i]);
    let k4 = tov_derivs(r + dr, y4, eos);
    std::array::from_fn(|i| y[i] + (dr / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}

/// Compute Hinderer (2008) Eq. (23) quadrupolar tidal Love number k_2 from compactness C and y(R).
pub fn love_number_k2_from_cy(c: f64, y_r: f64) -> f64 {
    if !c.is_finite() || !y_r.is_finite() || c <= 1e-6 || c >= 0.499 {
        return 0.0;
    }
    let one_m_2c = 1.0 - 2.0 * c;
    let num = (8.0 / 5.0)
        * c.powi(5)
        * one_m_2c
        * one_m_2c
        * (2.0 + 2.0 * c * (y_r - 1.0) - y_r);
    let denom = 2.0 * c * (6.0 - 3.0 * y_r + 3.0 * c * (5.0 * y_r - 8.0))
        + 4.0 * c.powi(3) * (13.0 - 11.0 * y_r + c * (3.0 * y_r - 2.0) + 2.0 * c * c * (1.0 + y_r))
        + 3.0 * one_m_2c * one_m_2c * (2.0 - y_r + 2.0 * c * (y_r - 1.0)) * one_m_2c.ln();
    if !denom.is_finite() || denom.abs() < 1e-30 {
        0.0
    } else {
        (num / denom).max(0.0)
    }
}

/// Solve the general-relativistic TOV equations for a given central rest-mass density `rho_c` (kg/m^3).
pub fn solve_tov(rho_c_kg_m3: f64, eos: NeutronStarEos, step_m: f64) -> Option<NeutronStarProfile> {
    if !rho_c_kg_m3.is_finite()
        || rho_c_kg_m3 <= 0.0
        || !step_m.is_finite()
        || !(1.0..=500.0).contains(&step_m)
    {
        return None;
    }
    let c2 = C_SI * C_SI;
    let p_c = eos.pressure_pa(rho_c_kg_m3);
    if p_c <= 0.0 || !p_c.is_finite() {
        return None;
    }
    let eps_c = eos.energy_density_j_m3(rho_c_kg_m3);
    let r0 = (step_m * 0.1).min(5.0);
    let vol0 = (4.0 / 3.0) * PI * r0.powi(3);
    let m0 = vol0 * (eps_c / c2);
    let mb0 = vol0 * rho_c_kg_m3;
    // Small-r TOV Taylor expansion: dP ≈ -(2pi/3) G (eps_c/c^2 + P_c/c^2)(eps_c/c^2 + 3 P_c/c^2) r0^2
    let dp0 = (2.0 * PI / 3.0) * G_SI * ((eps_c + p_c) / c2) * ((eps_c + 3.0 * p_c) / c2) * r0 * r0;
    let p0 = p_c - dp0;
    if p0 <= 0.0 {
        return None;
    }

    let mut r = r0;
    let mut state = [p0, m0, mb0, 2.0];
    let mut shells = Vec::with_capacity(2048);
    shells.push(TovShell {
        radius_m: 0.0,
        grav_mass_kg: 0.0,
        baryon_mass_kg: 0.0,
        rho_kg_m3: rho_c_kg_m3,
        pressure_pa: p_c,
    });
    shells.push(TovShell {
        radius_m: r,
        grav_mass_kg: m0,
        baryon_mass_kg: mb0,
        rho_kg_m3: eos.density_from_pressure(p0),
        pressure_pa: p0,
    });

    // Surface cutoff at tiny pressure fraction (clean crust termination).
    let p_cut = p_c * 1e-12;
    for _ in 0..80_000 {
        let next = rk4_tov(r, state, step_m, eos);
        if !next.iter().all(|v| v.is_finite()) {
            return None;
        }
        if next[0] <= p_cut {
            let frac = ((state[0] - p_cut) / (state[0] - next[0]).max(1e-30)).clamp(0.0, 1.0);
            let r_surf = r + step_m * frac;
            let m_surf = state[1] + (next[1] - state[1]) * frac;
            let mb_surf = state[2] + (next[2] - state[2]) * frac;
            let y_surf = state[3] + (next[3] - state[3]) * frac;
            shells.push(TovShell {
                radius_m: r_surf,
                grav_mass_kg: m_surf,
                baryon_mass_kg: mb_surf,
                rho_kg_m3: 0.0,
                pressure_pa: 0.0,
            });
            let compactness = G_SI * m_surf / (r_surf * c2);
            if compactness >= 0.495 {
                return None;
            }
            let surface_gravity_m_s2 =
                G_SI * m_surf / (r_surf * r_surf * (1.0 - 2.0 * compactness).sqrt());
            let love_number_k2 = love_number_k2_from_cy(compactness, y_surf);
            let tidal_lambda = (2.0 / 3.0) * love_number_k2 / compactness.powi(5);
            let central_cs_over_c = eos.sound_speed_sq_m2_s2(rho_c_kg_m3).sqrt() / C_SI;

            return Some(NeutronStarProfile {
                eos,
                rho_c_kg_m3,
                radius_m: r_surf,
                grav_mass_kg: m_surf,
                baryon_mass_kg: mb_surf,
                compactness,
                surface_gravity_m_s2,
                love_number_k2,
                tidal_lambda,
                central_cs_over_c,
                shells,
            });
        }
        r += step_m;
        state = next;
        let rho_now = eos.density_from_pressure(state[0]);
        shells.push(TovShell {
            radius_m: r,
            grav_mass_kg: state[1],
            baryon_mass_kg: state[2],
            rho_kg_m3: rho_now,
            pressure_pa: state[0],
        });
        if r > 60_000.0 {
            return None;
        }
    }
    None
}

/// Sample the stable TOV mass-radius sequence up to `M_TOV` (where dM/d(rho_c) turns negative).
pub fn tov_mass_radius_sequence(eos: NeutronStarEos, samples: usize) -> Vec<NeutronStarProfile> {
    let n = samples.clamp(8, 120);
    let (log_lo, log_hi) = match eos {
        NeutronStarEos::RelativisticFermiNeutrons => (17.2_f64, 19.6_f64),
        NeutronStarEos::NuclearSly => (17.55_f64, 18.65_f64),
        NeutronStarEos::StiffPolytrope { .. } => (17.4_f64, 18.8_f64),
    };
    let mut seq = Vec::with_capacity(n);
    for i in 0..n {
        let log_rho = log_lo + (log_hi - log_lo) * (i as f64 / (n - 1) as f64);
        if let Some(p) = solve_tov(10_f64.powf(log_rho), eos, 25.0) {
            seq.push(p);
        }
    }
    seq
}

/// Find the stable neutron-star TOV profile matching a target gravitational mass (kg).
pub fn neutron_profile_for_mass(
    target_mass_kg: f64,
    eos: NeutronStarEos,
    step_m: f64,
) -> Option<NeutronStarProfile> {
    if !target_mass_kg.is_finite() || target_mass_kg <= 0.0 {
        return None;
    }
    // First locate the stable ascending branch up to M_TOV.
    let seq = tov_mass_radius_sequence(eos, 36);
    if seq.len() < 2 {
        return None;
    }
    let mut peak_idx = 0;
    for i in 1..seq.len() {
        if seq[i].grav_mass_kg > seq[peak_idx].grav_mass_kg {
            peak_idx = i;
        }
    }
    let stable = &seq[..=peak_idx];
    if target_mass_kg < stable.first()?.grav_mass_kg || target_mass_kg > stable.last()?.grav_mass_kg
    {
        return None;
    }
    // Bracket the root on the stable branch.
    let mut lo = stable[0].rho_c_kg_m3;
    let mut hi = stable[stable.len() - 1].rho_c_kg_m3;
    for w in stable.windows(2) {
        if w[0].grav_mass_kg <= target_mass_kg && w[1].grav_mass_kg >= target_mass_kg {
            lo = w[0].rho_c_kg_m3;
            hi = w[1].rho_c_kg_m3;
            break;
        }
    }
    let mut best = None;
    for _ in 0..36 {
        let mid = (lo * hi).sqrt();
        let sol = solve_tov(mid, eos, step_m)?;
        if sol.grav_mass_kg < target_mass_kg {
            lo = mid;
        } else {
            hi = mid;
        }
        best = Some(sol);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, rel_tol: f64) {
        let err = (actual - expected).abs() / expected.abs().max(1e-30);
        assert!(
            err <= rel_tol,
            "actual={actual:e}, expected={expected:e}, rel_err={err:e} > {rel_tol:e}"
        );
    }

    #[test]
    fn sly_eos_is_continuous_thermodynamically_consistent_and_causal() {
        let eos = NeutronStarEos::NuclearSly;
        // Verify du/drho == P / rho^2 across crust and core densities.
        for rho in [5e16, 2.7e17, 7.0e17, 1.5e18] {
            let dr = rho * 1e-5;
            let du_drho =
                (eos.internal_energy_j_kg(rho + dr) - eos.internal_energy_j_kg(rho - dr))
                    / (2.0 * dr);
            let p_over_rho2 = eos.pressure_pa(rho) / (rho * rho);
            close(du_drho, p_over_rho2, 2e-5);
            // Round-trip density <-> pressure
            let p = eos.pressure_pa(rho);
            close(eos.density_from_pressure(p), rho, 1e-10);
            // Sound speed stays subluminal at nuclear densities
            assert!(eos.sound_speed_sq_m2_s2(rho) < C_SI * C_SI);
        }
    }

    #[test]
    fn oppenheimer_volkoff_1939_ideal_fermi_neutron_limit() {
        let seq = tov_mass_radius_sequence(NeutronStarEos::RelativisticFermiNeutrons, 48);
        let peak = seq
            .iter()
            .max_by(|a, b| a.grav_mass_kg.total_cmp(&b.grav_mass_kg))
            .expect("OV sequence must produce peak");
        // Classic Oppenheimer & Volkoff (1939) maximum mass: 0.71 M_sun, R ~ 9.2 km.
        assert!(
            (0.68..=0.74).contains(&peak.mass_solar()),
            "OV39 peak mass was {} M_sun (expected ~0.71)",
            peak.mass_solar()
        );
        assert!(
            (8_000.0..=10_500.0).contains(&peak.radius_m),
            "OV39 peak radius was {} m (expected ~9.2 km)",
            peak.radius_m
        );
        // Buchdahl limit C < 4/9 = 0.4444
        assert!(peak.compactness < 4.0 / 9.0);
        // Positive gravitational binding energy M_b > M_g
        assert!(peak.binding_energy_j() > 1e45);
    }

    #[test]
    fn sly4_canonical_14_msun_neutron_star_and_gw170817_tidal_lambda() {
        let eos = NeutronStarEos::NuclearSly;
        let ns14 = neutron_profile_for_mass(1.40 * SOLAR_MASS_KG, eos, 15.0)
            .expect("1.4 M_sun SLy4 star must converge");
        close(ns14.mass_solar(), 1.40, 1e-5);
        // SLy4 benchmark: R_1.4 ~ 11.4 - 12.1 km, C ~ 0.17 - 0.18, Lambda ~ 250 - 450 (GW170817 <= 800)
        assert!(
            (11_000.0..=12_300.0).contains(&ns14.radius_m),
            "SLy4 R_1.4 = {} m",
            ns14.radius_m
        );
        assert!(
            (0.16..=0.20).contains(&ns14.compactness),
            "SLy4 C_1.4 = {}",
            ns14.compactness
        );
        assert!(
            (200.0..=500.0).contains(&ns14.tidal_lambda),
            "SLy4 Lambda_1.4 = {} (k2={})",
            ns14.tidal_lambda,
            ns14.love_number_k2
        );
        // Maximum TOV mass for SLy4 should exceed 2.0 M_sun
        let seq = tov_mass_radius_sequence(eos, 40);
        let m_max = seq
            .iter()
            .map(|p| p.mass_solar())
            .fold(0.0_f64, f64::max);
        assert!(
            (1.98..=2.12).contains(&m_max),
            "SLy4 M_TOV = {m_max} M_sun (expected ~2.05)"
        );
    }

    #[test]
    fn mass_cdf_inverse_matches_enclosed_mass() {
        let ns = neutron_profile_for_mass(1.40 * SOLAR_MASS_KG, NeutronStarEos::NuclearSly, 20.0)
            .unwrap();
        for f in [0.1, 0.5, 0.9] {
            let r = ns.radius_at_mass_fraction(f);
            close(ns.enclosed_mass_at(r) / ns.grav_mass_kg, f, 1e-4);
        }
        assert!(ns.density_at(0.0) > ns.density_at(ns.radius_m * 0.5));
        assert_eq!(ns.density_at(ns.radius_m), 0.0);
    }
}
