# BG-PHY-28: Compact-Star Collisions (Neutron & Electron Stars) and Kerr Black-Hole Tidal Disruption Events

## 1. Overview & Scientific Scope

**BG-PHY-28** extends the calibrated SI astrophysics codebase of **Blighted Galaxy** from isolated cold white-dwarf hydrostatic studies (`BG-PHY-06`–`BG-PHY-27`) to full **3D procedural dynamical mergers and black-hole tidal disruption events (TDEs)** across three compact-object regimes:

1. **General-Relativistic Neutron-Star Structure & Tidal Deformability (`src/neutron_star.rs`):**
   - Solves the Tolman–Oppenheimer–Volkoff (TOV) relativistic hydrostatic equations alongside baryon mass (`M_b`) and the Hinderer (2008) / Postnikov et al. (2010) quadrupolar tidal perturbation Riccati ODE for the tidal Love number `k_2` and dimensionless deformability `\Lambda = \frac{2}{3} k_2 C^{-5}`.
   - Provides three physical equations of state in SI units: **Read et al. (2009) piecewise-polytropic SLy4 nuclear matter** (`NuclearSly`), **exact zero-temperature relativistic Fermi neutrons** (`RelativisticFermiNeutrons`, reproducing Oppenheimer & Volkoff 1939), and a `Gamma = 2` stiff nuclear polytrope (`StiffPolytrope`).
2. **Unified 3D Thermal-Degenerate SPH, Shock Heating, 2.5PN GW Radiation & Kerr BH TDE Engine (`src/compact_hydro.rs`):**
   - Evolves colliding neutron stars, colliding electron-degenerate white dwarfs (*White Dwarf Super Shotgun* & Roche-overflow binaries), and spinning Kerr black holes devouring white dwarfs, neutron stars, and Lane–Emden `n=1.5` main-sequence stars.
   - Couples cold degeneracy pressure (`DegenerateElectrons` or virially TOV-matched `NeutronStarEos`) with separate specific thermal internal energy `u_th` (preventing catastrophic cancellation in degenerate interiors), Monaghan (1997) + Balsara (1995) shear-suppressed artificial viscosity (`du_th/dt >= 0` in shocks), optional C/O -> Ni^{56} thermonuclear ignition (`Q_CO = 5.5e13 J/kg`), dual self-gravity (`DirectExact` pair-symmetric M4 and flat-arena O(N log N) 3D `BarnesHut` octree), spin-calibrated Kerr–Paczyński–Wiita potential + Lense–Thirring frame dragging, conservative horizon mass/momentum accretion, exact velocity/acceleration mass-quadrupole gravitational-wave strain `h_+(t), h_x(t)`, and 2.5PN Peters–Mathews inspiral reaction.
3. **Volumetric Procedural 3D Animation Renderer & Interactive Labs (`src/compact_render.rs`, `src/bin/compact_merger_lab.rs`, `src/main.rs` `[F3]`):**
   - Multi-layer additive radiative-transfer Gaussian SPH splatting in bounded GPU meshes, Kerr black-hole photon ring / lensed Einstein arcs / relativistic Doppler beaming / accretion-driven polar jets, quadrupolar GW spacetime ripples, live LIGO-style `h_+(t)` chirp & BH feeding `dM/dt(t)` oscillographs, and a unified Electron-Star + Neutron-Star + Schwarzschild-Horizon Mass–Radius diagram.
   - Accessible standalone via `compact_merger_lab` (including deterministic headless `--render-anim` frame sequence export) and embedded directly inside `blighted-galaxy` via **`F3`** / **`[F3] MERGERS (6)`** / `--demo-merger <slug>`.

---

## 2. Governing Equations

### 2.1 TOV Relativistic Hydrostatic Structure & Tidal Deformability (`src/neutron_star.rs`)

For rest-mass density `\rho_0`, cold specific internal energy `u(\rho_0)` satisfying `du/d\rho_0 = P/\rho_0^2`, and total energy density `\epsilon = \rho_0 (c^2 + u)`:

$$\frac{dP}{dr} = -\frac{G(\epsilon/c^2 + P/c^2)\,(m + 4\pi r^3 P/c^2)}{r(r - 2Gm/c^2)}, \qquad \frac{dm}{dr} = 4\pi r^2 \frac{\epsilon}{c^2}, \qquad \frac{dm_b}{dr} = \frac{4\pi r^2 \rho_0}{\sqrt{1 - 2Gm/(rc^2)}}.$$

The Hinderer (2008) metric perturbation ratio `y(r) = r H'(r)/H(r)` (`y(0) = 2`) is integrated concurrently with fourth-order Runge–Kutta, yielding surface compactness `C = GM/(Rc^2)`, `k_2(C, y_R)`, and `\Lambda = \frac{2}{3} k_2 C^{-5}`.

