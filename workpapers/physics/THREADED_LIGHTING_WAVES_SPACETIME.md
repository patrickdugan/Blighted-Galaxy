# BG-PHY-29: Multi-Threaded Dynamic Lighting, Wave Fronts, Spacetime Ripples & SPH Parallelism

## 1. Objective & Architecture

BG-PHY-29 introduces a deterministic, zero-external-dependency multi-threaded visual and physical field engine integrated across both the 3D compact-merger astrophysics laboratory (`compact_merger_lab` and `blighted-galaxy` `F3`) and all live tactical combat modes (`1` Fleet Intercept, `2` Tidal Interdiction, `4–6` Campaign Missions, and `7` M3 Close-Contact Boxing).

The pipeline is partitioned into four headless, bitwise-deterministic parallel modules plus a GPU streaming wrapper:

| Module | Role | Parallel Mechanism |
| --- | --- | --- |
| `src/worker_pool.rs` | Process-wide persistent scoped worker pool (`global_pool()`) | Persistent background threads with cache-line-padded per-worker `AtomicUsize` + `Condvar` channels |
| `src/wave_field.rs` | 2D isotropic 9-point damped wave-equation PDE + retarded quadrupolar GW & diffeomorphic Kerr metric | Row-striped `par_chunks_4_mut` / `par_chunks_mut` |
| `src/threaded_fx.rs` | Volumetric multi-light shading, Blinn–Phong wave-front speculars, lit gravitational/wave-coupled particles & Macroquad GPU batching | Row-striped RGBA shading + chunked particle advection/lighting |
| `src/compact_hydro.rs` | Fused 3D SPH neighbor gathering, 4-pass adaptive `h/rho/Omega`, EOS, Balsara `div/curl`, symmetric SPH pressure/viscosity & Barnes–Hut octree gravity | Three persistent-pool passes with sequential deterministic reductions |
| `src/bin/threaded_fx_bench.rs` | 1-vs-N thread scaling and bitwise-determinism benchmark | Writes `data/bg-phy29/threaded-fx-scaling.csv` |

---

## 2. Governing Equations

### 2.1 Isotropic 9-Point Damped Wave-Front PDE & Mur Absorbing Boundaries (`WaveFrontGrid`)

Shock wave fronts (mergers, Type Ia detonations, black-hole horizon accretion bursts, relativistic projectile Cherenkov wakes, Hawking EMP pulses, and M3 boxing impacts) evolve on a 2D grid via the damped wave equation:

$$\frac{\partial^2 u}{\partial t^2} + \gamma \frac{\partial u}{\partial t} = c^2 \nabla^2 u$$

To eliminate diamond-shaped directional dispersion on Cartesian grids, the spatial Laplacian uses the Patra–Karttunen isotropic 9-point stencil:

$$\nabla^2_{\mathrm{iso}} u_{i,j} = \frac{4\,(u_{i\pm 1,j} + u_{i,j\pm 1}) + (u_{i\pm 1,j\pm 1}) - 20\,u_{i,j}}{6}$$

Temporal integration uses centered second differences with sub-stepping constrained to Courant number $\lambda = c\,\Delta t \le 0.64$:

$$u^{n+1} = \frac{2 u^n - (1 - \tfrac{1}{2}\gamma \Delta t)\,u^{n-1} + \lambda^2 \nabla^2_{\mathrm{iso}} u^n}{1 + \tfrac{1}{2}\gamma \Delta t}$$

Outgoing wave fronts exit all four viewport walls cleanly without artificial boundary reflections via Mur's first-order absorbing boundary condition:

$$u^{n+1}_{\mathrm{wall}} = u^n_{\mathrm{inner}} + \frac{\lambda - 1}{\lambda + 1}\left(u^{n+1}_{\mathrm{inner}} - u^n_{\mathrm{wall}}\right)$$

Chromatic wave-front RGB channels diffuse alongside the scalar wave amplitude so colliding colored shocks (e.g., cyan vs. magenta) interfere and blend physically.

### 2.2 Dynamic Multi-Light Volumetric Scattering & Wave-Front Speculars (`ThreadedFxCore`)

Each active `PointLight` $(x_\ell, y_\ell, r_\ell, I_\ell, \mathbf{c}_\ell)$ illuminates both the volumetric background nebula dust and inclined wave-front crests using an algebraic Plummer inverse-cube falloff (hardware `sqrt`, avoiding costly per-pixel `powf` calls):

$$A_\ell(\mathbf{x}) = I_\ell \left(1 + \frac{\|\mathbf{x} - \mathbf{x}_\ell\|^2}{r_\ell^2}\right)^{-3/2}$$

