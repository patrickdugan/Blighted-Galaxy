# Arcade Pixel Physics, Darksynth OST, Monster Pixel Art, and Multi-Campaign Expansion

## Overview

This milestone expands **Blighted Galaxy** (`blighted-galaxy`) across four tightly integrated pillars while preserving the calibrated SI relativistic physics engine, deterministic strategic campaign simulation, save-file v2/v3 compatibility, and legacy archival preservation boundaries in [RIGHTS.md](../../RIGHTS.md):

1. **Multi-Campaign Story Engine (`src/campaigns.rs`)**: Five full 6-chapter playable campaigns adapted from the repository manuscripts and the author's source canon documents (*Blighted Galaxy One Pager*, *Big Rippers*, *You Never Go Full Blight*, *Patricia Tries*, *Blowing Up the Galaxy*, and *White Dwarf Super Shotgun*).
2. **Procedural Darksynth Soundtrack & SFX Engine (`src/synth_audio.rs`)**: Zero-dependency 44.1 kHz stereo procedural DSP inspired by Carpenter Brut's *Run, Sally, Run!* and 1980s retro-wave synth aesthetics, with live low-latency Windows audio playback (`winmm`), real-time 16-band spectrum + beat telemetry, 15 arcade physics SFX, and offline 16-bit WAV export (`--export-ost`).
3. **Animated Pixel-Art Monster & Craft Atlas (`src/pixel_sprites.rs`)**: Nearest-neighbor procedural sprite atlas containing 12 multi-frame (4-frame) animated canon monsters and hero craft plus 5 animated M3 morphogenesis boxing forms in both player and opponent palettes (88 unique frames), plus an interactive Bestiary viewer (`F2`) with direct test-combat launch.
4. **2D Arcade Pixel Physics & Beat-Reactive HUD (`src/arcade_fx.rs`, `src/main.rs`, `src/overworld_nav.rs`)**: GPU-batched velocity-inherited and gravitationally accelerated pixel debris (`particle_batch`), stepped shockwaves, hit-stop micro-freeze, spring-damped camera screen shake, chromatic impact vignette, Magneto-Overdrive Boost (`Shift`), Hawking EMP Counter-Pulse (`F`), animated pixel black hole & cracking white dwarf, and DPI-safe HUD layout.

---

## Canon & Source Provenance

All campaign arcs, faction layouts, monster designs, and soundtrack themes trace directly to the author's surviving canon materials:

| Source Document | Location / Provenance | Game Integration |
|---|---|---|
| *Blighted Galaxy One Pager* | Author's Drive canon notes | Explicitly defines *"Score: all Carpenter Brut, retro-wave early 80s videogamey space vibes from temperatures 2.6K to 10 million K"*, emotional/narrative motifs, and the 27-chapter arc spanning prologues, the Wicker trilogy, aftermath, and memetic warfare. |
| *Big Rippers* | Author's Drive manuscript | Adapted into **Campaign 5: Big Rippers** (T+33.2 Gyr / Phantom Horizon) — the nine Archetypes (Leadership, Negentropy, Sxns, Skeuomorphism, Empathy, Kreeeck!, Cloud, AstroSim, Ennui) diving into the ultramassive black hole across Layers 0–5 as phantom expansion nears the Big Rip and Ennui declares *"I'm going full blight"*. |
| *White Dwarf Super Shotgun* (text + ink illustration) | `stories/manuscripts/white-dwarf-super-shotgun.txt` & author's manuscript art | Adapted into **Campaign 4: White Dwarf Super Shotgun** (Episodes XX–XXI), featuring Alfonso Vishnu and Great Aunt Weena's tidal white-dwarf weaponization; the author's stark bone-white/obsidian-black hundred-armed, spike-armored Blight Avatar ink drawing directly informs the `BlightSwarmAvatar` procedural sprite. |
| *You Never Go Full Blight* | `stories/manuscripts/you-never-go-full-blight.txt` | Adapted into **Campaign 1: The Wicker Dynasty** (default, Episodes XVII–XXII) and monster designs (`OfficerMikeThing`, `GreatAuntWeena`, `AbominationBomber`, `JenkinsSwarmDrone`). |
| *Patricia Tries* | `stories/manuscripts/patricia-tries.txt` | Informs **Campaign 1** (Patricia Trie memetic warfare, Chamber of Guf) and `GozerWebArray` / `GreatLibraryArchon` sprites. |
| *Blowing Up the Galaxy* & *Macro-History* | `stories/manuscripts/blowing-up-the-galaxy.txt`, `workpapers/lore/macro-history.txt` | Adapted into **Campaign 2: Harrowing of Amicus** (Episodes VIII–X) and **Campaign 3: Perseus Gotterdammerung** (Episodes XI–XVI), including the Sauronoid dragon-constructs, Titan colossi, and Drummer alliance. |

Original transcriptions under `recovery/` and `stories/manuscripts/` are preserved unmodified. All audio waveforms and pixel-art bitmaps are 100% original procedural Rust code with zero external copyrighted assets.