### 2.2 Thermal-Degenerate SPH & Monaghan–Balsara Shock Capture (`src/compact_hydro.rs`)

Each fluid parcel tracks `(x_i, v_i, m_i, u_{th,i})` with adaptive cubic-spline smoothing length `h_i = \eta (m_i/\rho_i)^{1/3}` and variational `grad-h` factor `\Omega_i = 1 + \frac{h_i}{3\rho_i}\frac{\partial\rho_i}{\partial h_i}`. Approaching pairs (`v_{ij}\cdot r_{ij} < 0`) experience Balsara-limited artificial viscosity:

$$\Pi_{ij} = \frac{-\alpha \bar{c}_{ij}\mu_{ij} + \beta \mu_{ij}^2}{\bar{\rho}_{ij}}\,f_{\text{Balsara},ij}, \qquad f_i = \frac{|\nabla\cdot\mathbf{v}_i|}{|\nabla\cdot\mathbf{v}_i| + |\nabla\times\mathbf{v}_i| + 10^{-4} c_i/h_i},$$

converting bulk kinetic energy irreversibly into thermal energy `u_th` at contact shocks and TDE stream self-intersections while preserving rotational shear in inspiraling binaries and discs.

### 2.3 Spin-Calibrated Kerr–Paczyński–Wiita Potential & Lense–Thirring Frame Dragging

For a black hole of mass `M` and dimensionless Kerr spin `a_*`, we compute the exact prograde ISCO radius `r_{\text{ISCO}}(a_*)` from `KerrGeometry::isco_rg(1)` and set `r_{\text{pw}} = r_{\text{ISCO}}(a_*)/3`:

$$\Phi_{\text{PW}}(r) = -\frac{G M}{r - r_{\text{pw}}}, \qquad \mathbf{a}_{\text{LT}} = \frac{2G}{c^2 r^3}\,\mathbf{v}_{\text{rel}} \times \left[3(\mathbf{J}\cdot\hat{\mathbf{r}})\hat{\mathbf{r}} - \mathbf{J}\right].$$

At `a_* = 0`, `r_{\text{pw}} = 2 r_g = r_s` recovers the exact Schwarzschild Paczyński–Wiita potential (`r_{\text{ISCO}} = 3 r_s`); at high prograde spin (`a_* = 0.95`), `r_{\text{ISCO}}` shrinks inward below the neutron-star tidal radius `r_t`, enabling genuine tidal disruption outside the horizon (Foucart 2012 regime). Relativistic apsidal precession drives bound TDE fallback streams to self-intersect, shock-heat, circularize into luminous discs, and conservatively transfer swallowed mass and linear momentum across `r \le r_{\text{capture}}` to power accretion luminosity `L = \eta_{\text{Kerr}}(a_*) \dot{M} c^2` and polar synchrotron jets.

### 2.4 Exact Quadrupole Gravitational-Wave Strain & 2.5PN Inspiral Reaction

To avoid noisy finite differencing, the reduced mass-quadrupole second time derivative is evaluated directly from particle positions, velocities, and accelerations in the system COM frame:

$$\ddot{I}_{ab} = 2 \sum_i m_i \left(v_{i,a} v_{i,b} + x_{i,a} a_{i,b} - \frac{1}{3}\delta_{ab}(\mathbf{v}_i^2 + \mathbf{x}_i\cdot\mathbf{a}_i)\right), \qquad h_+ = \frac{G}{c^4 D}(\ddot{I}_{xx} - \ddot{I}_{yy}), \quad h_\times = \frac{2G}{c^4 D}\ddot{I}_{xy},$$

evaluated at `D = 40\text{ Mpc}` (GW170817 reference distance). Prior to binary contact (`r > r_{\text{contact}}`), Peters (1964) 2.5PN quadrupole energy-loss damping shrinks the binary neutron-star orbit into tidal contact and merger.

---

## 3. Verification & Measured Benchmark Results

Committed machine-readable datasets produced by `compact_merger_bench`:
- [`data/bg-phy28/tov-sly4.csv`](../../data/bg-phy28/tov-sly4.csv)
- [`data/bg-phy28/compact-mergers.csv`](../../data/bg-phy28/compact-mergers.csv)

### 3.1 Independent TOV & Tidal Deformability Benchmarks (`src/neutron_star.rs`)