Wave-front surface normals are constructed directly from the discrete height gradient $\mathbf{n} = \mathrm{norm}(-k\,\partial_x u,\,-k\,\partial_y u,\,1)$ and shaded with Blinn–Phong specular highlights ($\mathbf{h} = \mathrm{norm}(\mathbf{l} + \hat{\mathbf{z}})$, $(\mathbf{n}\cdot\mathbf{h})^6$) so dynamic point lights glint across passing shock rings.

### 2.3 Diffeomorphic Kerr Curvature Funnel & Retarded Quadrupolar GW Metric (`SpacetimeRippleField`)

Naive inverse-power coordinate pulls fold grid lines inside out near compact cores when $|\Delta r| > r$. To guarantee a strictly non-folding coordinate diffeomorphism ($\det J > 0$ everywhere), each gravity well $(x_w, y_w, s_w, a_*, r_c)$ applies a bounded monotone radial contraction composed with a smooth Kerr Lense–Thirring azimuthal rotation:

$$w(r) = \frac{1}{1 + r^2 / \sigma^2}, \qquad r' = r\,(1 - \alpha\,w(r)), \quad \alpha \le 0.36, \qquad \Delta\theta = a_*\,\beta\,w(r), \quad |\beta| \le 0.42$$

Because $\frac{d}{dr}[r(1 - \alpha w(r))] \ge 1 - \alpha \ge 0.64 > 0$ everywhere, warped geodesic lines curve smoothly into the gravitational funnel and twist with Kerr frame dragging without ever crossing or pinching.

Retarded quadrupolar gravitational-wave emissions $(h_+(t_{\mathrm{ret}}), h_\times(t_{\mathrm{ret}}))$ propagate outward at finite speed $c_{\mathrm{vis}}$ from a timestamped ring buffer ($t_{\mathrm{ret}} = t - r / c_{\mathrm{vis}}$). Azimuthal $m=2$ harmonics are evaluated algebraically with zero `atan2` calls:

$$\cos 2\phi = \frac{\Delta x^2 - \Delta y^2}{r^2}, \qquad \sin 2\phi = \frac{2\,\Delta x\,\Delta y}{r^2}$$

and apply transverse-traceless geodesic deviation:

$$\begin{pmatrix}\delta x \\ \delta y\end{pmatrix} = \frac{\varepsilon}{2}\begin{pmatrix} h_+ & h_\times \\ h_\times & -h_+ \end{pmatrix}\begin{pmatrix} \Delta x \\ \Delta y \end{pmatrix}$$

### 2.4 Lit Wave/Gravity-Coupled Particles & Event-Horizon Swallowing

Up to `8,192` dynamically lit particles integrate gravitational funnel acceleration, Kerr azimuthal frame-drag swirl, and shock-wave gradient advection ($-\kappa \nabla u$), accumulating per-particle illumination from all live point lights. Particles crossing inside a strong black-hole gravity well ($s_w \ge 0.04$, $r < 0.96\,r_c$) are swallowed cleanly, and the GPU splat pass masks the relativistic black-hole shadow disk so event horizons remain strictly pitch-black.

---

## 3. Persistent Worker Pool & Threading Granularity

An initial `std::thread::scope` prototype exhibited severe Windows OS thread-creation (`CreateThread`) overhead across 6 dispatches per FX frame and 6 dispatches per SPH step (peaking at `93.8 ms/frame` at `T=12` and `333.8 ms/step` at `T=16`). Replacing per-step thread spawning with `worker_pool::global_pool()`—a zero-dependency persistent thread pool with cache-line-aligned per-worker channels (`#[repr(align(64))]`), short user-space spin (`256` iterations) before `Condvar` parking, and work-size-calibrated thread caps (`>= 16k` wave cells/worker, `>= 2,048` particles or lattice vertices/worker)—eliminated thread-lifecycle thrashing while preserving 100% bitwise identity between 1 and $N$ threads.

In `src/compact_hydro.rs`, `compute_forces_and_thermo` was refactored into three persistent-pool passes:
1. Parallel spatial-hash neighbor gathering (`neighbors`).
2. Fused 4-iteration adaptive $h_i / \rho_i / \Omega_i$ closure + EOS thermodynamics + Balsara $\nabla\cdot\mathbf{v} / |\nabla\times\mathbf{v}|$.
3. Fused symmetric SPH pressure/Monaghan–Balsara viscosity/shock heating + self-gravity (DirectExact or 3D Barnes–Hut octree) + Kerr Paczyński–Wiita/Lense–Thirring acceleration, with sequential $0\ldots N-1$ reduction of potential energy and black-hole recoil for exact bitwise invariance.

---

## 4. Scaling & Determinism Benchmark (`data/bg-phy29/threaded-fx-scaling.csv`)

Measured on a 20-logical-core Windows x86_64 host via:

```sh
cargo run --release --bin threaded_fx_bench -- --csv data/bg-phy29/threaded-fx-scaling.csv
```

