# Blighted Galaxy

A recovery project for the lost Rust-based Blighted Galaxy game, preserving its original fiction and design documents alongside a new playable prototype.

The earlier local engine was lost in 2026. This code is a clean-room reconstruction. The surviving 94 pages of source material, approximately 34,000 whitespace-delimited words, are archived as text transcriptions in [recovery/](recovery/README.md).

## Arcade Pixel Physics, Darksynth OST, 12 Pixel-Art Monsters & 5 Canon Campaigns

The playable `blighted-galaxy` executable now features a full **2D arcade pixel-physics layer**, a **procedural Carpenter Brut–inspired darksynth soundtrack & live EQ engine**, **12 animated nearest-neighbor pixel-art monsters & hero craft** (plus 5 animated M3 boxing morph forms), and **5 playable 6-chapter story campaigns** adapted from the author's *Blighted Galaxy* canon:

- **5 Playable Campaigns (`F1` or `--campaign <slug>`):**
  - `wicker-dynasty` — *The Wicker Dynasty* (Episodes XVII–XXII, default)
  - `harrowing-of-amicus` — *Harrowing of Amicus* (Episodes VIII–X)
  - `perseus-gotterdammerung` — *Perseus Gotterdammerung* (Episodes XI–XVI)
  - `white-dwarf-shotgun` — *White Dwarf Super Shotgun* (Episodes XX–XXI)
  - `big-rippers` — *Big Rippers: Phantom Horizon* (T+33.2 Gyr, Layers 0–5, adapted from *Big Rippers*)