---

## Five Playable Campaigns (`src/campaigns.rs`)

Press **`F1`** on the galactic overworld (or pass `--campaign <slug>` / `--demo-campaigns`) to switch campaigns at any time. Every campaign overrides the starting era, camera focus, custom faction territory layout, site display names, default soundtrack, boss casting, and 6 deterministic progression chapters evaluated directly against `StrategicState`:

1. **`wicker-dynasty` — The Wicker Dynasty (Episodes XVII–XXII, Default)**
   - **Lead Craft:** `SS Tagomi` (`DrummerCruiser`)
   - **Signature Track:** *Run, Timmy, Run!* (`142 BPM`)
   - **Arc:** Escape from Bel-Air, Great Aunt Weena's Chamber of Guf relay web, Officer Mike's Blight transformation, Patricia Trie memetic broadcast, white-dwarf super-shotgun strike, and the Blighted Horizon standoff.
2. **`harrowing-of-amicus` — Harrowing of Amicus (Episodes VIII–X)**
   - **Lead Craft:** `Alfonso's Vishnu` (`AlfonsoVishnu`)
   - **Signature Track:** *Chamber of Guf* (`134 BPM`)
   - **Arc:** The first Jenkins Swarm outbreak around Orion and Amicus, holding the Great Library archives, evacuating Olympus convoys, and shattering the initial Gozer web relays.
3. **`perseus-gotterdammerung` — Perseus Gotterdammerung (Episodes XI–XVI)**
   - **Lead Craft:** `Sauronoid Escort` (`SauronoidDragon`)
   - **Signature Track:** *Blighted Horizon* (`114 BPM`)
   - **Arc:** The long Perseus Arm coalition war, Titan Colossus sieges, multi-kiloyear convoy defense across the Nebular Wastes, and reclaiming the Outer Arm frontier.
4. **`white-dwarf-shotgun` — White Dwarf Super Shotgun (Episodes XX–XXI)**
   - **Lead Craft:** `Alfonso's Vishnu` (`AlfonsoVishnu`)
   - **Signature Track:** *Run, Timmy, Run!* (`142 BPM`)
   - **Arc:** Weaponizing tidal white-dwarf disruption against black-hole gravitational slingshots, breaking Weena's Guf super-array, and confronting the full Blight Swarm Avatar.
5. **`big-rippers` — Big Rippers: Phantom Horizon (T+33.2 Gyr, Layers 0–5)**
   - **Lead Craft:** `Kreeeck! Scorpion` (`AlfonsoVishnu`)
   - **Signature Track:** *Planck Overdrive* (`150 BPM`)
   - **Arc:** The nine Archetypes descend through Layers 0–5 of the ultramassive black hole (*Outer Wormhole Ring*, *Empathy Array*, *Kreeeck! Railforge*, *Cloud Archive*, *Sxns Core*, *Planck Automaton*) after Ennui triggers Full Blight at the edge of the Big Rip.

---

## Procedural Darksynth OST & Audio Telemetry (`src/synth_audio.rs`)

The synth engine synthesizes 44.1 kHz stereo audio in pure Rust with zero third-party audio crate dependencies (keeping Linux headless CI builds completely free of `libasound2-dev` requirements):