### 4.1 Threaded FX Pipeline (`224 x 128` wave PDE, `24` point lights, `52 x 30` geodesic lattice, `6,144` lit particles, 36 frames)

| Threads | Mean ms/frame | Speedup vs 1T | Bitwise Match 1T | Stage Breakdown (`wave / light / part`) |
| ---: | ---: | ---: | :---: | --- |
| 1 | 17.48 ms | 1.00x | `true` | `2.14 / 14.13 / 0.94 ms` |
| 2 | 10.09 ms | 1.73x | `true` | `1.76 /  7.41 / 0.66 ms` |
| 4 |  7.70 ms | 2.27x | `true` | `1.66 /  5.10 / 0.74 ms` |
| 8 |  6.80 ms | 2.57x | `true` | `1.74 /  4.03 / 0.81 ms` |
| 12 | 6.56 ms | **2.66x** | `true` | `1.76 /  3.89 / 0.67 ms` (`3.63x` light) |
| 16 | 6.63 ms | 2.64x | `true` | `1.88 /  3.86 / 0.68 ms` (`3.66x` light) |

Compared against the initial Pass-1 `std::thread::scope` + `powf` implementation (`49.48 ms` at `T=1`, `93.83 ms` at `T=12`), total frame time dropped by **7.5x–14.3x** while staying bitwise-identical across all thread counts.

### 4.2 Multi-Threaded 3D SPH + Barnes–Hut Octree (`N = 1,024` Binary Neutron Star Merger, 20 steps)

| Threads | Mean ms/step | Speedup vs 1T | Bitwise Match 1T | Peak Density $\rho_{\max}$ |
| ---: | ---: | ---: | :---: | --- |
| 1 | 73.56 ms | 1.00x | `true` | `8.5910e17 kg/m^3` |
| 2 | 59.07 ms | 1.25x | `true` | `8.5910e17 kg/m^3` |
| 4 | 35.70 ms | 2.06x | `true` | `8.5910e17 kg/m^3` |
| 8 | **19.37 ms** | **3.80x** | `true` | `8.5910e17 kg/m^3` |
| 12 | 26.17 ms | 2.81x | `true` | `8.5910e17 kg/m^3` |
| 16 | 25.41 ms | 2.89x | `true` | `8.5910e17 kg/m^3` |

`default_worker_threads()` defaults to `available_parallelism().clamp(1, 8)`, landing directly on the empirical desktop sweet spot (`6.80 ms/frame` FX, `19.37 ms/step` 3D SPH).

---

## 5. Verification Gates & Controls

Unit tests verifying physical invariants, visual geometry, and thread determinism (`cargo test --all-targets`):
- `worker_pool::tests::persistent_pool_chunk_dispatch_is_exact_and_deterministic`
- `worker_pool::tests::persistent_pool_4_slice_dispatch_covers_every_element_once`
- `wave_field::tests::wave_pde_is_bitwise_deterministic_across_thread_counts`
- `wave_field::tests::wave_pde_is_isotropic_damped_and_superposes_linearly`
- `wave_field::tests::spacetime_metric_propagates_retarded_ripples_and_matches_across_threads` (includes strict $\det J > 0$ non-folding check across every cell quad!)
- `threaded_fx::tests::full_threaded_fx_pipeline_is_bitwise_identical_between_1_and_8_threads`
- `threaded_fx::tests::dynamic_lights_brighten_nearby_particles_over_distant_ones`
- `threaded_fx::tests::black_hole_horizon_swallows_infalling_lit_particles`

**Interactive Controls (both `compact_merger_lab` and `blighted-galaxy` Combat / `F3` Mergers):**
- **`L`** — Cycle dynamic lighting mode (`FULL` / `SUBTLE` / `OFF`)
- **`O`** — Toggle warped spacetime geodesic lattice & retarded GW ripple caustics
- **`P`** — Trigger manual relativistic shock-wave ring & lit particle burst

---

## 6. Scientific & Visual Scope Boundaries

- The 2D wave-front PDE (`WaveFrontGrid`) and retarded GW visualization (`SpacetimeRippleField`) provide real-time physical wave mechanics (isotropic dispersion, superposition, absorbing boundaries, transverse-traceless $+/\times$ quadrupole geometry, and diffeomorphic Kerr frame dragging) coupled to live SI simulation observables (`h_+`, `h_x`, `f_GW`, C/O burn rate, BH accretion rate, relativistic shots, and boxing hits). They are visual/tactical field layers rather than a 3+1 numerical-relativity Einstein solver.
- The underlying 3D SPH self-gravity, TOV EOS, Monaghan–Balsara shocks, and conservation diagnostics remain physically isolated in `compact_hydro.rs` and `neutron_star.rs`.