- **12 Animated Pixel-Art Monsters & Interactive Bestiary (`F2` or `--demo-bestiary`):** Browse the full animated roster (*Blight Swarm Avatar*, *Great Aunt Weena*, *Abomination Bomber*, *Officer Mike Thing*, *Jenkins Swarm Drone*, *Sauronoid Dragon*, *Gozer Web Array*, *Titan Colossus*, *Great Library Archon*, *Big Ripper Leviathan*, *Drummer Cruiser*, *Alfonso's Vishnu*) and press **`Enter`** to test-fight any monster immediately.
- **Procedural Darksynth Soundtrack & SFX (`F7` mute, `F8` cycle track, `[` / `]` volume):** Pure-Rust 44.1 kHz stereo DSP (PolyBLEP supersaw bass, sidechained 80s kick, gated snare, gothic organ/brass, vibrato lead, retro-wave arp, 15 arcade SFX, live 16-band spectrum HUD) with 5 original tracks (*Run, Timmy, Run!*, *Chamber of Guf*, *Blighted Horizon*, *Kamehameha Funk*, *Planck Overdrive*). Live Windows audio streams via `winmm`; headless/CI runs fall back cleanly with zero external audio library dependencies.
- **2D Arcade Pixel Physics & Abilities:** GPU-batched gravitational & velocity-inherited pixel debris (`3,600` particle pool), hit-stop micro-freeze, directional screen shake, stepped shockwaves, floating damage/combo numbers, animated pixel black hole & cracking white dwarf, **`Shift`** Magneto-Overdrive Boost, and **`F`** Hawking EMP Counter-Pulse.

~~~sh
cargo run --release -- --campaign big-rippers
cargo run --release -- --campaign white-dwarf-shotgun --demo-mission 9 --snapshot-overworld bg-shotgun.png
cargo run --release -- --demo-campaigns --snapshot-overworld bg-campaigns.png
cargo run --release -- --demo-bestiary --snapshot-overworld bg-bestiary.png
cargo run --release -- --export-ost ./ost_wavs
~~~

See the full design and provenance report in [Arcade Pixel Physics, Darksynth OST, Monsters & Campaigns](workpapers/strategy/ARCADE_SYNTH_MONSTERS_CAMPAIGNS.md).

## BG-PHY-28: Procedural Neutron-Star & Electron-Star Collisions and Black Holes Eating Stars

A new 3D thermal-degenerate SPH hydrodynamics & relativistic astrophysics laboratory animates **colliding neutron stars**, **colliding electron-degenerate white dwarfs**, and **spinning Kerr black holes devouring stars** — available both standalone (`compact_merger_lab`) and directly inside `blighted-galaxy` via **`F3`** / **`[F3] MERGERS (6)`**:

- **6 Procedural SI Scenarios (`1`–`6` or `--scenario <slug>`):**
  1. `bns-merger` — *Binary Neutron Star Collision* (`1.40 + 1.35 M_sun` SLy4 TOV stars, 2.5PN GW inspiral, kHz LIGO chirp `h_+(t)` at 40 Mpc, shock-heated kilonova tails)
  2. `wd-shotgun` — *Electron-Star Super Shotgun* (`0.95 + 0.85 M_sun` C/O white dwarfs, Chandrasekhar Fermi EOS, Type Ia thermonuclear detonation)
  3. `wd-spiral` — *Electron-Star Binary Merger* (`0.85 + 0.52 M_sun` Roche-lobe overflow & hot accretion belt)
  4. `bh-eats-wd` — *Kerr Black Hole Eating Electron Star* (`1,000 M_sun`, `a* = 0.85` Kerr IMBH shredding a `0.65 M_sun` white dwarf into a precessing, self-intersecting accretion disc with polar jets)
  5. `bh-eats-ns` — *Kerr Black Hole Eating Neutron Star* (`4.2 M_sun`, `a* = 0.95` Foucart prograde-ISCO tidal rip, active horizon feeding & GRB polar jet)
  6. `bh-eats-star` — *Supermassive Black Hole Eating Sun Star* (`10^5 M_sun`, `a* = 0.75` SMBH spaghettifying a `1.0 M_sun` Lane–Emden star into a super-Eddington accretion vortex)
- **Controls:** `1`–`6` switch scenario, `Space` pause, `Q`/`E` sim speed, `WASD`/arrows/mouse-drag 3D orbit camera, `Z`/`X`/wheel zoom, `C` auto-orbit, `V` cycle visualization palette (*Thermal Blackbody*, *Log Density*, *Doppler Velocity*, *Star Mixing*), `G` toggle exact M4 O(N²) vs 3D Barnes–Hut octree self-gravity, `H` clean cinematic HUD toggle, `F7`/`F8` darksynth soundtrack, `R` reset, `Tab` return to galaxy (when embedded in `blighted-galaxy`).

~~~sh
cargo run --release --bin compact_merger_lab
cargo run --release --bin compact_merger_lab -- --scenario bh-eats-wd --particles 768
cargo run --release --bin compact_merger_lab -- --scenario bns-merger --render-anim ./frames --frames 24 --steps-per-frame 24 --no-audio
cargo run --release --bin compact_merger_bench -- --csv data/bg-phy28/compact-mergers.csv --tov-csv data/bg-phy28/tov-sly4.csv
cargo run --release --bin blighted-galaxy -- --demo-merger bh-eats-star
~~~

See [BG-PHY-28 physics workpaper](workpapers/physics/COMPACT_MERGERS_AND_TDE.md) for TOV/Hinderer Love-number validation, Monaghan–Balsara shock heating, Kerr–Paczyński–Wiita TDE dynamics, and committed CSV benchmarks.

## BG-PHY-29: Multi-Threaded Dynamic Lighting, Wave Fronts, Spacetime Ripples & SPH Parallelism

Both `compact_merger_lab` and `blighted-galaxy` (all Combat modes `1`/`2`/`4–7` plus embedded `F3` Mergers) now run a deterministic, zero-external-dependency multi-threaded lighting, wave-front, spacetime-ripple, and particle engine backed by a persistent scoped worker pool (`src/worker_pool.rs`, `src/wave_field.rs`, `src/threaded_fx.rs`):

- **2D Isotropic Wave-Front PDE (`WaveFrontGrid`):** 9-point Patra–Karttunen isotropic Laplacian with CFL sub-stepping, Mur 1st-order absorbing walls, and diffusing RGB chromatic channels driven by merger bounces, Type Ia ignition, black-hole horizon feeding, relativistic projectile wakes, Hawking EMPs, and M3 boxing impacts.
- **Dynamic Multi-Light Volumetric Scattering & Wave Speculars (`ThreadedFxCore`):** Fast algebraic $(1 + d^2/r^2)^{-3/2}$ point lighting with Blinn–Phong specular glints off wave-front crests and up to `8,192` gravity/Kerr/wave-coupled lit particles with event-horizon swallowing & shadow masking.
- **Diffeomorphic Kerr Funnel & Retarded Quadrupolar GW Spacetime Ripples (`SpacetimeRippleField`):** Strictly non-folding monotone gravitational funnels + bounded Lense–Thirring azimuthal frame dragging + finite-speed retarded $m=2$ transverse-traceless $+/\times$ GW metric strain across a `52 × 30` warped geodesic lattice.
- **Fused Parallel 3D SPH + Barnes–Hut (`compact_hydro.rs`) & Scaling Benchmark (`threaded_fx_bench`):** Persistent worker pool achieves `6.56 ms/frame` (`2.66x` overall / `3.66x` lighting speedup) on `224×128 / 24L / 6,144P` and `19.37 ms/step` (`3.80x` speedup at `T=8`) on `N = 1,024` 3D BNS SPH + Barnes–Hut with 100% bitwise determinism across all thread counts.
- **Live Controls:** **`L`** cycles dynamic lighting (`FULL` / `SUBTLE` / `OFF`), **`O`** toggles the warped spacetime geodesic lattice & GW caustics, and **`P`** injects an interactive shock-wave ring & lit spark burst.

~~~sh
cargo run --release --bin threaded_fx_bench -- --csv data/bg-phy29/threaded-fx-scaling.csv
~~~

See [BG-PHY-29 workpaper](workpapers/physics/THREADED_LIGHTING_WAVES_SPACETIME.md) and [committed scaling benchmark CSV](data/bg-phy29/threaded-fx-scaling.csv).

## Strategic campaign (BG-STR-06) & M3 Contact Boxing

The galactic map and SI physics encounters now share a deterministic strategic campaign with **Episodes XVII–XXII** progression, a **causal Patricia Trie world simulation**, **Great Aunt Weena's autonomous industrial/Guf planner**, **Convoy Escort** & **0.76c Halo Strike** tactical encounters, **Save Schema v3** (with clean v2 migration), and **M3 Transhuman Close-Contact Boxing & Morphogenesis**.

**Controls:** click a named system; `I` builds industry, `K` fabricates a kugelblitz, `Y` launches a strategic Halo strike packet, `V` recruits for Weena, `U` builds a Guf relay, `Shift+P` aims the Guf relays at the selected system (with finite light-speed command and slew delays), `P` fires the aligned Guf array, `J` issues a Blight attack order, `N` toggles autonomous Blight expansion, `Shift+N` toggles Great Aunt Weena's autonomous industrial/Guf planner, `M` sets a two-step resource convoy route between Drummer systems, `Shift+M` broadcasts a light-speed memetic record into the Patricia Trie from your current star system, `T` shows/hides strategic rings, `F5` saves the campaign (schema v3) and `F9` restores v2/v3 slots. Use `Space` to run the historical clock. `1` opens the SI RKM interception, `2` opens the white-dwarf tidal encounter, `4` opens Guf-defense relay interception, `5` opens Convoy Escort against bandit raiders, `6` opens a `0.76c` tactical Halo Strike, and `7` enters **M3 Close-Contact Boxing** (also reachable via `7` mid-intercept once velocity-matched within `80 Mm` and `0.015c`). Inside boxing mode, `1–5` switch bio-nanoborg morphologies (`Streamlined`, `AegisGuard`, `StrikerLimb`, `SwarmErode`, `SingularityCore`), `WASD` maneuvers, `Space` launches continuous-swept strikes, `F` fires a memetic disruption pulse, and `Tab` debriefs and logs a signed contact record into the Patricia Trie. See [BG-STR-06 & M3 workpaper](workpapers/strategy/EPISODES_TRIE_AND_BOXING.md).

**System-specific missions:** The destination's industry, defenses, and stored kugelblitz assets now determine RKM enemy shield strength, opponent fire cadence, engagement range, deployed escort fleet size (0–4), and available friendly shield support. White-dwarf interdiction selects a stellar-remnant mass and dwarf conditions from the same system. During a campaign tidal mission, `A` and `D` spend limited radial tug burns toward/away from the black hole; a 300-second objective deadline gives that mission a defeat state. Each scored campaign encounter triggers a 250-galactic-year rearm period at its system. A map-side briefing displays the target's current battle conditions. `R` restarts the active mission with its original launch configuration. In fleet combat, `4` selects standard 2 kg RKM rounds, `5` selects the 6 kg siege driver, and `6` selects a three-round fan pattern; magazine units and weapon unlocks come from friendly Drummer industry.

**Convoys and Guf counterfire:** two Drummer-controlled worlds can transfer 60 material and 40 energy using a sublight convoy, with an additional 25 energy spent on propulsion at launch. Resources travel in escrow until arrival, and Blight-controlled systems can interdict passing convoys unless escorted (`5`). Weena's Guf array launches light-speed packets from each charged relay. A player already stationed at a targeted Drummer system can choose mission `4` to fight the enemy's beam-designator squadron; a victory consumes local industrial stores to establish a finite-energy interception screen. The screen absorbs incoming Guf damage in the strategic simulation. No mission or weapon reproduces speculative kugelblitz engineering as physical hardware.

**Persistent campaigns and finite Guf beams:** Save files (schema v3, migrating valid v2 saves automatically) include the ship's proper-time navigation, the historical clock, industrial resources and ownership, in-flight convoys (with escort state), queued attacks, firing azimuths, relay slew commands, Episode XVII–XXII progression, Weena autonomy, and the full causal Patricia Trie state. Use F5/F9 on the overworld to write or restore the default blighted-galaxy-save.json, or start the executable with --save-file campaign.json. The previous valid slot is kept at .json.bak. The versioned JSON parser checks the star-map fingerprint, canonical trie roots, record signatures, policy weights, and causal/resource bounds before loading. Guf mounts require explicit aiming with Shift+P; individual beam directions remain locked during the subsequent light-speed flight, and a target can evade a misdirected ray. Target radii, steering rates and beam widths are adjustable game rules. See [BG-STR-05 engineering and save protocol](workpapers/strategy/CAMPAIGN_PERSISTENCE_AND_GUF_GEOMETRY.md).

The real executable supports offline mission visual regression, without allowing a QA preview to award campaign resources:

~~~sh
cargo run --release -- --save-file campaign.json
cargo run --release -- --demo-mission 9 --snapshot-overworld bg-mission-fleet.png
cargo run --release -- --demo-mission 6 --demo-tidal --snapshot-overworld bg-mission-tidal.png
cargo run --release -- --demo-mission 5 --demo-guf-defense --snapshot-overworld bg-mission-guf-defense.png
cargo run --release -- --demo-mission 3 --demo-convoy-escort --snapshot-overworld bg-mission-escort.png
cargo run --release -- --demo-mission 6 --demo-halo-strike --snapshot-overworld bg-mission-halo.png
cargo run --release -- --demo-boxing --snapshot-overworld bg-m3-boxing.png
~~~

GitHub Actions captures these mission scenes alongside the normal galaxy and Orion screenshots, and packages a Windows binary in the same workflow. The previews select their scene from the current scenario state and deliberately leave strategic rewards disconnected.

Battles affect local shields, hostile control, and industry. The infrared-black Blight texture responds to ownership changes, with small reclaimed or defended enclaves around industrial sites, while the original 0.10c Orion envelope remains an absolute boundary. Strategic resource units and kugelblitz engineering are speculative game rules. See [strategic campaign design and test contracts](workpapers/strategy/STRATEGIC_CAMPAIGN.md).

## Playable galactic overworld (procedurally rendered)

The game opens on a **procedural Milky Way navigation atlas**. Its starfield, luminous spiral arms, dust, barred Galactic Center, infrared-darkened Jenkins Swarm, red occupied-star speckles and narrow expansion tendrils are generated from fixed numeric seeds in Macroquad. The image is rendered at runtime from world coordinates, with no baked NASA map, screenshot texture or copyrighted game assets.

The radial navigation stencils match the astronomical chart in the design reference. **Galactic longitude** is measured from the north/up axis clockwise in 30-degree sectors, with 15,000-light-year rings around the Galactic Center. A separate **Orion front** stencil has 15-degree sectors and 2,000-light-year radial bands. The maximal causal front advances at 0.10c and reaches **exactly 10,000 light-years after 100,000 years**; sector-specific Jenkins tendrils stop inside that radius as post-human resistance delays replication by thousands of years. Substantial portions of the galaxy remain visibly unoccupied.

The campaign timeline represents a parameterized *100,000 years since the Orion outbreak* scenario. The recovered [macro-history](workpapers/lore/macro-history.txt) describes a longer and partly undated human/post-human chronology; no historical episode dates are silently asserted. Schematic navigable sites include Amicus, Olympus, the Great Library, the Outer Arm exodus, Bel-Air, the Nebular Wastes, the Perseus front and the Canis Major departure. Each derives its name and narrative role from the source manuscripts. Their approximate map coordinates are gameplay staging, not recovered canon.

~~~sh
cargo run --release
# Previous direct-to-intercept startup:
cargo run --release -- --encounter
~~~

**Overworld controls:** left-click a site or sector to plot a route; **Enter** commits a 0.76c relativistic leg. The navigation clock tracks galactic-frame and ship proper years separately. **Space** pause, **Q/E** adjust years per second, **,/.** skip ±1,000 years, **Home/End** jump to 0/100,000 years. **WASD/arrows** or right-mouse drag pan; wheel or **Z/X** zoom; **F** focus on the Orion wavefront, **C** Galactic Center, **O** Orion; **G** Galactic Center grid, **L** local radial stencil, **B** occultation overlay, **H** help. **1** enters the existing relativistic intercept, **2** the tidal encounter, and **3/Tab** returns to the overworld. **Esc** quits.

See the [technical and art-direction workpaper](workpapers/overworld/PROCEDURAL_ORION_NAV.md) for deterministic generation, sector math, travel timing and source/canon distinctions.

## Main game: SI-driven encounter bridge

The encounter bridge contains a physically scaled **relativistic intercept** and an opt-in **white-dwarf tidal encounter**. These scenes are accessible from the galactic overworld with keys **1/2**, or can be launched directly with `--encounter`. The original game remains preserved as an opt-in legacy binary.

~~~sh
cargo run --release
cargo run --release --bin arcade_legacy
~~~

SI game controls: **1** relativistic intercept, **2** white-dwarf tidal encounter, **mouse** aim, **M** toggle keyboard aim, **A/D** rotate with keyboard aim, **W/S** thrust, **Space** release 2 kg kinetic projectiles, **Q/E** reduce/increase simulation time rate, **Z/X** zoom, **R** restart, **Esc** quit.

The player and enemy craft move with SI coordinate positions in metres and special-relativistic momentum-to-velocity conversion. Every shot transforms a 0.72c muzzle velocity out of the firing craft's rest frame, carries a computable kinetic energy in joules and uses swept continuous collision. Defensive envelopes and energy coupling remain **fictional game mechanics**. The second encounter calculates a white dwarf's tidal-acceleration/self-gravity ratio near a 10-solar-mass black hole. When the ratio passes one, deterministic debris tracers inherit the white dwarf's mass and momentum. The breakup and debris are an explicitly identified proxy in place of full stellar hydrodynamics.

See [SI gameplay workpaper](workpapers/physics/SI_GAMEPLAY_BRIDGE.md) and [physics research](workpapers/physics/SI_PHYSICS.md).

## Legacy arcade sandbox

The original 2026 clean-room normalized-physics sandbox remains available:

~~~sh
cargo run --release --bin arcade_legacy
~~~

The legacy scene contains a gravitationally active star, a black hole, a white dwarf, a neutron star, a nanite swarm and a dueling post-human opponent. It uses GPU-backed 2D drawing via macroquad.

Controls: W/S thrust, A/D rotate, Space fire, E contact strike, B release a short-lived Hawking payload, G scatter a swarm, mouse wheel zoom, R restart, Escape exit.

For a Windows build without installing Rust, open the latest successful [GitHub Actions workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/ci.yml) and download the artifact named blighted-galaxy-windows-x64. Unzip it and run blighted-galaxy.exe for the new SI encounter game, or arcade_legacy.exe for the original normalized sandbox. The artifact is generated by the Windows release job and retained for 30 days.

## Canon and game design

- [Game Design Document](design/GDD.md): narrative/technical product spec and milestones.
- [Stories](stories/README.md): four historical fiction manuscripts, with recovered texts retained.
- [Workpapers](workpapers/README.md): game-design treatment, macro-history and calibrated physics workpaper.

## Calibrated physics lab

For a genuine SI-unit orbital demo, run:

~~~sh
cargo run --release --bin si_orbits
~~~

The laboratory has a Sun/Earth regression binary, a white-dwarf flyby and an eight-solar-mass black-hole binary. Time controls and diagnostics are shown on screen. Body markers are visually exaggerated, while trajectories are evolved in metres, seconds and kilograms by the separate SI reference module.

~~~sh
cargo run --release --bin physics_bench
cargo test --all-targets
~~~

The benchmark prints reference values for Hawking radiation, a near-light-speed 2 kg kinetic projectile, time dilation and orbital energy conservation. See [SI Physics Workpaper](workpapers/physics/SI_PHYSICS.md) for approximations and scope.

## Strong-field geodesics, causal observations and self-gravitating debris

The BG-PHY-04 physics milestone adds a **Schwarzschild geodesic simulator** for test particles orbiting nonspinning black holes, a recorded causal worldline solver for delayed observations, and a symmetric pair-force 2D SPH-like debris simulation with central-body recoil.

~~~sh
cargo run --release --bin strongfield_lab
cargo run --release --bin strongfield_bench
~~~

The graphical lab has four modes: stable circular orbit, precessing eccentric orbit, radial infall toward a Schwarzschild coordinate-chart cutoff, and self-gravitating white-dwarf disruption. Switch between them with 1–4; Space pauses, Q/E changes simulation speed, mouse wheel or Z/X zooms, and R resets. It displays proper/coordinate time, geodesic energy residual, and fluid mass/momentum diagnostics.

The **default combat executable** now obtains observed positions from bounded recorded histories. It withholds targeted AI fire until causal data is available, rather than extrapolating nonexistent observations.

Scientific limitations: Schwarzschild geometry describes a nonrotating isolated central mass with negligible test-particle backreaction. The 2D isothermal fluid is a toy proxy for degenerate white-dwarf matter and does not model nuclear reactions or radiation. See [BG-PHY-04 workpaper](workpapers/physics/STRONG_FIELD_CAUSAL_SPH.md) for the equations, assumptions, and acceptance tests.

## Kerr photons and 3D stellar fluid (BG-PHY-05)

The next standalone lab implements **equatorial Kerr null photon trajectories**, spin-dependent frame dragging, a **3D polytropic SPH-like fluid** after the white-dwarf's tidal breakup, and GPU-backed batched particle sprites.

~~~sh
cargo run --release --bin kerr_sph3_lab
cargo run --release --bin kerr_sph3_bench
~~~

Controls: **1** Schwarzschild photon rays, **2** spinning Kerr (+0.85), **3** reversed spin (-0.85), **4** 3D stellar debris. Q/E changes time rate; Z/X or wheel zooms, A/D rotates the debris projection, R resets.

The benchmark reports Kerr orbital reference values, radial constraint residuals, 3D fluid energy and momentum drift, and a 10,000-particle batch test. The GPU renders indexed triangles; SPH and mesh assembly still run on the CPU. The physically grounded modules remain separate from the fictional energy shields, near-horizon weapons and other source-world engineering.

Detailed assumptions: [BG-PHY-05 physics workpaper](workpapers/physics/KERR_PHOTON_SPH3.md).

## Non-equatorial Kerr photon camera and cold white dwarfs (BG-PHY-06)

The new Kerr camera integrates past-directed null trajectories with the Carter separation constant from a local zero-angular-momentum observer. It resolves black-hole silhouettes, curved photon paths, synthetic background stars, and a thin accretion disc at arbitrary viewing inclination.

The new white-dwarf module solves Newtonian hydrostatic structure with the fully relativistic zero-temperature electron equation of state. A 0.65-solar-mass carbon–oxygen reference star has a calculated radius around 8,402 km. Its radial density profile can seed a 3D SPH model using the same cold electron pressure.

~~~sh
cargo run --release --bin kerr_camera_lab
cargo run --release --bin white_dwarf_lab
cargo run --release --bin kerr_camera_bench -- --output kerr-camera.png
cargo run --release --bin white_dwarf_bench -- --output wd-mass-radius.csv
~~~

The camera lab uses keys 1–4 to select spin (0, +0.45, +0.85, -0.85), Up/Down for inclination and Z/X for field of view. The stellar lab uses keys 1–3 for mass, Space to pause, Q/E for time rate and A/D to rotate the 3D projection.

The curved Kerr rays and hydrostatic white-dwarf profiles use calibrated equations. Synthetic disc colors, idealized 3D particle sampling, isothermal assumptions in older scenes and fictional spacecraft hardware remain distinguishable from physical predictions.

Full derivations and test scope: [BG-PHY-06 workpaper](workpapers/physics/KERR_CAMERA_WHITE_DWARF.md).

## Curved Kerr optical acquisition and white-dwarf relaxation (BG-PHY-07)

A new **moving-target optical laboratory** sends past-directed Kerr photon rays through the recorded worldline of a posthuman combatant on a circular test-body orbit. It computes the emission time and the source position that an observer receives after the curved photon flight. The source's simulated present position is displayed separately.

~~~sh
cargo run --release --bin kerr_optical_lab
cargo run --release --bin optical_relax_bench
~~~

Kerr optical lab controls: **1/2/3** choose black-hole spin (0, +0.75, -0.75), **F** toggles automatic optical acquisition, **A/D** steer the manual ray, **Q/E** change time rate, and **Z/X** or mouse wheel zoom. The sensor traces **incoming** photons and targets the recorded causal past. It does not simulate an outgoing laser or full 3D moving-object intersection.

The white-dwarf lab also supports **H** to reinitialize a hydrostatic star and apply 15 simulated seconds of isolated damped SPH relaxation before entering the black-hole encounter. The new diagnostics track force reduction and density mismatch. Resolution tests reveal that the relaxed low-particle-count star contracts excessively, despite large reductions in force residual. Treat the relaxed star as a numerical experiment until the mass–radius convergence gate passes.

More details and measurements: [BG-PHY-07 workpaper](workpapers/physics/KERR_CAUSAL_RELAX.md).

## BG-PHY-08: orbiting Kerr observers and adaptive white-dwarf SPH

The new **moving-observer Kerr lab** carries an equatorial camera along a circular timelike Kerr orbit, computes its speed relative to the local zero-angular-momentum frame, applies photon aberration, and solves light-cone intersections with a **recorded, potentially noncircular source history**. Its target envelope uses a local metric-based estimate of the emitter's rest space.

~~~sh
cargo run --release --bin kerr_moving_lab
cargo run --release --bin phy08_bench -- --csv bg-phy08-adaptive.csv
~~~

Moving-observer controls: **1–3** black-hole spin, **W** switching between a ZAMO and an orbiting observer, **F** automatic photon acquisition, **A/D** manual ray direction, **Q/E** clock rate, **Z/X** zoom.

The white-dwarf lab adds **J** for isolated damping using an adaptive smoothing-length and grad-h-corrected SPH pressure force; **H** retains the original fixed-h comparison. Following relaxation, each mode uses the corresponding force method for live evolution. The new solver increases stellar radius at the measured particle counts. A 64-particle undamped hold still expands by over 12% in three dynamical times, leaving [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) open.

Read the complete [BG-PHY-08 physics workpaper](workpapers/physics/ADAPTIVE_SPH_MOVING_OBSERVER.md) for equations, CI data, convergence targets and the metric-worldtube approximation.

## BG-PHY-09: matched variable gravity and shell-balanced white dwarfs

The latest research mode includes a density-dependent **Plummer gravitational softening** with the corresponding grad-h energy correction, plus a deterministic radial-shell-balanced particle initializer inspired by stellar-SPH initial-condition methods. The code preserves each previous model for measurement.

~~~sh
cargo run --release --bin phy09_bench -- --csv bg-phy09-comparison.csv
cargo run --release --bin white_dwarf_lab
~~~

The white-dwarf lab controls now include **H** for the old fixed-h solver, **J** for adaptive hydrodynamic smoothing with fixed gravitational softening, and **K** for the new shell-balanced seed with variationally differentiated adaptive Plummer gravity. Each mode uses the corresponding gravitational model for subsequent dynamics. The new bench compares radius, density-profile error, force residual and an undamped hold.

The short-time stellar radius is closer to the independent hydrostatic reference in some low-resolution cases. The **long undamped hold still exhibits large expansion**, and at N=512 the earlier solver has a slightly smaller radius bias. [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains open.

See the [BG-PHY-09 workpaper](workpapers/physics/GRAD_H_GRAVITY_SHELL_SEED.md) for the matched energy/potential equations, baseline comparisons and convergence limits.

## BG-PHY-10: Poisson-matched M4 gravity and nearly cubic white-dwarf shells

The new gravity model derives its softened potential from **Poisson's equation for the same cubic-spline density kernel** used by the SPH solver. It becomes exactly Newtonian beyond 2h and includes a density-adaptive gravitational grad-h term, with the matching energy diagnostic. A new hydrostatic particle initializer chooses radial shell widths comparable to their angular tile widths.

~~~sh
cargo run --release --bin phy10_bench -- --csv bg-phy10-comparison.csv
cargo run --release --bin white_dwarf_lab
~~~

The stellar lab's **L** key selects nearly cubic shells with Poisson-matched M4 gravity. Earlier H/J/K modes remain available. The headless benchmark compares initializations and gravity models from 64 to 1,024 particles, and tests selected configurations over three dynamical times without damping.

At 1,024 particles, the 0.65-solar-mass M4 star has a radius of 7,999 km versus the 8,402 km hydrostatic reference and a density log-RMS error of 0.1667. This short run lasts only 0.6 s, approximately 0.23 stellar dynamical times. The 128- and 256-particle undamped stars still contract more than 10%; **Issue #8 remains open** until stable long-duration equilibrium is demonstrated.

See the [BG-PHY-10 physics workpaper](workpapers/physics/M4_GRAVITY_CUBIC_SHELLS.md) for the exact kernel potential and force formulas, source references, numerical tables and acceptance gates.

## BG-PHY-11: White-dwarf radial profile and undamped stability

A deterministic **SPH spatial cell neighbor index** now skips known-zero cubic-spline density and grad-h interactions while preserving the prior physical equations. Neighbor candidates are sorted into stable particle-index order and the radius is updated as smoothing lengths evolve. Long-range gravity remains all-pairs in this milestone.

The new radial mass-profile evaluator reports R50, R90, R95, R99, maximum radius, and RMS deviation from the independently integrated hydrostatic mass CDF. The headless benchmark tracks these throughout a multi-dynamical-time undamped hold.

~~~sh
cargo run --release --bin phy11_bench -- --n 128 --relax-steps 150 --hold-steps 262 --csv bg-phy11-quick.csv
cargo run --release --bin phy11_bench -- --n 1024 --relax-steps 300 --hold-steps 788 --csv bg-phy11-highres.csv
~~~

A separate [BG-PHY-11 high-resolution GitHub Actions workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy11.yml) produces a 1,024-particle numerical artifact. Its physical acceptance verdict is recorded independently of software build success. The star continues to require a 5%-radius and 5%-undamped-stability pass before it can anchor calibrated stellar destruction mechanics.

Full methods: [BG-PHY-11 physics workpaper](workpapers/physics/NEIGHBOR_MASS_PROFILE_HOLD.md). Convergence tracker: [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8).

## BG-PHY-12: Pressure/gravity balance and tapered relaxation

The cold white-dwarf research engine now calculates **outward pressure and inward self-gravity separately** in enclosed-mass shells. Its diagnostics show the local hydrostatic gravity reference, radial and tangential residual acceleration, an SPH force-virial ratio, and the stellar mass-radius profile throughout undamped evolution.

Two relaxation schedules can be compared with identical particle seeds and physical time: the previous constant velocity damping and a new strong-to-weak geometric taper that turns damping off near the end of the preparation stage.

~~~sh
cargo run --release --bin phy12_bench -- --n 128 --relax-steps 300 --hold-steps 262 --csv bg-phy12-timeseries.csv --shell-csv bg-phy12-shells.csv
~~~

A dedicated [BG-PHY-12 GitHub Actions workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy12.yml) tests the 512-particle reference over 6 seconds of relaxation and 7.88 seconds of undamped evolution for both schedules. The resulting CSV files keep numerical conservation checks and the physical hydrostatic-equilibrium verdict separate.

See the [BG-PHY-12 workpaper](workpapers/physics/RADIAL_FORCE_RELAX_SCHEDULE.md) and open [stellar-equilibrium Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8).

## BG-PHY-13: smoothing-length and stellar resolution experiment

The white-dwarf physics laboratory now has a separate benchmark that varies the SPH smoothing parameter **eta**, while preserving the same cold-electron equation of state, M4 Poisson-matched gravitational potential, shell-balanced particle seed, damping duration and undamped hold. It evaluates actual kernel-support neighbor counts, local SPH gravity against the independent hydrostatic field, radial density errors and conservation.

~~~sh
cargo run --release --bin phy13_bench -- --n 256 --etas 0.85,1.05,1.20,1.45 --relax-steps 300 --hold-steps 788 --csv bg-phy13.csv --shell-csv bg-phy13-shells.csv
~~~

The [BG-PHY-13 GitHub Actions workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy13.yml) performs matched-duration tests at N=256, 512 and 1,024, followed by approximately three stellar dynamical times without damping. Results and physical acceptance flags are exported per resolution. A smaller N=64 smoke test is included in ordinary CI.

**Measured outcome:** N=256–1024 all completed their three-dynamical-time holds and all tested eta settings failed at least one stellar equilibrium gate. At N1024, eta=0.85 gives a post-damping radius 8.78% below hydrostatic and a 5.77% maximum outer-radius excursion, despite 4.07% RMS error against the independent gravity field. The playable stellar modes therefore retain the previous constant-damping baseline. Complete methodology, data tables and source references are in the [BG-PHY-13 workpaper](workpapers/physics/ETA_HYDROSTATIC_SWEEP.md), with [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) tracking unresolved stellar equilibrium.

## BG-PHY-14: Growing SPH neighbor counts and exact density-closure audits

The latest white-dwarf experiment compares **fixed** smoothing eta with the consistency-motivated scale eta(N) proportional to N^(1/6), growing the physical kernel-neighbor count roughly as N^(1/2). Each resolution retains the independent zero-temperature electron EOS, M4 Poisson-matched self-gravity and 3-dynamical-time undamped stability gates.

The new safeguarded Newton–bisection solver checks the implicit density/smoothing equation `rho(h) h^3 = eta^3 m`. The original underrelaxed solver remains the default. An opt-in Newton-dynamics mode allows numerical comparisons, while the high-resolution runs audit the exact roots on frozen particle configurations to separate closure errors from stellar equilibrium errors.

~~~sh
cargo run --release --bin phy14_bench -- --n 512 --seeds 0,17 --relax-steps 300 --hold-steps 788 --csv bg-phy14-n512.csv
cargo run --release --bin phy14_bench -- --n 32 --seeds 0 --root-dynamics --relax-steps 4 --hold-steps 8
~~~

The [BG-PHY-14 convergence workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy14.yml) covers N=256, 512 and 1,024, with two independent shell-wise angular layouts at the smaller resolutions. It records physical neighbor counts, implicit h/rho residuals, effect on force vectors, radial mass profiles and undamped motion.

Read the [BG-PHY-14 technical workpaper](workpapers/physics/NEIGHBOR_GROWTH_HROOT.md). [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains the source of truth for physical white-dwarf equilibrium acceptance.

## BG-PHY-15: Frozen hydrostatic force decomposition

A separate snapshot audit compares numerical SPH pressure and gravity vectors with the independent 1D hydrostatic field, before and after damping. It measures radial support bias, tangential disorder forces, and mass-quantile shell errors without advancing particles during measurement.

The sampler's last particle starts at enclosed-mass fraction `1-1/N`, producing a predictable initial radius shortfall against the continuum surface. BG-PHY-15 reports that finite-sampling offset separately from the **dynamical contraction relative to the initial particle configuration**.

~~~sh
cargo run --release --bin phy15_bench -- --n 256 --seeds 0,17 --relax-steps 300 --csv bg-phy15-n256.csv --shell-csv bg-phy15-n256-shells.csv
~~~

The [BG-PHY-15 matrix workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy15.yml) covers N256, N512, and N1024. See the [BG-PHY-15 workpaper](workpapers/physics/FROZEN_FORCE_AUDIT.md). This diagnostic leaves the existing white-dwarf stability and radius acceptance gates unchanged.

## BG-PHY-16: Poisson-matched Wendland C4 and angular-glass seed experiment

The new research runner compares original antipodal cubic-shell seeds with a deterministic tangential angular-glass relaxation, and the original M4 kernel with **normalized Wendland C4**. Its spherical Poisson potential and grad-h correction are derived from the same density kernel, leaving the cold-electron EOS and original playable defaults unchanged.

The glass initializer preserves each particle's radial mass quantile, antipodal partner, mass, bulk momentum and velocity. The factorial benchmark records pressure and gravity errors against the independent 1D hydrostatic star, eight mass-shell force budgets, realized support-neighbor counts and the initial sampling-radius offset. An opt-in N256 damping pilot measures whether the lower initial force errors change the subsequent collapse.

~~~sh
cargo run --release --bin phy16_bench -- --n 256 --seeds 0,17 --glass-sweeps 20 --csv bg-phy16-n256.csv --shell-csv bg-phy16-n256-shells.csv
cargo run --release --bin phy16_bench -- --n 256 --seeds 0 --relax-steps 300 --csv bg-phy16-dynamics.csv
~~~

The [BG-PHY-16 workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy16.yml) covers N256, N512, N1024 frozen comparisons and a matched N256 3-second dynamics pilot. See the [technical workpaper](workpapers/physics/WENDLAND_GLASS_SEEDS.md). [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains open until the independent stellar radius and undamped stability gates pass.

## BG-PHY-17: Realized-neighbor Wendland C4 consistency sweep

The follow-up to BG-PHY-16 calibrates the smoothing parameter `eta` against **measured 100, 150 and 200 neighbors** in the actual three-dimensional white-dwarf particle layout. The code uses exact h/rho roots while tuning eta, then compares exact-root and original underrelaxed pressure/gravity accelerations on the same frozen particle positions. Each kernel's discrete zeroth-order (`E0`) gradient error and first-moment (`E1`) trace are measured to separate angular particle disorder from surface pressure-gradient bias.

The matrix pairs N1024 seeds 0/17 and N2048 seed 0 with the original antipodal shell initializer and fixed-geometry angular glass. Both matched M4 and Wendland C4 are evaluated at realized neighbor counts, with a common cold-electron EOS, hydrostatic reference and Poisson-consistent gravity.

~~~sh
cargo run --release --bin phy17_bench -- --n 1024 --seeds 0,17 --targets 100,150,200 --calibration-steps 12 --glass-sweeps 20 --csv bg-phy17-n1024.csv --shell-csv bg-phy17-n1024-shells.csv
~~~

The calibrated N1024/N2048 frozen-force matrix passed and found that Wendland C4 glass improves markedly at 150–200 realized neighbors, while outer pressure-gradient support becomes weaker as the smoothing volume grows. A [separate full-duration BG-PHY-17 workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy17-hold.yml) tests 150- and 200-neighbor C4 against the M4 control using 3s damping followed by a 7.88s undamped hold.

See the [high-neighbor workpaper](workpapers/physics/HIGH_NEIGHBOR_C4_SWEEP.md), [frozen-sweep matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy17.yml), and [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) for unchanged physical acceptance criteria.

## BG-PHY-18: Hydrostatic pressure-gradient consistency at the free surface

The latest frozen-state experiment tests **linear-consistent SPH pressure gradients** against the independent one-dimensional white-dwarf hydrostatic field. It computes a three-dimensional Bonet–Lok first-moment matrix for each particle and measures the effect of inverting that matrix. A second reference-pressure oracle evaluates the same operators on pressure samples from the independent cold-electron profile, separating particle/kernel interpolation effects from density-estimation bias.

A new benchmark compares the current conservative M4 forces against diagnostic direct and corrected pressure gradients across shell and angular-glass seeds. Wendland C4 is tested at 100, 150, and 200 realized neighbors. No diagnostic force enters the integrator, preserving the existing gravity, EOS, and conservation behavior.

~~~sh
cargo run --release --bin phy18_bench -- --n 1024 --seeds 0,17 --targets 100,150,200 --csv bg-phy18-n1024.csv
~~~

See the [BG-PHY-18 workpaper](workpapers/physics/PRESSURE_GRADIENT_CONSISTENCY.md) and [experiment matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy18.yml). The physical radius and three-dynamical-time undamped gates remain tracked in [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8).

## BG-PHY-19: Quadratic reconstruction of white-dwarf pressure and enthalpy

BG-PHY-18 showed that a linear moment correction amplifies the sharply curved hydrostatic pressure profile near the stellar free surface. BG-PHY-19 tests **local weighted quadratic polynomial fits** with the same frozen particle positions and kernel support. The benchmark compares the simulated pressure and enthalpy fields against independent one-dimensional hydrostatic samples.

For a cold barotrope, the pressure acceleration is the negative gradient of specific enthalpy, `a_P = -grad(H)`. This offers a surface diagnostic with a better-conditioned scalar field than a broad pressure fit divided by low surface density. Each particle's polynomial normal matrix is preconditioned and checked for rank deficiencies. Both local linear and quadratic fits are evaluated on shell/angular-glass seeds with M4 and C4 kernels, including 100–200 realized neighbor populations.

~~~sh
cargo run --release --bin phy19_bench -- --n 1024 --seeds 0,17 --targets 100,150,200 --csv bg-phy19-n1024.csv
~~~

See the [BG-PHY-19 workpaper](workpapers/physics/QUADRATIC_ENTHALPY_SURFACE.md) and [matrix workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy19.yml). These corrections are frozen diagnostics, leaving the conservative dynamics and [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) unchanged.

## BG-PHY-20: Free-surface density and enthalpy reconstruction

The white-dwarf experiments now compare original SPH density with **Shepard normalization**, local affine and quadratic MLS density estimates, a surface-gated affine MLS blend based on missing kernel support, and a spherical enclosed-mass secant diagnostic. At frozen particle positions, each candidate is scored against the independent cold-electron hydrostatic density. The measured candidate enthalpy is also passed through the BG-PHY-19 quadratic-gradient audit using unchanged SPH volume weights, smoothing lengths, particle coordinates, and reference gravity.

~~~sh
cargo run --release --bin phy20_bench -- --n 1024 --seeds 0,17 --targets 100,150,200 --csv bg-phy20-n1024.csv
~~~

The [BG-PHY-20 workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy20.yml) covers N256, 1024, 2048 and a separate N256 snapshot after ordinary 3-second M4 damping. See the [methodology](workpapers/physics/FREE_SURFACE_DENSITY.md). All corrections are diagnostic and [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains responsible for physical radius, mass-profile, and undamped stability acceptance.

## BG-PHY-21: Conservative reproducing-kernel pressure pilot

The research branch now contains an **opt-in 3D first-order reproducing kernel** with independently tested analytic spatial-query gradients. It measures constant/linear field reproduction, truncated-support behavior and rotation covariance. The antisymmetrized pair pressure force uses the same baseline SPH volumes as its RK moments and optionally samples the BG-PHY-20 free-surface blended density for the cold-electron pressure.

A pressure-only small-particle integrator uses exactly compatible pair work to evolve an internal-energy reservoir, preserving linear momentum and kinetic-plus-stored internal energy to numerical precision. It separately measures noncentral-force angular-momentum drift and the discrepancy between evolved internal energy and the cold barotropic EOS. This pilot excludes gravity and retains the existing gameplay and stellar physics force paths unchanged.

~~~sh
cargo run --release --bin phy21_bench -- --n 32 --seed 17 --layout glass --eta 1.7 --steps 16 --dt 0.001 --csv bg-phy21-n32.csv
~~~

See the [BG-PHY-21 technical workpaper](workpapers/physics/CONSERVATIVE_RK_PILOT.md) and [N32/64/128 conservation matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy21.yml). [Issue #22](https://github.com/patrickdugan/Blighted-Galaxy/issues/22) tracks the required total variable-h, density/MLS and gravity derivatives and thermodynamic compatibility before a full [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) white-dwarf acceptance run.

## BG-PHY-22: Analytic variational force for the surface-gated density

The next pressure-only research solver differentiates the **complete cold-EOS internal energy** through the implicit SPH smoothing length, kernel weights, source volumes, local affine MLS coefficients, and partition-gated density blend. Its analytic reverse accumulation uses a small number of N² passes and is checked against BG-PHY-21B's independent full-coordinate finite-difference energy-gradient oracle.

An opt-in N16/24/32 comparison measures analytic/finite-difference force error, exact scalar energy agreement, total-force/torque invariance, and short reversible Hamiltonian evolution. N64 exercises the faster analytic force without the full-coordinate numerical oracle. This remains a gravity-free pressure pilot and leaves the shipped game physics and [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) hydrostatic stellar gate unchanged.

~~~sh
cargo run --release --bin phy22_bench -- --n 16 --seed 17 --layout shell --eta 1.7 --steps 3 --dt 0.002 --csv bg-phy22-n16.csv
~~~

See the [complete analytic derivation](workpapers/physics/ANALYTIC_SURFACE_VARIATION.md) and [BG-PHY-22 numerical workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy22.yml). The reproducing-kernel/thermodynamic research contract remains tracked in [Issue #22](https://github.com/patrickdugan/Blighted-Galaxy/issues/22).

## BG-PHY-23: Gravity-coupled cold-EOS surface Hamiltonian

The opt-in stellar research solver combines the validated BG-PHY-22 analytic pressure force with the original matched-Poisson M4/Wendland C4 self-gravity and its variable-h zeta/Omega terms. Both components derive from a single cold-electron internal plus gravitational potential energy. An independent full-coordinate finite-difference oracle tests the **combined** force, and the unmodified original-density path is a direct control.

A separate white-dwarf pilot compares matched M4/original and Wendland C4/surface-MLS at N128 and N256. Each uses 3.00s constant damping followed by at least 7.88s undamped Hamiltonian evolution and reports the established hydrostatic radius, mass-CDF, energy, momentum, and angular-momentum acceptance checks without changing the gameplay implementation.

~~~sh
cargo run --release --bin phy23_bench -- --n 24 --steps 4 --csv bg-phy23-n24.csv
cargo run --release --bin phy23_hold -- --n 256 --kernel c4 --density blend --eta 1.7 --relax-steps 300 --hold-steps 788 --dt 0.01 --csv bg-phy23-hold.csv --trace-csv bg-phy23-hold-trace.csv
~~~

See the [derivation and physical acceptance protocol](workpapers/physics/GRAVITY_COUPLED_HAMILTONIAN.md), [force-gradient numerical matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy23.yml) and [stellar hold workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy23-hold.yml). This is part of [Issue #25](https://github.com/patrickdugan/Blighted-Galaxy/issues/25); [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains the independent physical acceptance gate.

## BG-PHY-24: Why the white-dwarf equilibrium radius contracts

A radial homology benchmark now probes the **complete cold-electron plus Poisson-matched gravity Hamiltonian** at fixed star positions and after the original 3-second damped preparation. It rescales the particle cloud through `0.75 ≤ s ≤ 1.30`, computes independent cold internal and gravitational energies, verifies `dV/ds=-Σ(x_i-C)·F_i` against scalar finite differences, and searches for a bracketed positive-curvature energy minimum. A separate eight-shell virial decomposition measures outer pressure support, inward gravity, tangential force noise, kernel partition and h caps against the independent 1D hydrostatic reference.

Both the M4 and Wendland C4 kernels are compared with original and surface-gated MLS density at matched positions, with separate shell-orientation seeds. The post-damping experiment also crosses density choices at identical relaxed coordinates so geometry changes can be distinguished from direct density effects.

~~~sh
cargo run --release --bin phy24_bench -- --n 256 --seeds 0,17 --layout both --stage initial --kernel both --density both --csv bg-phy24-summary.csv --profile-csv bg-phy24-homology.csv --shell-csv bg-phy24-shells.csv
~~~

See the [radial homology derivation](workpapers/physics/RADIAL_HOMOLOGY_VIRIAL.md), [BG-PHY-24 experimental workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy24.yml) and [Issue #27](https://github.com/patrickdugan/Blighted-Galaxy/issues/27). The gameplay solver and the [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) independent stellar radius/stability criteria remain unchanged.

## BG-PHY-25: One-sided vacuum enthalpy at the SPH free surface

The white-dwarf research branch now evaluates an opt-in **geometry-derived free-boundary enthalpy reconstruction**. Each particle estimates its outward surface normal from the first moment of the truncated M4/Wendland C4 kernel, then estimates its distance to a locally planar vacuum boundary by inverting the kernel's normalized 3D half-space mass fraction. A weighted affine enthalpy fit can incorporate a virtual zero-enthalpy vacuum point and convert the resulting value back to density through the unchanged cold-electron EOS.

The new candidates are **frozen scalar-energy diagnostics**. Their outer-shell pressure and gravity are measured through independently re-solved central differences of the complete cold-EOS plus Poisson-matched gravitational potential, including the implicit smoothing length and all MLS/ghost positions. The existing SPH and BG-PHY-20 surface MLS fields are matched controls; none of the new fields is substituted into the playable dynamics.

~~~sh
cargo run --release --bin phy25_bench -- --n 256 --seeds 0,17 --layout glass --stage initial --kernel both --summary bg-phy25-summary.csv --shells-csv bg-phy25-shells.csv
~~~

See the [boundary-enthalpy derivation and acceptance gate](workpapers/physics/FREE_BOUNDARY_ENTHALPY_GHOST.md), [N64/128/256 screening matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy25.yml) and [Issue #29](https://github.com/patrickdugan/Blighted-Galaxy/issues/29). The original [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) stellar physical acceptance conditions remain unchanged.

## BG-PHY-26: Three-moment free-surface depth and volume-bias identification

BG-PHY-25 showed that spatially varying SPH volume errors break the uniform-bias invariance of `|Q|/S` and place the inferred vacuum boundary near interior particles. BG-PHY-26 jointly solves the zeroth, first, and second normal kernel moments `(M0, M1, M2)` under a local linear normal volume-bias model `V_est(z) = c(1 + beta z) V_true(z)` using exact piecewise Gauss-Legendre 1D quadratures of `I0..I3(a)` and exact Leibniz derivatives for both Cubic M4 and Wendland C4. Safeguarded root bracketing enforces `c > 0`, nonnegative reconstructed volume `1 + beta z > 0` across the occupied half-space, uniqueness, and Jacobian slope conditioning `|dF/da|`, falling back strictly to the original scalar density whenever the three-moment plane is unidentifiable.

On synthetic planar half-spaces, the three-moment inverse recovers known depths `a` across `0..2`, volume scales `c` across `0.5..1.5`, and normal slopes `beta` across `-0.4..0.4` to machine precision while reproducing the `|Q|/S` bias. On the 0.65-solar-mass white dwarf, it identifies 93.8% of N256 outermost-shell particles and increases inferred boundary depth by 1.8x-4.2x over `|Q|/S` (`0.222h` vs `0.120h` M4; `0.147h` vs `0.035h` C4), cutting last-shell static density log-RMS error in half relative to the BG-PHY-25 moment-ratio ghost. However, spherical cap curvature and steep degenerate radial density curvature keep the inferred planar depth ~59-62% below the continuum reference (`0.540h` M4, `0.385h` C4), failing the Stage-A geometry gate, and conservative Stage-B shell-energy perturbations show that an inter-shell-dependent `a_i` induces an inward variational ghost-spring coupling on the outermost shell. No candidate is promoted to Stage-C dynamics; the validated BG-PHY-23 Hamiltonian and playable solver remain unchanged.

~~~sh
cargo run --release --bin phy26_bench -- --n 256 --seeds 0,17 --layout glass --stage initial --kernel both --synthetic-csv bg-phy26-synthetic.csv --summary bg-phy26-summary.csv --shells-csv bg-phy26-shells.csv
~~~

See the [three-moment derivation, failure decomposition, and Stage-B tables](workpapers/physics/THREE_MOMENT_SURFACE_DEPTH.md), [BG-PHY-26 screening matrix](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy26.yml), [Issue #31](https://github.com/patrickdugan/Blighted-Galaxy/issues/31), and [Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8).

## BG-PHY-27: Radially graded-mass white-dwarf equilibrium

Instead of adding boundary ghost points, BG-PHY-27 tests **radially graded unequal-mass antipodal shell/angular-glass seeds** (`n_alpha(r) ~ rho(r)^(1-alpha)`, `alpha in [0, 1]`) under the unmodified conservative Price–Monaghan unequal-mass SPH pressure and Poisson-matched M4/Wendland C4 self-gravity Hamiltonian (`src/sph_graded_seed.rs`). Exact unequal-mass variational forces match full-coordinate energy finite differences to `< 5e-5` with `< 1e-13` bulk momentum drift.

At `N=512` (`seed=0`), grading from `alpha=0.00` (equal mass) to `alpha=0.75` (`m_max/m_min = 995`) raises initial last-shell pressure support `P/g` from `0.765` to `0.842`, shrinks initial radius shortfall from `-5.06%` to `-0.54%`, reduces post-damping contraction from `-15.47%` to `-9.82%` (M4) and `-16.04%` to `-10.21%` (C4), cuts max mass-CDF RMS from `0.0292` to `0.0178`, and passes the 3-dynamical-time undamped hold excursion gate (`4.82% / 4.26% <= 5%` for M4, `dE/E = 1.25e-7`). Extreme mass contrast (`alpha=1.0`, `m_max/m_min ~ 4.7e4`) causes seed-dependent light outer-particle splash at `N=256`. Because post-damping radius bias remains `-9.82%` at `N=512`, **[Issue #8](https://github.com/patrickdugan/Blighted-Galaxy/issues/8) remains open** and playable game physics stays unchanged.

~~~sh
cargo run --release --bin phy27_bench -- --n 512 --seeds 0 --alphas 0.0,0.50,0.75 --kernel both --relax-steps 300 --hold-steps 788 --dt 0.01 --csv bg-phy27-n512.csv
~~~

See the [graded-mass equilibrium workpaper](workpapers/physics/GRADED_MASS_EQUILIBRIUM.md), [committed N256/N512 datasets](workpapers/physics/data/bg-phy27/), and [BG-PHY-27 workflow](https://github.com/patrickdugan/Blighted-Galaxy/actions/workflows/bg-phy27.yml).

## Simulation modules

- Reproducible seeded nanoswarm scatter.
- Newtonian N-body dynamics with softened gravity and velocity Verlet integration.
- Swept-circle projectile collision, with AABB contact-boxing.
- Simplified tidal-disruption criterion and visible shear debris.
- Analytic normalized evaporation law with end-of-life particle burst.
- Fixed 120 Hz simulation step with independently rendered frames.

The legacy arcade units remain normalized. The default physical encounter has SI quantities, while strong-field general relativity, radiation transport, fluid disruption and exotic defensive materials remain unimplemented.

## Rights and provenance

The source fiction and historical design materials remain the author's work, with rights reserved pending a chosen license. The reconstructed Rust code has no distribution license yet and is marked non-publishable in Cargo. See [RIGHTS.md](RIGHTS.md).

## Evidence

The [Game Design Treatment](recovery/design/game-design-treatment.txt) calls for relativistic jousting, transhuman duels and interstellar war economics. The [macro-history](recovery/design/macro-history.txt) outlines 22 episodes. Four recovered fiction manuscripts supply encounters and characters. All six transcriptions preserve the text extracted from the user-supplied Word documents.

See [engine recovery notes](docs/ENGINE_RECOVERY.md) for the distinction between documented game design, remembered features of the lost engine, and current reconstruction.

## Tests

~~~sh
cargo test --all-targets
cargo check --all-targets
~~~

GitHub Actions runs the same checks on pushes and pull requests. The core math tests include high-speed projectile tunneling, tidal trend, Hawking step consistency, deterministic swarm generation and velocity bounds.