- **Synthesis Voices:** Band-limited PolyBLEP detuned supersaw chainsaw bass through a resonant state-variable filter + soft-clip overdrive, 80s LinnDrum punchy kick driving a live sidechain pump envelope, gated-reverb snare, metallic 6-oscillator hi-hats, pitched synth toms, gothic organ/brass chords, gliding vibrato lead with stereo ping-pong delay, and 16th-note arpeggiator.
- **Tracks (5 original compositions):**
  - `RunSallyRun` — *RUN, TIMMY, RUN!* (142 BPM, D minor / Phrygian driving darksynth)
  - `ChamberOfGuf` — *CHAMBER OF GUF* (134 BPM, C minor gothic cathedral synthwave)
  - `BlightedHorizon` — *BLIGHTED HORIZON* (114 BPM, A minor brooding cosmic bass)
  - `MorphBoxingFunk` — *KAMEHAMEHA FUNK* (138 BPM, E minor cosmic-funk boxing groove)
  - `BigRipEschaton` — *PLANCK OVERDRIVE* (150 BPM, F# minor hyper-tempo Big Rip finale)
- **Live Telemetry & Playback:** Real-time kick/snare/bass envelopes and 16-band spectrum meters feed the HUD EQ bar, starfield brightness pulse, boss glow, and nebula bloom. On Windows, triple-buffered `winmm` playback streams live audio on a dedicated thread; `--no-audio` or `--snapshot-overworld` runs a pure software telemetry clock.
- **Controls:** `F7` mute/unmute, `F8` cycle track, `[` / `]` volume down/up.
- **Offline WAV Export:**
  ```sh
  cargo run --release -- --export-ost ./ost_wavs
  ```

---

## Animated Pixel-Art Monsters & M3 Morph Forms (`src/pixel_sprites.rs`)

Every sprite is procedurally authored onto crisp RGBA pixel grids (`FilterMode::Nearest`) with 4 distinct animated frames each:

- **12 Canon Monsters & Craft (32×32 to 48×48):**
  1. `BlightSwarmAvatar` (48×48) — bone-white/obsidian-black hundred-armed spike-armored swarm god directly inspired by the author's *White Dwarf Super Shotgun* ink artwork.
  2. `GreatAuntWeena` (40×40) — matriarch cathedral-dreadnought with crimson Guf halo spires.
  3. `AbominationBomber` (32×32) — bio-mechanical meat-and-chrome ordnance carrier.
  4. `OfficerMikeThing` (36×36) — blighted patrol cruiser warped by black-ichor tendrils.
  5. `JenkinsSwarmDrone` (24×24) — infrared-dark von Neumann replicator shard.
  6. `SauronoidDragon` (40×40) — horned solar-sailed cyber-drake escort.
  7. `GozerWebArray` (36×36) — crimson Guf relay prism lattice.
  8. `TitanColossus` (44×44) — heavy post-human siege bastion.
  9. `GreatLibraryArchon` (36×36) — golden Patricia Trie data-monolith guardian.
  10. `BigRipperLeviathan` (48×48) — nine-archetype event-horizon abyssal leviathan.
  11. `DrummerCruiser` (32×32) — sleek cyan-gold `SS Tagomi` relativistic interceptor.
  12. `AlfonsoVishnu` (36×36) — multi-armed plasma-winged flagship & Kreeeck! scorpion rig.
- **5 M3 Morphogenesis Boxing Forms (32×32 × 4 frames × player/enemy palettes):**
  `Streamlined`, `AegisGuard`, `StrikerLimb`, `SwarmErode`, `SingularityCore`.
- **Interactive Bestiary (`F2` / `--demo-bestiary`):** Browse all 12 animated pixel monsters with lore, threat stats, and press **`Enter`** to launch an immediate test-fight against the selected monster.

---

## 2D Arcade Pixel Physics & Visual Craft (`src/arcade_fx.rs`)

- **Gravitational & Velocity-Inherited Pixel Debris:** Up to 3,600 active pixel particles rendered through a GPU-batched vertex mesh (`particle_batch`), supporting plasma sparks, relativistic thrust exhaust, white-dwarf shrapnel, Blight ichor, and Hawking EMP rings.
- **Tactile Arcade Combat Juice:** Sub-frame hit-stop micro-freezes on heavy impacts and kills, spring-damped directional screen shake, stepped retro shockwave rings, floating arcade damage/combo popups, chromatic edge vignette, player aim laser sight, and beat-reactive parallax starfield with relativistic Doppler streaks.
- **New Active Abilities in Fleet Intercept:**
  - **`Shift` — Magneto-Overdrive Boost:** Burns overdrive charge for high-thrust relativistic surge with magenta/cyan plasma trails.
  - **`F` — Hawking EMP Counter-Pulse:** Discharges overdrive at `>= 45%` into an expanding radial shockwave that intercepts incoming enemy fire and shocks nearby foes.
- **Tidal & Boxing Upgrades:** Pixel-art accretion black hole with animated Doppler embers, cracking white dwarf with glowing fissure seams prior to tidal disruption (`q >= 1.0`), and animated pixel morph sprites with clash shockwaves in M3 Boxing.
- **HUD & DPI Polish:** Bottom-left anchored combat telemetry panel (keeping the player ship corridor completely unobstructed), `measure_text`-aware text clipping, ASCII-clean glyph formatting (eliminating missing-glyph tofu boxes), and responsive sidebar layout on the galactic overworld.

---

## Verification Summary

- **Unit & Integration Tests:** `cargo test --all-targets` passes all **301 tests** (291 pre-existing physics/strategy/save/boxing tests + 10 new tests covering darksynth DSP/WAV export, 88-frame sprite atlas uniqueness, arcade particle/hit-stop physics, and multi-campaign 6-chapter progression).
- **Compile & Lint Check:** `cargo check --all-targets` succeeds with zero warnings across all new and updated modules.
- **Headless Visual Regression & CLI Matrix Verified:**
  - `--snapshot-overworld` (full galaxy + `--focus-orion`)
  - `--demo-campaigns`, `--demo-bestiary`
  - `--campaign big-rippers`, `--campaign white-dwarf-shotgun --demo-mission 9`
  - `--demo-mission 9` (Fleet Intercept), `--demo-mission 5 --demo-guf-defense`, `--demo-mission 6 --demo-tidal`, `--demo-mission 3 --demo-convoy-escort`, `--demo-mission 6 --demo-halo-strike`, `--demo-boxing`
  - `--export-ost` (5 stereo 16-bit 44.1 kHz WAV files verified non-silent and distortion-bounded)
