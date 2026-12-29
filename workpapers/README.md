# Workpapers

The historical game-design and setting documents remain in [design/](design/) and [lore/](lore/), copied from the initial recovery text archive. New research lives under \`physics/\`. Historical transcription and new science are deliberately separated.

- [Game Design Treatment](design/game-design-treatment.txt), 10 pages and approximately 4,626 whitespace-delimited words; primary account of the three gameplay modes, tiering, mechanical resources and initial prototype requirements.
- [Blighted Galaxy Macro-history](lore/macro-history.txt), 7 pages and approximately 1,902 whitespace-delimited words; episodes I–XXII, with many titles and brief synopses.
- [SI Physics Workpaper](physics/SI_PHYSICS.md), a new engineering workpaper with equations, numerical reference values, scale separations and validation tests.

- [BG-PHY-04: Strong Field, Causality and Self-Gravitating Debris](physics/STRONG_FIELD_CAUSAL_SPH.md), the new Schwarzschild solver, causal history integration and 2D SPH-style debris equations, tests and executable lab.

- [BG-PHY-05: Kerr Photons and 3D SPH](physics/KERR_PHOTON_SPH3.md), including Kerr equations, photon trajectories, polytropic 3D fluid, mesh batching, regression gates and known limitations.

- [BG-PHY-06: Kerr Camera and Cold White Dwarfs](physics/KERR_CAMERA_WHITE_DWARF.md), with non-equatorial Carter photon ray tracing, ZAMO camera, cold electron degeneracy EOS and a hydrostatic stellar model.

- [BG-PHY-07: Kerr Optical Acquisition and SPH Relaxation](physics/KERR_CAUSAL_RELAX.md), connecting the Kerr null-ray tracer to moving recorded worldlines, plus damped degenerate stellar initial conditions and measured resolution biases.

- [BG-PHY-08: Moving Kerr Observers and Adaptive-h White-Dwarf SPH](physics/ADAPTIVE_SPH_MOVING_OBSERVER.md), with local optical aberration, emitter-rest-frame target envelopes, variational grad-h pressure corrections, and fixed/adaptive resolution comparisons.

- [BG-PHY-09: Variational Adaptive Plummer Gravity and Shell-balanced White Dwarfs](physics/GRAD_H_GRAVITY_SHELL_SEED.md), with the gravitational zeta/Omega correction, equal-mass stellar shells, energy-gradient checks and 64–512-particle A/B results.

- [BG-PHY-10: Poisson-matched cubic M4 gravity and approximately cubic shells](physics/M4_GRAVITY_CUBIC_SHELLS.md), with the Price–Monaghan equations, hydrostatic mass-CDF shell allocation, 64–1024-particle experiments and explicit undamped stability results.

- [BG-PHY-11: SPH neighbor search and high-resolution stellar stability](physics/NEIGHBOR_MASS_PROFILE_HOLD.md), with compact-support cell neighbors, radial mass-CDF percentiles and the 1,024-particle undamped reference run.

- [BG-PHY-12: Radial stellar force balance and tapered SPH damping](physics/RADIAL_FORCE_RELAX_SCHEDULE.md), separating pressure and gravity accelerations, comparing matched-duration preparation schedules, and testing undamped mass-profile stability.

- [BG-PHY-13: eta sweep and hydrostatic field convergence](physics/ETA_HYDROSTATIC_SWEEP.md), comparing smoothing length, physical neighbor counts, force-balance bias and three-dynamical-time stability at N=256–1,024.

- [BG-PHY-14: Growing neighbor counts, implicit h–rho roots and independent shell orientations](physics/NEIGHBOR_GROWTH_HROOT.md), with root closure mathematics, the eta(N) consistency law, multi-layout numerical experiment and strict undamped stability gates.

- [BG-PHY-28: Compact-Star Collisions (Neutron & Electron Stars) and Kerr Black-Hole TDEs](physics/COMPACT_MERGERS_AND_TDE.md), adding relativistic TOV neutron-star structure & Hinderer tidal Love numbers (`SLy4` / `OV39`), 3D thermal-degenerate SPH mergers with Monaghan–Balsara shock capture, C/O Type Ia ignition, 2.5PN GW chirp extraction, spin-calibrated Kerr–Paczyński–Wiita black-hole feeding & jets, and volumetric procedural animation (`compact_merger_lab`, `compact_merger_bench`, and `blighted-galaxy` `F3`).

- [BG-PHY-29: Multi-Threaded Dynamic Lighting, Wave Fronts, Spacetime Ripples & SPH Parallelism](physics/THREADED_LIGHTING_WAVES_SPACETIME.md), introducing a zero-dependency persistent scoped `WorkerPool`, 2D isotropic 9-point Patra–Karttunen wave-equation PDE with Mur absorbing boundaries, Blinn–Phong wave-front speculars + multi-light volumetric shading, diffeomorphic Kerr funnel & retarded quadrupolar `+`/`×` GW spacetime ripples, dynamically lit horizon-masked particle physics, fused parallel 3D SPH + Barnes–Hut octree scaling (`threaded_fx_bench`), and interactive `L`/`O`/`P` controls across `compact_merger_lab` and `blighted-galaxy`.

- [Arcade Pixel Physics, Darksynth OST, Monster Pixel Art & Multi-Campaign Expansion](strategy/ARCADE_SYNTH_MONSTERS_CAMPAIGNS.md), documenting the 5 canon-adapted campaigns (*Wicker Dynasty*, *Harrowing of Amicus*, *Perseus Gotterdammerung*, *White Dwarf Super Shotgun*, *Big Rippers*), procedural Carpenter Brut–inspired darksynth soundtrack & WAV exporter, 12 animated pixel-art monsters + 5 M3 morph forms, and 2D arcade pixel-physics FX.

See the consolidated [GDD](../design/GDD.md). New interpretations should cite source manuscripts or a specific physical approximation. Preserve the two originals without silent revision.