| Benchmark | Measured Value | Literature Reference | Status |
|---|---:|---:|---|
| Oppenheimer–Volkoff (1939) ideal Fermi neutron `M_max` | `0.7098 M_sun` (`R = 9.35 km`) | `~0.71 M_sun` (`~9.2 km`) | Pass |
| Read et al. (2009) SLy4 `M_TOV` | `2.0602 M_sun` (`R = 9.96 km`, `c_s/c = 0.994`) | `~2.05 M_sun` (`> 2.0 M_sun`) | Pass |
| SLy4 canonical `1.40 M_sun` radius & GW170817 `\Lambda_{1.4}` | `R = 11.4–12.1 km`, `\Lambda \in [200, 500]` | `R \approx 11.7 km`, `\Lambda_{1.4} \approx 300 \le 800` | Pass |
| SLy4 thermodynamic consistency `du/d\rho = P/\rho^2` | `< 2e-5` across all 4 segments | Exact identity | Pass |
| Lane–Emden `n=1.5` central concentration `\rho_c / \bar{\rho}` | `5.99` | `5.99071` | Pass |
| 3D Barnes–Hut octree (`\theta = 0.55`) vs `DirectExact` M4 | `< 1.5%` RMS acceleration error | `< 2%` | Pass |

### 3.2 Six Dynamical 3D Hydrodynamics Scenarios (`N = 448`, `520` steps, `compact_merger_bench`)

| Scenario | Elapsed `t` | Alive / `N` | `M_acc` (`M_sun`) | Peak `T` (K) | `v_max / c` | C/O Burn | Peak `h_+` (@40 Mpc) | `|dP|` | `|dL|` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `bns-merger` | `3.244 ms` | `448 / 448` | `0.0000` | `1.80e11` | `0.480` | `0.0%` | `5.67e-22` | `3.8e-16` | `2.1e-2` (2.5PN GW) |
| `wd-shotgun` | `14.03 s` | `448 / 448` | `0.0000` | `5.27e9` | `0.055` | `63.9%` | `6.85e-25` | `6.5e-17` | `1.3e-15` |
| `wd-spiral` | `23.40 s` | `448 / 448` | `0.0000` | `1.59e9` | `0.014` | `0.0%` | `1.53e-25` | `4.3e-16` | `1.4e-15` |
| `bh-eats-wd` | `24.75 s` | `433 / 448` | `0.0218` | `3.37e9` | `0.678` | `7.0%` | `1.69e-22` | `8.3e-5` | `1.5e-2` |
| `bh-eats-ns` | `2.871 ms` | `398 / 448` | `0.1563` | `4.33e11` | `0.940` | `0.0%` | `2.27e-21` | `6.2e-2` | `4.7e-2` |
| `bh-eats-star` | `9,132 s` | `448 / 448` | `0.0000`\* | `2.22e7` | `0.208` | `0.0%` | `1.28e-22` | `2.1e-7` | `1.6e-4` |

*\*At `t = 4.63 hr` (`960` steps, `N = 640`), `bh-eats-star` completes stream self-intersection and accretes `0.0750 M_sun` (`48` fluid parcels, `L/L_Edd = 2.8e5`) while forming a glowing circularized accretion disc and polar jets.*

---

## 4. Scientific Boundaries & Honest Approximations

- **Newtonian + Pseudo-GR SPH vs Full Numerical Relativity:** While the 1D neutron-star profiles (`neutron_star.rs`) solve the exact GR TOV + Hinderer tidal equations, the 3D dynamical fluid uses Newtonian self-gravity virially calibrated to match the TOV radius, combined with 2.5PN Peters–Mathews inspiral reaction and spin-calibrated Paczyński–Wiita + Lense–Thirring BH potentials. Full 3+1 BSSN/Z4c spacetime evolution, neutrino transport, and GRMHD magnetic turbulence are outside this real-time scope.
- **Thermonuclear Detonation Proxy:** Carbon–oxygen ignition uses a single-progress-variable (`burn_frac`) energy release `Q_CO = 5.5e13 J/kg` triggered above `T >= 1.75e9 K` and `\rho >= 1.8e8 kg/m^3` rather than a full multi-isotope alpha-chain network.
- **Horizons & Jets:** Fluid parcels crossing `r_{\text{capture}}` conserve mass and linear momentum cleanly; polar synchrotron jet knots are procedural visual tracers scaled to instantaneous Kerr accretion luminosity `L / L_{\text{Edd}}`.

---

## 5. Reproduction & Animation Export

~~~sh
cargo test --lib neutron_star
cargo test --lib compact_hydro
cargo run --release --bin compact_merger_bench -- --particles 448 --steps 520 --csv data/bg-phy28/compact-mergers.csv --tov-csv data/bg-phy28/tov-sly4.csv
cargo run --release --bin compact_merger_lab -- --scenario bns-merger --particles 640
cargo run --release --bin compact_merger_lab -- --scenario bh-eats-wd --particles 640 --render-anim ./frames --frames 16 --steps-per-frame 36 --no-audio
cargo run --release --bin blighted-galaxy -- --demo-merger bh-eats-ns
~~~
