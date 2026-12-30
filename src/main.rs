//! Main executable: Blighted Galaxy procedural galactic overworld, 5 canon story
//! campaigns, 2D arcade pixel-physics SI combat, tidal interdiction, M3 contact
//! boxing, 12-monster pixel-art bestiary, and live Carpenter Brut-inspired darksynth OST.
//! Legacy normalized prototype remains available via --bin arcade_legacy.

use blighted_galaxy::arcade_fx::{
    draw_arcade_panel, draw_darksynth_backdrop, draw_pixel_black_hole, draw_pixel_white_dwarf,
    draw_synth_hud_bar, lerp_color, ArcadeFx,
};
use blighted_galaxy::campaign_save;
use blighted_galaxy::campaigns::{
    encounter_cast, CampaignId, EncounterCast,
};
use blighted_galaxy::compact_hydro::{CompactMergerSim, CompactScenario, GravitySolver};
use blighted_galaxy::compact_render::{CompactRenderer, OrbitCamera3D};
use blighted_galaxy::mission::MissionProfile;
use blighted_galaxy::morph_boxing::{
    can_enter_contact_boxing, BoxingInput, MorphBoxingArena, MorphDuelist, MorphForm,
    ARENA_HALF_EXTENT_M,
};
use blighted_galaxy::overworld_nav::{OverworldNav, OverworldUiAction};
use blighted_galaxy::physics::{AU_M, C_SI, G_SI, SOLAR_MASS_KG};
use blighted_galaxy::pixel_sprites::{MonsterId, SpriteAtlas, ANIM_FRAMES};
use blighted_galaxy::si_bridge::{
    CameraMeters, Metres, Seconds, SiJoust, SiTidalEncounter, WeaponKind,
};
use blighted_galaxy::strategy::{Faction, TacticalKind, TacticalOutcome};
use blighted_galaxy::synth_audio::{
    export_ost_dir, AudioTelemetry, LiveAudioHandle, SfxKind, SynthTrack,
};
use blighted_galaxy::threaded_fx::{PointLight, ThreadedFxRenderer};
use blighted_galaxy::wave_field::GravityWell;
use blighted_galaxy::V2;
use macroquad::prelude::*;
use std::path::PathBuf;

fn config() -> Conf {
    Conf {
        window_title: "Blighted Galaxy // Arcade Pixel Physics & Darksynth Edition".into(),
        window_width: 1600,
        window_height: 950,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Galaxy,
    Combat,
    CampaignSelect,
    Bestiary,
    MergerLab,
}

struct EmbeddedMergerLab {
    sim: CompactMergerSim,
    cam: OrbitCamera3D,
    renderer: CompactRenderer,
    paused: bool,
    sim_rate_mult: f64,
    accum_s: f64,
    last_mouse: (f32, f32),
    particles: usize,
}

impl EmbeddedMergerLab {
    fn new(scenario: CompactScenario, particles: usize) -> Self {
        Self {
            sim: CompactMergerSim::new(scenario, particles),
            cam: OrbitCamera3D::for_scenario(scenario),
            renderer: CompactRenderer::new(),
            paused: false,
            sim_rate_mult: 1.0,
            accum_s: 0.0,
            last_mouse: mouse_position(),
            particles,
        }
    }

    fn load_scenario(&mut self, sc: CompactScenario) {
        self.sim = CompactMergerSim::new(sc, self.particles);
        self.cam = OrbitCamera3D::for_scenario(sc);
        self.renderer.reset_fx();
        self.accum_s = 0.0;
        self.paused = false;
    }

    fn update(&mut self, dt_real: f32) {
        self.renderer.time_ui_s += dt_real;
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
            self.load_scenario(sc);
        }
        if is_key_pressed(KeyCode::R) {
            let sc = self.sim.scenario;
            self.load_scenario(sc);
        }
        if is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::Q) {
            self.sim_rate_mult = (self.sim_rate_mult * 0.5).max(0.125);
        }
        if is_key_pressed(KeyCode::E) {
            self.sim_rate_mult = (self.sim_rate_mult * 2.0).min(8.0);
        }
        if is_key_pressed(KeyCode::V) {
            self.renderer.palette = self.renderer.palette.next();
        }
        if is_key_pressed(KeyCode::L) {
            self.renderer.fx.core.lighting_mode = self.renderer.fx.core.lighting_mode.next();
        }
        if is_key_pressed(KeyCode::O) {
            self.renderer.fx.core.show_spacetime_grid = !self.renderer.fx.core.show_spacetime_grid;
            self.renderer.show_ripples = self.renderer.fx.core.show_spacetime_grid;
        }
        if is_key_pressed(KeyCode::P) {
            self.renderer.trigger_test_wave_pulse(&self.sim);
        }
        if is_key_pressed(KeyCode::G) {
            self.sim.gravity = match self.sim.gravity {
                GravitySolver::DirectExact => GravitySolver::BarnesHut { theta: 0.62 },
                GravitySolver::BarnesHut { .. } => GravitySolver::DirectExact,
            };
        }
        if is_key_pressed(KeyCode::C) {
            self.cam.auto_orbit = !self.cam.auto_orbit;
        }
        if is_key_pressed(KeyCode::H) {
            self.renderer.show_hud = !self.renderer.show_hud;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.cam.yaw -= 1.3 * dt_real;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.cam.yaw += 1.3 * dt_real;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.cam.pitch = (self.cam.pitch + 1.1 * dt_real).clamp(0.06, 1.54);
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.cam.pitch = (self.cam.pitch - 1.1 * dt_real).clamp(0.06, 1.54);
        }
        if is_key_down(KeyCode::Z) {
            self.cam.zoom = (self.cam.zoom / (1.0 + 1.2 * dt_real)).clamp(0.22, 6.0);
        }
        if is_key_down(KeyCode::X) {
            self.cam.zoom = (self.cam.zoom * (1.0 + 1.2 * dt_real)).clamp(0.22, 6.0);
        }
        let mpos = mouse_position();
        if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
            self.cam.yaw += (mpos.0 - self.last_mouse.0) * 0.008;
            self.cam.pitch = (self.cam.pitch + (mpos.1 - self.last_mouse.1) * 0.008).clamp(0.06, 1.54);
        }
        self.last_mouse = mpos;
        let (_, wheel_y) = mouse_wheel();
        if wheel_y.abs() > 0.01 {
            let factor = if wheel_y > 0.0 { 1.12 } else { 1.0 / 1.12 };
            self.cam.zoom = (self.cam.zoom * factor).clamp(0.22, 6.0);
        }
        if self.cam.auto_orbit {
            self.cam.yaw += 0.35 * dt_real;
        }
        if !self.paused {
            self.accum_s = (self.accum_s
                + dt_real as f64 * self.sim.default_sim_rate * self.sim_rate_mult)
                .min(self.sim.nominal_dt_s * 12.0);
            let mut sub = 0usize;
            while self.accum_s >= self.sim.nominal_dt_s * 0.35 && sub < 8 {
                let dt_step = self.sim.compute_cfl_dt().min(self.accum_s);
                self.sim.step(Some(dt_step));
                self.accum_s -= dt_step;
                sub += 1;
            }
        }
        self.renderer.sync_and_step_fx(&self.sim, &self.cam, dt_real);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Intercept,
    Tidal,
    Boxing,
}

struct Game {
    mode: Mode,
    intercept: SiJoust,
    tidal: SiTidalEncounter,
    boxing: MorphBoxingArena,
    camera: CameraMeters,
    sim_rate: f64,
    accumulator: f64,
    manual_aim: bool,
    facing_rad: f64,
    displayed_latest_time_s: f64,
    mission_name: Option<&'static str>,
    mission_profile: Option<MissionProfile>,
    tidal_tug_budget: u8,
    demo_preview: bool,
    boxing_requested_form: Option<MorphForm>,
    boxing_strike_queued: bool,
    boxing_pulse_queued: bool,
    cast: EncounterCast,
    fx: ArcadeFx,
    prev_player_shots: u64,
    prev_enemy_rounds: usize,
    prev_disrupted: bool,
    prev_boxing_contacts: u64,
    prev_boxing_pulses: u32,
    prev_escort_alive: usize,
    prev_boss_alive: bool,
    prev_player_alive: bool,
    boss_flash_s: f32,
    player_flash_s: f32,
    hawking_cooldown_s: f32,
    boosting: bool,
    return_to_galaxy: bool,
    manual_zoom_override: bool,
    last_thrust_dir: V2,
}

const DELTA: f64 = 1.0 / 120.0;
const TIDAL_STEP: f64 = 0.10;
const BOXING_STEP: f64 = 1.0 / 120.0;

fn clip_str(text: &str, max_px: f32, font_px: f32) -> String {
    if measure_text(text, None, font_px.round() as u16, 1.0).width <= max_px {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut probe = out.clone();
        probe.push(ch);
        probe.push_str("...");
        if measure_text(&probe, None, font_px.round() as u16, 1.0).width > max_px {
            break;
        }
        out.push(ch);
    }
    out.push_str("...");
    out
}

fn is_upright_monster(id: MonsterId) -> bool {
    matches!(
        id,
        MonsterId::BlightSwarmAvatar
            | MonsterId::GreatAuntWeena
            | MonsterId::AbominationBomber
            | MonsterId::OfficerMikeThing
            | MonsterId::TitanColossus
            | MonsterId::GreatLibraryArchon
            | MonsterId::GozerWebArray
            | MonsterId::AlfonsoVishnu
    )
}

impl Game {
    fn fit_intercept_scale(range_m: f64) -> Metres {
        let sw = screen_width().max(900.0) as f64;
        // Frame player, boss, and flanking escorts with generous margin inside any DPI viewport!
        let desired_span_m = (range_m * 1.48).max(740.0e6);
        Metres((desired_span_m / sw).clamp(480_000.0, 2_200_000.0))
    }

    fn new_with_cast(mode: Mode, cast: EncounterCast) -> Self {
        let (center, scale) = match mode {
            Mode::Intercept => (V2::new(AU_M, 0.0), Self::fit_intercept_scale(500.0e6)),
            Mode::Tidal => (V2::default(), Metres(360_000.0)),
            Mode::Boxing => (V2::default(), Metres(0.32)),
        };
        let intercept = SiJoust::new();
        Self {
            mode,
            prev_escort_alive: intercept.escorts.len(),
            intercept,
            tidal: SiTidalEncounter::new(),
            boxing: MorphBoxingArena::default(),
            camera: CameraMeters::new(center, scale),
            sim_rate: 1.0,
            accumulator: 0.0,
            manual_aim: false,
            facing_rad: 0.0,
            displayed_latest_time_s: -1.0,
            mission_name: None,
            mission_profile: None,
            tidal_tug_budget: 6,
            demo_preview: false,
            boxing_requested_form: None,
            boxing_strike_queued: false,
            boxing_pulse_queued: false,
            cast,
            fx: ArcadeFx::default(),
            prev_player_shots: 0,
            prev_enemy_rounds: 0,
            prev_disrupted: false,
            prev_boxing_contacts: 0,
            prev_boxing_pulses: 0,
            prev_boss_alive: true,
            prev_player_alive: true,
            boss_flash_s: 0.0,
            player_flash_s: 0.0,
            hawking_cooldown_s: 0.0,
            boosting: false,
            return_to_galaxy: false,
            manual_zoom_override: false,
            last_thrust_dir: V2::default(),
        }
    }

    fn for_mission(profile: MissionProfile, campaign: CampaignId, chapter_idx: usize) -> Self {
        let mode = match profile.kind {
            TacticalKind::Intercept
            | TacticalKind::GufDefense
            | TacticalKind::ConvoyEscort
            | TacticalKind::HaloStrike => Mode::Intercept,
            TacticalKind::Tidal => Mode::Tidal,
        };
        let cast = encounter_cast(
            campaign,
            profile.kind,
            Some(profile.site),
            Some(profile.owner),
            chapter_idx,
        );
        let mut game = Self::new_with_cast(mode, cast);
        match mode {
            Mode::Intercept => {
                game.intercept = profile.joust();
                game.camera.metres_per_pixel = Self::fit_intercept_scale(profile.intercept_range_m);
                game.prev_escort_alive = game.intercept.escorts.len();
            }
            Mode::Tidal => game.tidal = profile.tidal(),
            Mode::Boxing => {}
        }
        game.mission_name = Some(campaign.site_display_name(profile.site, profile.site_name));
        game.tidal_tug_budget = profile.available_tugs();
        game.mission_profile = Some(profile);
        game
    }

    fn for_bestiary_duel(monster: MonsterId, campaign: CampaignId) -> Self {
        let mut cast = encounter_cast(campaign, TacticalKind::Intercept, None, None, 0);
        cast.boss_sprite = monster;
        cast.boss_title = monster.lore().name;
        cast.track = match monster {
            MonsterId::GreatAuntWeena | MonsterId::BlightSwarmAvatar | MonsterId::TitanColossus => {
                SynthTrack::ChamberOfGuf
            }
            MonsterId::BigRipperLeviathan => SynthTrack::BigRipEschaton,
            _ => SynthTrack::RunSallyRun,
        };
        let mut game = Self::new_with_cast(Mode::Intercept, cast);
        game.mission_name = Some(monster.lore().name);
        game.demo_preview = true;
        game
    }

    fn for_boxing(
        site: Option<usize>,
        site_name: Option<&'static str>,
        campaign: CampaignId,
        chapter_idx: usize,
    ) -> Self {
        let mut cast = encounter_cast(campaign, TacticalKind::Intercept, site, None, chapter_idx);
        cast.track = SynthTrack::MorphBoxingFunk;
        let mut game = Self::new_with_cast(Mode::Boxing, cast);
        game.boxing = MorphBoxingArena::new(site, site_name);
        game.mission_name = site_name;
        game
    }

    fn for_boxing_demo() -> Self {
        let mut cast = encounter_cast(
            CampaignId::WickerDynasty,
            TacticalKind::Intercept,
            Some(5),
            Some(Faction::Blight),
            1,
        );
        cast.track = SynthTrack::MorphBoxingFunk;
        let mut game = Self::new_with_cast(Mode::Boxing, cast);
        game.boxing = MorphBoxingArena::demo_showcase();
        game.mission_name = game.boxing.site_name;
        game.demo_preview = true;
        game.prev_boxing_contacts = game.boxing.contacts_resolved;
        game.prev_boxing_pulses = game.boxing.memetic_pulses_landed;
        game
    }

    fn screen(&self, pos: V2) -> Vec2 {
        let shake = self.fx.shake_offset();
        let p = self
            .camera
            .screen_of(pos, screen_width() as f64, screen_height() as f64);
        vec2(p.x as f32 + shake.x, p.y as f32 + shake.y)
    }

    fn current_time(&self) -> f64 {
        match self.mode {
            Mode::Intercept => self.intercept.time_s,
            Mode::Tidal => self.tidal.time_s,
            Mode::Boxing => self.boxing.time_s,
        }
    }

    fn combat_intensity(&self) -> f32 {
        match self.mode {
            Mode::Intercept => {
                let p_low = 1.0 - (self.intercept.player.shield_energy_j / self.intercept.player.shield_capacity_j).clamp(0.0, 1.0);
                let e_low = 1.0 - (self.intercept.opponent.shield_energy_j / self.intercept.opponent.shield_capacity_j).clamp(0.0, 1.0);
                let shots = (self.intercept.rounds.len() as f32 * 0.06).min(0.35);
                (0.48 + (p_low.max(e_low) as f32) * 0.42 + shots).clamp(0.4, 1.0)
            }
            Mode::Tidal => {
                if self.tidal.disruption.is_some() {
                    1.0
                } else {
                    (0.50 + self.tidal.peak_tidal_ratio as f32 * 0.5).clamp(0.45, 1.0)
                }
            }
            Mode::Boxing => {
                let dmg = 1.0 - (self.boxing.opponent.mass_kg / self.boxing.opponent.max_mass_kg).clamp(0.0, 1.0);
                (0.58 + dmg as f32 * 0.42).clamp(0.55, 1.0)
            }
        }
    }

    fn tactical_outcome(&self) -> TacticalOutcome {
        match self.mode {
            Mode::Intercept => {
                if !self.intercept.player.alive() {
                    TacticalOutcome::Defeat
                } else if !self.intercept.opponent.alive()
                    && self.intercept.escorts.iter().all(|e| !e.craft.alive())
                {
                    TacticalOutcome::Victory
                } else {
                    TacticalOutcome::Withdrawn
                }
            }
            Mode::Tidal => {
                if self.tidal.disruption.is_some() {
                    TacticalOutcome::Victory
                } else if self.mission_profile.is_some() && self.tidal.time_s >= 300.0 {
                    TacticalOutcome::Defeat
                } else {
                    TacticalOutcome::Withdrawn
                }
            }
            Mode::Boxing => self.boxing.outcome(),
        }
    }

    fn combat_bar_pills(&self) -> Vec<(Rect, &'static str, Color, bool)> {
        let sw = screen_width();
        let sh = screen_height();
        let y = sh - 54.0;
        let h = 24.0;
        let gap = 6.0;
        let specs: Vec<(&'static str, f32, Color, bool)> = match self.mode {
            Mode::Intercept => {
                let unlocks = self
                    .mission_profile
                    .map(|p| (p.siege_unlocked, p.fan_unlocked))
                    .unwrap_or((true, true));
                vec![
                    ("[4] RKM", 72.0, SKYBLUE, self.intercept.player_weapon == WeaponKind::Standard),
                    ("[5] SIEGE", 86.0, if unlocks.0 { GOLD } else { DARKGRAY }, self.intercept.player_weapon == WeaponKind::Siege),
                    ("[6] FLAK", 78.0, if unlocks.1 { ORANGE } else { DARKGRAY }, self.intercept.player_weapon == WeaponKind::Fan),
                    ("[F] EMP", 74.0, MAGENTA, self.fx.overdrive >= 0.45 && self.hawking_cooldown_s <= 0.0),
                    ("[L] LIGHT", 82.0, SKYBLUE, false),
                    ("[O] GRID", 76.0, VIOLET, false),
                    ("[TAB] GALAXY", 104.0, GOLD, false),
                ]
            }
            Mode::Boxing => vec![
                ("[1] STREAM", 86.0, SKYBLUE, self.boxing.player.form == MorphForm::Streamlined),
                ("[2] AEGIS", 82.0, GOLD, self.boxing.player.form == MorphForm::AegisGuard),
                ("[3] STRIKER", 92.0, ORANGE, self.boxing.player.form == MorphForm::StrikerLimb),
                ("[4] SWARM", 84.0, GREEN, self.boxing.player.form == MorphForm::SwarmErode),
                ("[5] SINGUL", 88.0, MAGENTA, self.boxing.player.form == MorphForm::SingularityCore),
                ("[F] PULSE", 82.0, SKYBLUE, false),
                ("[TAB] GALAXY", 104.0, GOLD, false),
            ],
            Mode::Tidal => vec![
                ("[A] PULL INTO BH", 132.0, GOLD, self.tidal_tug_budget > 0),
                ("[D] PUSH OUTWARD", 132.0, SKYBLUE, self.tidal_tug_budget > 0),
                ("[Q] SLOWER", 90.0, LIGHTGRAY, false),
                ("[E] FASTER", 90.0, LIGHTGRAY, false),
                ("[TAB] GALAXY", 104.0, GOLD, false),
            ],
        };
        let total_w: f32 = specs.iter().map(|s| s.1).sum::<f32>() + gap * (specs.len().saturating_sub(1) as f32);
        let mut x = ((sw - total_w) * 0.5).max(316.0).min((sw - total_w - 12.0).max(12.0));
        let mut out = Vec::with_capacity(specs.len());
        for (lbl, w, col, active) in specs {
            out.push((Rect::new(x, y, w, h), lbl, col, active));
            x += w + gap;
        }
        out
    }

    fn trigger_emp_pulse(&mut self, audio: &LiveAudioHandle) {
        if !self.intercept.player.alive() || self.hawking_cooldown_s > 0.0 || self.fx.overdrive < 0.45 {
            return;
        }
        self.fx.overdrive = (self.fx.overdrive - 0.45).max(0.0);
        self.hawking_cooldown_s = 3.0;
        let origin = self.intercept.player.pos_m;
        let blast_r = 210.0e6;
        let before_n = self.intercept.rounds.len();
        self.intercept
            .rounds
            .retain(|r| r.is_player || (r.pos_m - origin).len() > blast_r);
        let cleared = before_n.saturating_sub(self.intercept.rounds.len());
        if self.intercept.opponent.alive()
            && (self.intercept.opponent.pos_m - origin).len() < blast_r * 1.4
        {
            let shock = self.intercept.opponent.shield_capacity_j * 0.14;
            self.intercept.opponent.shield_energy_j =
                (self.intercept.opponent.shield_energy_j - shock).max(0.0);
            self.boss_flash_s = 0.25;
        }
        for esc in &mut self.intercept.escorts {
            if esc.craft.alive() && (esc.craft.pos_m - origin).len() < blast_r * 1.4 {
                let shock = esc.craft.shield_capacity_j * 0.35;
                esc.craft.shield_energy_j = (esc.craft.shield_energy_j - shock).max(0.0);
            }
        }
        audio.play_sfx(SfxKind::HawkingPop, 0.0);
        self.fx.add_shake(14.0);
        self.fx.trigger_hitstop(0.045, MAGENTA, 0.34);
        self.fx.spawn_ring(origin, 12.0, 220.0, 0.65, 4.0, MAGENTA);
        self.fx.spawn_ring(origin, 6.0, 145.0, 0.45, 2.5, SKYBLUE);
        self.fx.spawn_burst(
            origin,
            self.intercept.player.vel_m_s * 0.2,
            95,
            1.2e7,
            6.5e7,
            MAGENTA,
            SKYBLUE,
            2.5,
            5.5,
            0.85,
            0.2,
        );
        let label = if cleared > 0 {
            format!("HAWKING EMP! -{cleared} RKM")
        } else {
            "HAWKING EMP PULSE!".into()
        };
        self.fx.spawn_popup(origin, label, MAGENTA, 20.0);
    }

    fn apply_tidal_burn(&mut self, inward: bool, audio: &LiveAudioHandle) {
        if MissionProfile::apply_tidal_tug(
            &mut self.tidal,
            inward,
            &mut self.tidal_tug_budget,
        ) {
            audio.play_sfx(SfxKind::Afterburner, if inward { -0.3 } else { 0.3 });
            self.fx.add_shake(if inward { 6.5 } else { 5.0 });
            let col = if inward { GOLD } else { SKYBLUE };
            self.fx.spawn_ring(self.tidal.white_dwarf.pos_m, 10.0, 68.0, 0.45, 2.5, col);
            self.fx.spawn_popup(
                self.tidal.white_dwarf.pos_m,
                if inward { "INWARD TUG -> CLOSER TO BH!" } else { "OUTWARD TUG +80 km/s" },
                col,
                17.0,
            );
        }
    }

    fn input(
        &mut self,
        audio: &LiveAudioHandle,
        campaign: CampaignId,
        chapter_idx: usize,
        combat_fx: &mut ThreadedFxRenderer,
    ) {
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let mut clicked_bar = false;
        if is_mouse_button_pressed(MouseButton::Left) {
            let pills = self.combat_bar_pills();
            for (idx, (rect, _, _, _)) in pills.iter().enumerate() {
                if rect.contains(mouse) {
                    clicked_bar = true;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                    match self.mode {
                        Mode::Intercept => {
                            let unlocks = self
                                .mission_profile
                                .map(|p| (p.siege_unlocked, p.fan_unlocked))
                                .unwrap_or((true, true));
                            match idx {
                                0 => self.intercept.player_weapon = WeaponKind::Standard,
                                1 if unlocks.0 => self.intercept.player_weapon = WeaponKind::Siege,
                                2 if unlocks.1 => self.intercept.player_weapon = WeaponKind::Fan,
                                3 => self.trigger_emp_pulse(audio),
                                4 => combat_fx.core.lighting_mode = combat_fx.core.lighting_mode.next(),
                                5 => combat_fx.core.show_spacetime_grid = !combat_fx.core.show_spacetime_grid,
                                6 => self.return_to_galaxy = true,
                                _ => {}
                            }
                        }
                        Mode::Boxing => match idx {
                            0 => self.boxing_requested_form = Some(MorphForm::Streamlined),
                            1 => self.boxing_requested_form = Some(MorphForm::AegisGuard),
                            2 => self.boxing_requested_form = Some(MorphForm::StrikerLimb),
                            3 => self.boxing_requested_form = Some(MorphForm::SwarmErode),
                            4 => self.boxing_requested_form = Some(MorphForm::SingularityCore),
                            5 => self.boxing_pulse_queued = true,
                            6 => self.return_to_galaxy = true,
                            _ => {}
                        },
                        Mode::Tidal => match idx {
                            0 => self.apply_tidal_burn(true, audio),
                            1 => self.apply_tidal_burn(false, audio),
                            2 => self.sim_rate = (self.sim_rate / 2.0).max(0.125),
                            3 => self.sim_rate = (self.sim_rate * 2.0).min(64.0),
                            4 => self.return_to_galaxy = true,
                            _ => {}
                        },
                    }
                    break;
                }
            }
        }

        if self.mode != Mode::Boxing && self.mission_name.is_none() {
            if is_key_pressed(KeyCode::Key1) {
                let cast = encounter_cast(campaign, TacticalKind::Intercept, None, None, chapter_idx);
                *self = Self::new_with_cast(Mode::Intercept, cast);
                audio.play_sfx(SfxKind::UiSelect, 0.0);
                return;
            }
            if is_key_pressed(KeyCode::Key2) {
                let cast = encounter_cast(campaign, TacticalKind::Tidal, None, None, chapter_idx);
                *self = Self::new_with_cast(Mode::Tidal, cast);
                audio.play_sfx(SfxKind::UiSelect, 0.0);
                return;
            }
        }
        if is_key_pressed(KeyCode::R) {
            let preview = self.demo_preview;
            let prev_cast = self.cast;
            *self = match self.mode {
                Mode::Boxing => {
                    if preview {
                        Self::for_boxing_demo()
                    } else {
                        Self::for_boxing(self.boxing.site, self.boxing.site_name, campaign, chapter_idx)
                    }
                }
                _ => match self.mission_profile {
                    Some(profile) => Self::for_mission(profile, campaign, chapter_idx),
                    None => Self::new_with_cast(self.mode, prev_cast),
                },
            };
            self.demo_preview = preview;
            audio.play_sfx(SfxKind::UiSelect, 0.0);
            return;
        }
        if self.mode == Mode::Boxing {
            let req = if is_key_pressed(KeyCode::Key1) {
                Some(MorphForm::Streamlined)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(MorphForm::AegisGuard)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(MorphForm::StrikerLimb)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(MorphForm::SwarmErode)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(MorphForm::SingularityCore)
            } else {
                None
            };
            if let Some(form) = req {
                if form != self.boxing.player.form {
                    self.boxing_requested_form = Some(form);
                    audio.play_sfx(SfxKind::MorphShift, -0.2);
                    self.fx.spawn_ring(self.boxing.player.pos, 8.0, 52.0, 0.35, 2.5, SKYBLUE);
                    self.fx.spawn_burst(
                        self.boxing.player.pos,
                        self.boxing.player.vel,
                        28,
                        20.0,
                        95.0,
                        SKYBLUE,
                        GOLD,
                        2.0,
                        4.0,
                        0.45,
                        0.0,
                    );
                }
            }
            if is_key_pressed(KeyCode::Space)
                || (!clicked_bar && is_mouse_button_pressed(MouseButton::Left))
            {
                self.boxing_strike_queued = true;
            }
            if is_key_pressed(KeyCode::F)
                || is_key_pressed(KeyCode::E)
                || is_mouse_button_pressed(MouseButton::Right)
            {
                self.boxing_pulse_queued = true;
            }
            let (_, scroll) = mouse_wheel();
            if scroll != 0.0 {
                self.camera.zoom((1.0 + scroll as f64 * 0.1).clamp(0.4, 2.5));
            }
            if is_key_down(KeyCode::X) {
                self.camera.zoom(1.03);
            }
            if is_key_down(KeyCode::Z) {
                self.camera.zoom(1.0 / 1.03);
            }
            let (mx, my) = mouse_position();
            let cursor = self.camera.world_of(
                V2::new(mx as f64, my as f64),
                screen_width() as f64,
                screen_height() as f64,
            );
            let toward = cursor - self.boxing.player.pos;
            if toward.len() > 1e-3 {
                self.facing_rad = toward.y.atan2(toward.x);
            }
            return;
        }

        if is_key_pressed(KeyCode::Q) {
            self.sim_rate = (self.sim_rate / 2.0).max(0.125);
        }
        if is_key_pressed(KeyCode::E) {
            self.sim_rate = (self.sim_rate * 2.0).min(64.0);
        }
        if is_key_pressed(KeyCode::M) {
            self.manual_aim = !self.manual_aim;
        }
        if self.mode == Mode::Intercept {
            if is_key_pressed(KeyCode::Key7) && can_enter_contact_boxing(&self.intercept) {
                let site = self.mission_profile.map(|p| p.site);
                let name = self.mission_name;
                let preview = self.demo_preview;
                *self = Self::for_boxing(site, name, campaign, chapter_idx);
                self.demo_preview = preview;
                audio.play_sfx(SfxKind::MorphShift, 0.0);
                return;
            }
            let unlocks = self
                .mission_profile
                .map(|p| (p.siege_unlocked, p.fan_unlocked))
                .unwrap_or((true, true));
            if is_key_pressed(KeyCode::Key4) {
                self.intercept.player_weapon = WeaponKind::Standard;
                audio.play_sfx(SfxKind::UiSelect, -0.3);
            } else if is_key_pressed(KeyCode::Key5) && unlocks.0 {
                self.intercept.player_weapon = WeaponKind::Siege;
                audio.play_sfx(SfxKind::UiSelect, -0.3);
            } else if is_key_pressed(KeyCode::Key6) && unlocks.1 {
                self.intercept.player_weapon = WeaponKind::Fan;
                audio.play_sfx(SfxKind::UiSelect, -0.3);
            }
            if is_key_pressed(KeyCode::F) {
                self.trigger_emp_pulse(audio);
            }
        }
        if self.mode == Mode::Tidal {
            if is_key_pressed(KeyCode::A) {
                self.apply_tidal_burn(true, audio);
            } else if is_key_pressed(KeyCode::D) {
                self.apply_tidal_burn(false, audio);
            }
        }
        let (_, scroll) = mouse_wheel();
        if scroll != 0.0 {
            self.camera.zoom((1.0 + scroll as f64 * 0.1).clamp(0.2, 3.0));
            self.manual_zoom_override = true;
        }
        if is_key_down(KeyCode::X) {
            self.camera.zoom(1.03);
            self.manual_zoom_override = true;
        }
        if is_key_down(KeyCode::Z) {
            self.camera.zoom(1.0 / 1.03);
            self.manual_zoom_override = true;
        }
        if self.mode == Mode::Intercept {
            if self.manual_aim {
                if is_key_down(KeyCode::A) {
                    self.facing_rad -= 0.045;
                }
                if is_key_down(KeyCode::D) {
                    self.facing_rad += 0.045;
                }
            } else {
                let (mx, my) = mouse_position();
                let cursor = self.camera.world_of(
                    V2::new(mx as f64, my as f64),
                    screen_width() as f64,
                    screen_height() as f64,
                );
                let toward = cursor - self.intercept.player.pos_m;
                if toward.len() > 0.0 {
                    self.facing_rad = toward.y.atan2(toward.x);
                }
            }
        }
    }

    fn advance(&mut self, real_dt: f64, audio: &LiveAudioHandle) {
        let dt_f32 = (real_dt as f32).clamp(0.0, 0.05);
        self.boss_flash_s = (self.boss_flash_s - dt_f32).max(0.0);
        self.player_flash_s = (self.player_flash_s - dt_f32).max(0.0);
        self.hawking_cooldown_s = (self.hawking_cooldown_s - dt_f32).max(0.0);

        let grav_center = match self.mode {
            Mode::Intercept => Some((self.intercept.sun.pos_m, G_SI * self.intercept.sun.mass_kg)),
            Mode::Tidal => Some((self.tidal.black_hole.pos_m, G_SI * self.tidal.black_hole.mass_kg)),
            Mode::Boxing => None,
        };
        if self.fx.tick(dt_f32, grav_center) {
            // Crisp arcade hit-stop pause on massive hits!
            return;
        }

        let shift_down = is_key_down(KeyCode::LeftShift)
            || is_key_down(KeyCode::RightShift)
            || is_mouse_button_down(MouseButton::Right);
        self.boosting = self.mode == Mode::Intercept && shift_down && self.fx.overdrive > 0.04;
        if self.boosting {
            self.fx.overdrive = (self.fx.overdrive - dt_f32 * 0.28).max(0.0);
        } else {
            self.fx.overdrive = (self.fx.overdrive + dt_f32 * 0.065).min(1.0);
        }

        // Compute intuitive omnidirectional WASD thrust (in mouse-aim mode) + LMB/Space firing!
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let over_bar = self.combat_bar_pills().iter().any(|(r, _, _, _)| r.contains(mouse));
        let fire_intercept = is_key_down(KeyCode::Space)
            || (!over_bar && is_mouse_button_down(MouseButton::Left));
        let intercept_thrust_dir = if self.mode == Mode::Intercept {
            if self.manual_aim {
                if is_key_down(KeyCode::W) || self.boosting {
                    V2::from_angle(self.facing_rad)
                } else if is_key_down(KeyCode::S) {
                    V2::from_angle(self.facing_rad) * -0.6
                } else {
                    V2::default()
                }
            } else {
                let mut d = V2::default();
                if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                    d.y -= 1.0;
                }
                if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                    d.y += 1.0;
                }
                if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                    d.x -= 1.0;
                }
                if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                    d.x += 1.0;
                }
                if d.len_sq() > 0.0 {
                    d.normalized()
                } else if self.boosting {
                    V2::from_angle(self.facing_rad)
                } else {
                    V2::default()
                }
            }
        } else {
            V2::default()
        };
        self.last_thrust_dir = intercept_thrust_dir;

        let step = match self.mode {
            Mode::Intercept => DELTA,
            Mode::Tidal => TIDAL_STEP,
            Mode::Boxing => BOXING_STEP,
        };
        self.accumulator = (self.accumulator + real_dt.min(0.05) * self.sim_rate).min(8.0);
        let mut cycles = 0;
        while self.accumulator >= step && cycles < 400 {
            match self.mode {
                Mode::Intercept => {
                    let boost_mult = if self.boosting { 2.4 } else { 1.0 };
                    let thrust_vec = intercept_thrust_dir * (0.024 * C_SI * boost_mult);
                    self.intercept.step_with_thrust_vec(
                        Seconds(step),
                        thrust_vec,
                        self.facing_rad,
                        fire_intercept,
                    );
                }
                Mode::Tidal => {
                    if self.mission_profile.is_none()
                        || self.tidal.time_s < 300.0
                        || self.tidal.disruption.is_some()
                    {
                        self.tidal.step(Seconds(step));
                    }
                }
                Mode::Boxing => {
                    let mut move_dir = V2::default();
                    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                        move_dir.y -= 1.0;
                    }
                    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                        move_dir.y += 1.0;
                    }
                    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                        move_dir.x -= 1.0;
                    }
                    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                        move_dir.x += 1.0;
                    }
                    let req = self.boxing_requested_form.take();
                    let strike = self.boxing_strike_queued
                        || is_key_down(KeyCode::Space)
                        || (!over_bar && is_mouse_button_down(MouseButton::Left));
                    let pulse = self.boxing_pulse_queued;
                    self.boxing_strike_queued = false;
                    self.boxing_pulse_queued = false;
                    self.boxing.step(
                        step,
                        BoxingInput {
                            move_dir,
                            facing_rad: self.facing_rad,
                            requested_form: req,
                            strike,
                            memetic_pulse: pulse,
                        },
                    );
                }
            }
            self.accumulator -= step;
            cycles += 1;
        }

        // Emit pixel physics FX + audio SFX driven by real simulation state transitions!
        match self.mode {
            Mode::Intercept => {
                // Player thruster exhaust jet sparks opposite actual thrust vector!
                if self.last_thrust_dir.len_sq() > 0.01 && self.intercept.player.alive() {
                    let back = self.last_thrust_dir.normalized() * -1.0;
                    let nozzle = self.intercept.player.pos_m + back * 8.0e6;
                    let (pri, sec, count) = if self.boosting {
                        (MAGENTA, SKYBLUE, 5)
                    } else {
                        (SKYBLUE, Color::new(0.45, 0.25, 1.0, 0.9), 2)
                    };
                    self.fx.spawn_jet(
                        nozzle,
                        self.intercept.player.vel_m_s * 0.4,
                        back,
                        0.32,
                        count,
                        4.2e7,
                        pri,
                        sec,
                        if self.boosting { 3.5 } else { 2.4 },
                        0.42,
                    );
                }

                // Player weapon shot SFX + muzzle flash pixel spray
                if self.intercept.shots_fired > self.prev_player_shots {
                    self.prev_player_shots = self.intercept.shots_fired;
                    let fwd = V2::from_angle(self.facing_rad);
                    let muzzle = self.intercept.player.pos_m + fwd * 12.0e6;
                    match self.intercept.player_weapon {
                        WeaponKind::Standard => {
                            audio.play_sfx(SfxKind::RkmFire, -0.15);
                            self.fx.spawn_jet(muzzle, self.intercept.player.vel_m_s * 0.2, fwd, 0.28, 10, 5.0e7, WHITE, SKYBLUE, 2.5, 0.25);
                        }
                        WeaponKind::Siege => {
                            audio.play_sfx(SfxKind::SiegeFire, -0.1);
                            self.fx.add_shake(7.5);
                            self.fx.spawn_ring(muzzle, 4.0, 38.0, 0.25, 2.5, GOLD);
                            self.fx.spawn_jet(muzzle, self.intercept.player.vel_m_s * 0.2, fwd, 0.42, 22, 6.2e7, GOLD, MAGENTA, 3.8, 0.42);
                        }
                        WeaponKind::Fan => {
                            audio.play_sfx(SfxKind::FlakFire, -0.15);
                            self.fx.spawn_jet(muzzle, self.intercept.player.vel_m_s * 0.2, fwd, 0.52, 16, 4.8e7, SKYBLUE, GOLD, 2.6, 0.30);
                        }
                    }
                }

                // Enemy shot SFX when enemy fires
                let enemy_rounds = self.intercept.rounds.iter().filter(|r| !r.is_player).count();
                if enemy_rounds > self.prev_enemy_rounds {
                    audio.play_sfx(SfxKind::RkmFire, 0.35);
                }
                self.prev_enemy_rounds = enemy_rounds;

                // Impact sparks, shockwaves, floating EJ callouts, and hit-stop
                for evt in self
                    .intercept
                    .events
                    .iter()
                    .filter(|x| x.time_s > self.displayed_latest_time_s)
                {
                    let ej = evt.energy_j.0 / 1.0e18;
                    if evt.target_is_player {
                        self.player_flash_s = 0.22;
                        audio.play_sfx(SfxKind::ShieldHit, -0.35);
                        self.fx.add_shake(9.0);
                        self.fx.trigger_hitstop(0.032, RED, 0.30);
                        self.fx.spawn_ring(evt.pos_m, 8.0, 88.0, 0.48, 3.0, RED);
                        self.fx.spawn_burst(evt.pos_m, self.intercept.player.vel_m_s * 0.25, 42, 1.0e7, 5.0e7, RED, ORANGE, 2.2, 4.6, 0.68, 0.3);
                        self.fx.spawn_popup(evt.pos_m, format!("-{ej:.2} EJ"), RED, 18.0);
                    } else {
                        self.boss_flash_s = 0.20;
                        audio.play_sfx(if ej > 0.35 { SfxKind::HullBlast } else { SfxKind::ShieldHit }, 0.3);
                        self.fx.add_shake((5.5 + ej as f32 * 9.0).min(16.0));
                        if ej > 0.35 {
                            self.fx.trigger_hitstop(0.04, GOLD, 0.22);
                        }
                        self.fx.spawn_ring(evt.pos_m, 10.0, 110.0, 0.55, 3.2, GOLD);
                        self.fx.spawn_burst(evt.pos_m, self.intercept.opponent.vel_m_s * 0.25, 58, 1.2e7, 6.2e7, GOLD, MAGENTA, 2.2, 5.0, 0.78, 0.3);
                        self.fx.register_combo_hit(evt.pos_m, format!("{ej:.2} EJ!"), GOLD);
                    }
                }
                if let Some(last) = self.intercept.events.last() {
                    self.displayed_latest_time_s = last.time_s;
                }

                // Escort & boss kill explosions!
                let escorts_alive = self.intercept.escorts.iter().filter(|e| e.craft.alive()).count();
                if escorts_alive < self.prev_escort_alive {
                    self.prev_escort_alive = escorts_alive;
                    audio.play_sfx(SfxKind::HullBlast, 0.25);
                    self.fx.add_shake(14.0);
                    self.fx.trigger_hitstop(0.055, ORANGE, 0.30);
                    for esc in &self.intercept.escorts {
                        if !esc.craft.alive() {
                            self.fx.spawn_burst(esc.craft.pos_m, esc.craft.vel_m_s * 0.2, 75, 1.2e7, 7.5e7, ORANGE, RED, 2.5, 5.5, 1.0, 0.4);
                        }
                    }
                }
                if self.prev_boss_alive && !self.intercept.opponent.alive() {
                    self.prev_boss_alive = false;
                    audio.play_sfx(SfxKind::HawkingPop, 0.0);
                    audio.play_sfx(SfxKind::VictoryFanfare, 0.0);
                    let pos = self.intercept.opponent.pos_m;
                    self.fx.add_shake(22.0);
                    self.fx.trigger_hitstop(0.075, GOLD, 0.42);
                    self.fx.spawn_ring(pos, 14.0, 260.0, 0.95, 5.0, GOLD);
                    self.fx.spawn_ring(pos, 10.0, 180.0, 0.70, 3.5, MAGENTA);
                    self.fx.spawn_burst(pos, V2::default(), 160, 1.0e7, 9.5e7, WHITE, MAGENTA, 2.5, 6.2, 1.35, 0.5);
                    self.fx.spawn_popup(pos, "BOSS SHATTERED!", GOLD, 25.0);
                }
                if self.prev_player_alive && !self.intercept.player.alive() {
                    self.prev_player_alive = false;
                    audio.play_sfx(SfxKind::DefeatDrop, 0.0);
                    self.fx.add_shake(18.0);
                    self.fx.spawn_burst(self.intercept.player.pos_m, V2::default(), 110, 1.0e7, 7.0e7, SKYBLUE, RED, 2.4, 5.5, 1.1, 0.3);
                }

                let camera_target = (self.intercept.player.pos_m + self.intercept.opponent.pos_m) * 0.5;
                self.camera.center_m += (camera_target - self.camera.center_m) * 0.08;
                // Smooth auto-zoom keeps both YOU and the BOSS cleanly framed inside the viewport!
                if !self.manual_zoom_override && self.intercept.player.alive() && self.intercept.opponent.alive() {
                    let sep = (self.intercept.opponent.pos_m - self.intercept.player.pos_m).len();
                    let target_mpp = Self::fit_intercept_scale(sep).0;
                    self.camera.metres_per_pixel.0 += (target_mpp - self.camera.metres_per_pixel.0) * 0.04;
                }
            }
            Mode::Tidal => {
                if !self.prev_disrupted && self.tidal.disruption.is_some() {
                    self.prev_disrupted = true;
                    let ev = self.tidal.disruption.unwrap();
                    audio.play_sfx(SfxKind::TidalShear, 0.0);
                    audio.play_sfx(SfxKind::VictoryFanfare, 0.0);
                    self.fx.add_shake(20.0);
                    self.fx.trigger_hitstop(0.07, SKYBLUE, 0.42);
                    self.fx.spawn_ring(ev.position_m, 14.0, 240.0, 1.1, 4.5, SKYBLUE);
                    self.fx.spawn_ring(ev.position_m, 8.0, 160.0, 0.8, 3.0, MAGENTA);
                    self.fx.spawn_burst(ev.position_m, self.tidal.white_dwarf.vel_m_s * 0.4, 150, 2.5e5, 2.8e6, WHITE, SKYBLUE, 2.4, 5.5, 1.6, 1.0);
                    self.fx.spawn_popup(ev.position_m, "ROCHE TIDAL DISRUPTION!", SKYBLUE, 24.0);
                }
                self.camera.center_m += (self.tidal.black_hole.pos_m - self.camera.center_m) * 0.06;
            }
            Mode::Boxing => {
                if self.boxing.contacts_resolved > self.prev_boxing_contacts {
                    self.prev_boxing_contacts = self.boxing.contacts_resolved;
                    audio.play_sfx(SfxKind::BoxingPunch, 0.0);
                    self.fx.add_shake(11.0);
                    self.fx.trigger_hitstop(0.04, GOLD, 0.25);
                    let mid = (self.boxing.player.pos + self.boxing.opponent.pos) * 0.5;
                    self.fx.spawn_ring(mid, 6.0, 74.0, 0.35, 3.0, GOLD);
                    self.fx.spawn_burst(mid, V2::default(), 48, 25.0, 140.0, GOLD, MAGENTA, 2.2, 4.8, 0.55, 0.0);
                    self.fx.register_combo_hit(mid, "KAMEHAMEHA HIT!".into(), GOLD);
                }
                if self.boxing.memetic_pulses_landed > self.prev_boxing_pulses {
                    self.prev_boxing_pulses = self.boxing.memetic_pulses_landed;
                    audio.play_sfx(SfxKind::MemeticPulse, 0.0);
                    self.fx.add_shake(8.0);
                    self.fx.spawn_ring(self.boxing.player.pos, 10.0, 130.0, 0.55, 3.2, Color::new(0.28, 1.0, 0.85, 1.0));
                    self.fx.spawn_popup(self.boxing.opponent.pos, "PATRICIA TRIE SYNC!", Color::new(0.32, 1.0, 0.88, 1.0), 19.0);
                }
                // Ambient SwarmErode corrosive pixel trail
                if self.boxing.player.form == MorphForm::SwarmErode {
                    self.fx.spawn_burst(self.boxing.player.pos, self.boxing.player.vel * 0.3, 2, 12.0, 48.0, Color::new(0.25, 1.0, 0.62, 0.9), VIOLET, 2.0, 3.5, 0.4, 0.0);
                }
                let target = (self.boxing.player.pos + self.boxing.opponent.pos) * 0.5;
                self.camera.center_m += (target - self.camera.center_m) * 0.12;
            }
        }
    }

    fn paint_intercept(&self, atlas: &SpriteAtlas, audio: &AudioTelemetry) {
        let anim = ((self.fx.time_s * 8.0) as usize) % ANIM_FRAMES;
        let kick = audio.kick_env;
        let player = &self.intercept.player;
        let foe = &self.intercept.opponent;
        let a = self.screen(player.pos_m);
        let b = self.screen(foe.pos_m);

        // Shield deflection rings (pulsing subtly with darksynth kick)
        let shield_player = (player.cross_section_radius_m / self.camera.metres_per_pixel.0) as f32;
        let shield_foe = (foe.cross_section_radius_m / self.camera.metres_per_pixel.0) as f32;
        let p_ratio = (player.shield_energy_j / player.shield_capacity_j).clamp(0.0, 1.0) as f32;
        let e_ratio = (foe.shield_energy_j / foe.shield_capacity_j).clamp(0.0, 1.0) as f32;

        if player.alive() {
            let sr = shield_player.max(26.0) + kick * 3.0;
            // Clear aiming sight from player ship toward cursor + crisp cyan crosshair
            let aim = vec2(player.facing_rad.cos() as f32, player.facing_rad.sin() as f32);
            let mouse_v = vec2(mouse_position().0, mouse_position().1);
            let sight_len = if self.manual_aim { 180.0 } else { (mouse_v - a).length().clamp(60.0, 520.0) };
            let steps = (sight_len / 14.0).ceil().min(40.0) as usize;
            for s in 2..steps {
                if s % 2 == 1 { continue; }
                let t0 = s as f32 / steps.max(1) as f32;
                let t1 = (s as f32 + 0.6) / steps.max(1) as f32;
                draw_line(
                    a.x + aim.x * sight_len * t0,
                    a.y + aim.y * sight_len * t0,
                    a.x + aim.x * sight_len * t1,
                    a.y + aim.y * sight_len * t1,
                    1.4,
                    Color::new(0.28, 0.96, 1.0, 0.42 + kick * 0.16),
                );
            }
            if !self.manual_aim {
                let cr = 9.0 + kick * 2.0;
                draw_circle_lines(mouse_v.x, mouse_v.y, cr, 1.5, Color::new(0.32, 0.96, 1.0, 0.80));
                draw_line(mouse_v.x - cr - 4.0, mouse_v.y, mouse_v.x - 4.0, mouse_v.y, 1.5, SKYBLUE);
                draw_line(mouse_v.x + 4.0, mouse_v.y, mouse_v.x + cr + 4.0, mouse_v.y, 1.5, SKYBLUE);
                draw_line(mouse_v.x, mouse_v.y - cr - 4.0, mouse_v.x, mouse_v.y - 4.0, 1.5, SKYBLUE);
                draw_line(mouse_v.x, mouse_v.y + 4.0, mouse_v.x, mouse_v.y + cr + 4.0, 1.5, SKYBLUE);
            }
            draw_circle(a.x, a.y, sr, Color::new(0.14, 0.72, 1.0, 0.10 * p_ratio));
            draw_circle_lines(a.x, a.y, sr, 1.8, Color::new(0.28, 0.92, 1.0, 0.45 + 0.55 * p_ratio));
            let tint = if self.player_flash_s > 0.0 { RED } else { WHITE };
            let p_rot = if is_upright_monster(self.cast.player_sprite) {
                (self.fx.time_s * 1.2).sin() * 0.06
            } else {
                player.facing_rad as f32
            };
            atlas.draw_monster(self.cast.player_sprite, anim, a, 68.0, p_rot, tint);
            // Crisp "YOU" chevron tag above player craft
            draw_rectangle(a.x - 20.0, a.y - 48.0, 40.0, 15.0, Color::new(0.02, 0.06, 0.14, 0.88));
            draw_rectangle_lines(a.x - 20.0, a.y - 48.0, 40.0, 15.0, 1.0, SKYBLUE);
            draw_text("YOU", a.x - 13.0, a.y - 36.5, 13.0, SKYBLUE);
            // Compact player shield bar underneath
            draw_rectangle(a.x - 28.0, a.y + 36.0, 56.0, 5.0, Color::new(0.04, 0.04, 0.10, 0.9));
            draw_rectangle(a.x - 28.0, a.y + 36.0, 56.0 * p_ratio, 5.0, SKYBLUE);
        }

        // Boss Monster flagship + Predictive 0.72c Lead Reticle & Off-Screen Edge Arrow!
        if foe.alive() {
            let sr = shield_foe.max(38.0) + kick * 4.5;
            let boss_col = Color::new(self.cast.boss_tint[0], self.cast.boss_tint[1], self.cast.boss_tint[2], 1.0);
            draw_circle(b.x, b.y, sr, Color::new(boss_col.r, boss_col.g, boss_col.b, 0.12 * e_ratio));
            draw_circle_lines(b.x, b.y, sr, 2.0, Color::new(boss_col.r, boss_col.g, boss_col.b, 0.4 + 0.6 * e_ratio));
            let boss_rot = if is_upright_monster(self.cast.boss_sprite) {
                (self.fx.time_s * 1.4).sin() * 0.08
            } else {
                foe.facing_rad as f32
            };
            let tint = if self.boss_flash_s > 0.0 { Color::new(1.0, 0.95, 0.75, 1.0) } else { WHITE };
            atlas.draw_monster(self.cast.boss_sprite, anim, b, 92.0 + kick * 6.0, boss_rot, tint);
            // Predictive relativistic lead pip showing where to aim for 0.72c intercept!
            let rel_dist = (foe.pos_m - player.pos_m).len();
            let t_flight = (rel_dist / (0.72 * C_SI)).min(4.0);
            let lead_world = foe.pos_m + (foe.vel_m_s - player.vel_m_s) * t_flight;
            let lead_px = self.screen(lead_world);
            if (lead_px - b).length() > 14.0 {
                draw_line(b.x, b.y, lead_px.x, lead_px.y, 1.0, Color::new(1.0, 0.85, 0.30, 0.45));
                draw_circle_lines(lead_px.x, lead_px.y, 10.0 + kick * 2.0, 1.6, GOLD);
                draw_text("LEAD", lead_px.x + 12.0, lead_px.y + 4.0, 12.0, GOLD);
            }
            // Off-screen boss pointer if boss drifts outside screen bounds
            let sw = screen_width();
            let sh = screen_height();
            if b.x < 36.0 || b.x > sw - 36.0 || b.y < 140.0 || b.y > sh - 70.0 {
                let dir = (b - vec2(sw * 0.5, sh * 0.5)).normalize_or_zero();
                let edge = vec2(
                    (sw * 0.5 + dir.x * (sw * 0.44)).clamp(48.0, sw - 48.0),
                    (sh * 0.5 + dir.y * (sh * 0.38)).clamp(152.0, sh - 84.0),
                );
                let perp = vec2(-dir.y, dir.x);
                draw_triangle(edge + dir * 12.0, edge - dir * 8.0 + perp * 7.0, edge - dir * 8.0 - perp * 7.0, MAGENTA);
                draw_text(&format!("BOSS {:.0}Mm", rel_dist / 1e6), edge.x - 28.0, edge.y + 20.0, 12.5, GOLD);
            }
            // Compact floating boss HP bar directly below sprite
            let bw = 82.0;
            draw_rectangle(b.x - bw * 0.5, b.y + 48.0, bw, 6.0, Color::new(0.05, 0.04, 0.10, 0.9));
            draw_rectangle(b.x - bw * 0.5, b.y + 48.0, bw * e_ratio, 6.0, MAGENTA);
            draw_rectangle_lines(b.x - bw * 0.5, b.y + 48.0, bw, 6.0, 1.0, GOLD);
        }

        // Animated pixel-art enemy escorts
        for (idx, escort) in self.intercept.escorts.iter().enumerate() {
            let craft = &escort.craft;
            let pos = self.screen(craft.pos_m);
            if craft.alive() {
                let er = (craft.shield_energy_j / craft.shield_capacity_j).clamp(0.0, 1.0) as f32;
                let rad = (craft.cross_section_radius_m / self.camera.metres_per_pixel.0) as f32;
                draw_circle_lines(pos.x, pos.y, rad.max(20.0), 1.3, Color::new(1.0, 0.45, 0.25, 0.35 + 0.55 * er));
                let ef = (anim + idx) % ANIM_FRAMES;
                let erot = if is_upright_monster(self.cast.escort_sprite) {
                    (self.fx.time_s * 1.8 + idx as f32).sin() * 0.07
                } else {
                    craft.facing_rad as f32
                };
                atlas.draw_monster(self.cast.escort_sprite, ef, pos, 46.0, erot, WHITE);
            } else {
                draw_circle_lines(pos.x, pos.y, 10.0, 1.0, Color::new(0.35, 0.35, 0.42, 0.45));
            }
        }

        // Retarded Light-Cone Observation Ghost
        if let Some((apparent, delay)) = self.intercept.apparent_opponent() {
            let ghost = self.screen(apparent);
            draw_circle_lines(ghost.x, ghost.y, 15.0 + kick * 2.5, 1.8, GOLD);
            draw_line(ghost.x, ghost.y, b.x, b.y, 1.2, Color::new(1.0, 0.86, 0.38, 0.50));
            draw_text(&format!("LIGHT-CONE T-{delay:.2}s"), ghost.x + 18.0, ghost.y + 5.0, 13.5, GOLD);
        }

        // Blazing Doppler Relativistic RKM Plasma Bolts
        for round in &self.intercept.rounds {
            let p = self.screen(round.pos_m);
            let tail = self.screen(round.pos_m - round.vel_m_s * 0.075);
            let heavy = round.mass_kg > 3.5;
            let (outer, core) = if round.is_player {
                if heavy {
                    (GOLD, WHITE)
                } else {
                    (Color::new(0.22, 0.94, 1.0, 1.0), WHITE)
                }
            } else {
                (MAGENTA, Color::new(1.0, 0.82, 0.86, 1.0))
            };
            draw_line(tail.x, tail.y, p.x, p.y, if heavy { 6.5 } else { 4.0 }, Color::new(outer.r, outer.g, outer.b, 0.45));
            draw_line(tail.x, tail.y, p.x, p.y, if heavy { 3.2 } else { 2.0 }, outer);
            let sz = if heavy { 6.0 } else { 4.0 };
            draw_rectangle(p.x - sz * 0.5, p.y - sz * 0.5, sz, sz, core);
        }

        if can_enter_contact_boxing(&self.intercept) {
            let bw = 490.0_f32.min(screen_width() - 40.0);
            let bx = (screen_width() - bw) * 0.5;
            let by = screen_height() - 94.0;
            draw_arcade_panel(bx, by, bw, 36.0, GOLD, 0.94);
            draw_text(
                "VELOCITY MATCHED - PRESS 7 FOR CLOSE-CONTACT M3 BOXING!",
                bx + 14.0,
                by + 23.0,
                16.0,
                GOLD,
            );
        }
        if !foe.alive() && self.intercept.escorts.iter().all(|e| !e.craft.alive()) {
            let bw = 440.0_f32.min(screen_width() - 40.0);
            let bx = (screen_width() - bw) * 0.5;
            let by = screen_height() * 0.78;
            draw_arcade_panel(bx, by, bw, 52.0, SKYBLUE, 0.95);
            draw_text("VICTORY // HOSTILE FLEET SHATTERED", bx + 20.0, by + 25.0, 20.0, SKYBLUE);
            draw_text("PRESS TAB OR 3 TO RETURN & CLAIM CAMPAIGN REWARD", bx + 20.0, by + 44.0, 13.5, GOLD);
        } else if !player.alive() {
            let bw = 420.0_f32.min(screen_width() - 40.0);
            let bx = (screen_width() - bw) * 0.5;
            let by = screen_height() * 0.78;
            draw_arcade_panel(bx, by, bw, 52.0, RED, 0.95);
            draw_text("DEFEAT // PLAYER SHIELD COLLAPSED", bx + 22.0, by + 25.0, 20.0, RED);
            draw_text("PRESS R TO RETRY OR TAB TO WITHDRAW", bx + 22.0, by + 44.0, 14.0, LIGHTGRAY);
        }
    }

    fn paint_tidal(&self, audio: &AudioTelemetry) {
        let b = &self.tidal.black_hole;
        let star = &self.tidal.white_dwarf;
        let bh = self.screen(b.pos_m);
        let bh_solar = b.mass_kg / SOLAR_MASS_KG;
        let wd_solar = star.mass_kg / SOLAR_MASS_KG;

        draw_pixel_black_hole(bh, 26.0, self.fx.time_s, audio.kick_env);
        draw_text(
            &format!("{bh_solar:.1} M_SUN BLACK HOLE"),
            bh.x + 38.0,
            bh.y + 6.0,
            16.5,
            GOLD,
        );

        let white = self.screen(star.pos_m);
        let q = blighted_galaxy::physics::near_side_tidal_ratio_si(b, star).unwrap_or(0.0);
        if self.tidal.disruption.is_none() {
            let dir = (bh - white).normalize_or_zero();
            draw_pixel_white_dwarf(white, 17.0, q, dir, self.fx.time_s);
            draw_text(
                &format!("{wd_solar:.2} M_SUN WHITE DWARF"),
                white.x + 24.0,
                white.y + 6.0,
                16.0,
                WHITE,
            );
            // Tidal gravity bridge indicator line + clear Roche Disruption Stress Gauge!
            draw_line(
                white.x,
                white.y,
                bh.x,
                bh.y,
                1.4,
                Color::new(0.45, 0.85, 1.0, (0.24 + q as f32 * 0.6).min(0.85)),
            );
            let sw = screen_width();
            let sh = screen_height();
            let gw = 360.0_f32.min(sw - 340.0).max(220.0);
            let gx = ((sw - gw) * 0.5).max(316.0);
            let gy = sh - 102.0;
            let q_frac = (q as f32).clamp(0.0, 1.0);
            draw_arcade_panel(gx, gy, gw, 38.0, if q_frac > 0.65 { MAGENTA } else { GOLD }, 0.90);
            draw_text(
                &format!("ROCHE TIDAL STRESS q = {:.3} / 1.00  |  TUGS LEFT: {}", q, self.tidal_tug_budget),
                gx + 10.0,
                gy + 16.0,
                13.0,
                GOLD,
            );
            draw_rectangle(gx + 10.0, gy + 22.0, gw - 20.0, 9.0, Color::new(0.05, 0.06, 0.12, 0.95));
            draw_rectangle(
                gx + 10.0,
                gy + 22.0,
                (gw - 20.0) * q_frac,
                9.0,
                lerp_color(SKYBLUE, MAGENTA, q_frac),
            );
            draw_rectangle_lines(gx + 10.0, gy + 22.0, gw - 20.0, 9.0, 1.0, WHITE);
        } else {
            let event = self.tidal.disruption.unwrap();
            let locus = self.screen(event.position_m);
            draw_circle_lines(
                locus.x,
                locus.y,
                (self.tidal.time_s - event.time_s).max(0.0) as f32 * 22.0 + 18.0,
                2.0,
                Color::new(1.0, 0.35, 0.65, 0.65),
            );
            for (i, fragment) in self.tidal.fragments.iter().enumerate() {
                let p = self.screen(fragment.pos_m);
                if p.x > 0.0 && p.y > 0.0 && p.x < screen_width() && p.y < screen_height() {
                    let speed_u = ((fragment.vel_m_s.len() / 2.5e6) as f32).clamp(0.0, 1.0);
                    let col = lerp_color(
                        Color::new(0.35, 0.88, 1.0, 0.95),
                        Color::new(1.0, 0.35, 0.72, 0.98),
                        speed_u,
                    );
                    let sz = if i % 4 == 0 { 5.0 } else { 3.5 };
                    draw_rectangle((p.x * 0.5).round() * 2.0, (p.y * 0.5).round() * 2.0, sz, sz, col);
                }
            }
        }
    }

    fn paint_morph_duelist(
        &self,
        atlas: &SpriteAtlas,
        d: &MorphDuelist,
        is_player: bool,
        base_color: Color,
        label: &str,
        audio: &AudioTelemetry,
    ) {
        let p = self.screen(d.pos);
        let stats = d.stats();
        let px_per_m = (1.0 / self.camera.metres_per_pixel.0) as f32;
        let r = (stats.body_radius_m as f32 * px_per_m).max(16.0);
        let h = vec2(d.facing_rad.cos() as f32, d.facing_rad.sin() as f32);
        let anim = ((self.fx.time_s * 10.0) as usize) % ANIM_FRAMES;
        let kick = audio.kick_env;

        // Form-specific pixel-physics aura
        match d.form {
            MorphForm::SwarmErode => {
                let cloud_r = stats.erode_radius_m as f32 * px_per_m;
                draw_circle(p.x, p.y, cloud_r, Color::new(0.42, 0.95, 0.65, 0.11 + kick * 0.05));
                draw_circle_lines(p.x, p.y, cloud_r, 1.8, Color::new(0.32, 1.0, 0.72, 0.70));
            }
            MorphForm::AegisGuard => {
                draw_poly_lines(p.x, p.y, 6, r * 1.55 + kick * 3.0, d.facing_rad.to_degrees() as f32, 2.8, GOLD);
            }
            MorphForm::StrikerLimb => {
                let reach = (stats.strike_reach_m as f32 * px_per_m).min(96.0);
                draw_line(p.x, p.y, p.x + h.x * reach, p.y + h.y * reach, 3.0, Color::new(1.0, 0.85, 0.30, 0.48));
                draw_circle_lines(p.x + h.x * reach, p.y + h.y * reach, 5.5, 1.8, GOLD);
            }
            MorphForm::SingularityCore => {
                draw_circle_lines(p.x, p.y, r * 1.65 + kick * 4.0, 2.4, MAGENTA);
                draw_circle_lines(p.x, p.y, r * 1.35, 1.6, GOLD);
            }
            MorphForm::Streamlined => {
                draw_circle_lines(p.x, p.y, r * 1.25 + kick * 2.0, 1.4, base_color);
            }
        }

        // Crisp 48x48 SNES animated transhuman morph sprite!
        let sprite_sz = (r * 3.4).clamp(56.0, 82.0);
        atlas.draw_morph(d.form, is_player, anim, p, sprite_sz, d.facing_rad as f32, WHITE);
        if is_player {
            draw_rectangle(p.x - 20.0, p.y - sprite_sz * 0.56 - 16.0, 40.0, 15.0, Color::new(0.02, 0.06, 0.14, 0.88));
            draw_rectangle_lines(p.x - 20.0, p.y - sprite_sz * 0.56 - 16.0, 40.0, 15.0, 1.0, SKYBLUE);
            draw_text("YOU", p.x - 13.0, p.y - sprite_sz * 0.56 - 4.5, 13.0, SKYBLUE);
        }

        // Place fighter name + mass bar BELOW fighter so it never collides with top banners!
        let mass_u = (d.mass_kg / d.max_mass_kg).clamp(0.0, 1.0) as f32;
        let bar_y = p.y + sprite_sz * 0.46;
        draw_rectangle(p.x - 32.0, bar_y, 64.0, 5.0, Color::new(0.04, 0.04, 0.10, 0.9));
        draw_rectangle(p.x - 32.0, bar_y, 64.0 * mass_u, 5.0, base_color);
        draw_text(label, p.x - 42.0, bar_y + 18.0, 13.0, base_color);
        draw_text(d.form.label(), p.x - 42.0, bar_y + 31.0, 12.0, GOLD);
    }

    fn paint_boxing(&self, atlas: &SpriteAtlas, audio: &AudioTelemetry) {
        let kick = audio.kick_env;
        let top_left = self.screen(V2::new(-ARENA_HALF_EXTENT_M, -ARENA_HALF_EXTENT_M));
        let bot_right = self.screen(V2::new(ARENA_HALF_EXTENT_M, ARENA_HALF_EXTENT_M));
        let border = lerp_color(Color::new(0.28, 0.85, 1.0, 0.72), MAGENTA, kick * 0.55);
        draw_rectangle_lines(
            top_left.x,
            top_left.y,
            bot_right.x - top_left.x,
            bot_right.y - top_left.y,
            2.2,
            border,
        );
        let cell = self.boxing.grid.cell_size;
        let mut g = -ARENA_HALF_EXTENT_M;
        let grid_col = Color::new(0.52, 0.22, 0.88, 0.14 + kick * 0.08);
        while g <= ARENA_HALF_EXTENT_M {
            let a = self.screen(V2::new(g, -ARENA_HALF_EXTENT_M));
            let b = self.screen(V2::new(g, ARENA_HALF_EXTENT_M));
            draw_line(a.x, a.y, b.x, b.y, 0.9, grid_col);
            let c = self.screen(V2::new(-ARENA_HALF_EXTENT_M, g));
            let d = self.screen(V2::new(ARENA_HALF_EXTENT_M, g));
            draw_line(c.x, c.y, d.x, d.y, 0.9, grid_col);
            g += cell;
        }

        let px_per_m = (1.0 / self.camera.metres_per_pixel.0) as f32;
        for pulse in &self.boxing.pulses {
            let p = self.screen(pulse.origin);
            let alpha = (1.0 - pulse.age_s / 0.45).clamp(0.0, 1.0) as f32;
            let tone = if pulse.from_player {
                Color::new(0.32, 0.98, 1.0, alpha)
            } else {
                Color::new(1.0, 0.25, 0.78, alpha)
            };
            draw_circle_lines(p.x, p.y, pulse.radius_m as f32 * px_per_m, 3.0, tone);
            draw_circle_lines(p.x, p.y, (pulse.radius_m as f32 * px_per_m - 6.0).max(1.0), 1.4, Color::new(1.0, 1.0, 1.0, alpha * 0.7));
        }

        for strike in &self.boxing.strikes {
            let a = self.screen(strike.start);
            let b = self.screen(strike.end);
            let alpha = (1.0 - strike.age_s / 0.28).clamp(0.0, 1.0) as f32;
            let tone = if strike.hit {
                Color::new(1.0, 0.90, 0.28, alpha)
            } else if strike.from_player {
                Color::new(0.28, 0.92, 1.0, alpha)
            } else {
                Color::new(1.0, 0.30, 0.45, alpha)
            };
            draw_line(a.x, a.y, b.x, b.y, 7.0, Color::new(tone.r, tone.g, tone.b, alpha * 0.45));
            draw_line(a.x, a.y, b.x, b.y, 3.2, tone);
            draw_circle_lines(b.x, b.y, strike.radius_m as f32 * px_per_m, 2.2, tone);
        }

        for spark in &self.boxing.sparks {
            let p = self.screen(spark.pos);
            let alpha = (1.0 - spark.age_s / 0.35).clamp(0.0, 1.0) as f32;
            let r = (10.0 + spark.age_s as f32 * 70.0) * spark.intensity as f32;
            draw_circle_lines(p.x, p.y, r, 2.4, Color::new(1.0, 0.92, 0.45, alpha));
        }

        self.paint_morph_duelist(atlas, &self.boxing.player, true, SKYBLUE, self.cast.boxing_player_title, audio);
        self.paint_morph_duelist(atlas, &self.boxing.opponent, false, ORANGE, self.cast.boxing_enemy_title, audio);

        match self.boxing.outcome() {
            TacticalOutcome::Victory => {
                let bw = 500.0_f32.min(screen_width() - 40.0);
                let bx = (screen_width() - bw) * 0.5;
                let by = screen_height() * 0.78;
                draw_arcade_panel(bx, by, bw, 46.0, SKYBLUE, 0.95);
                draw_text("OPPONENT COHERENCE BROKEN - TAB TO LOG TRIE CONTACT", bx + 16.0, by + 29.0, 16.0, SKYBLUE);
            }
            TacticalOutcome::Defeat => {
                let bw = 460.0_f32.min(screen_width() - 40.0);
                let bx = (screen_width() - bw) * 0.5;
                let by = screen_height() * 0.78;
                draw_arcade_panel(bx, by, bw, 46.0, RED, 0.95);
                draw_text("CHASSIS COHERENCE LOST - R RETRY OR TAB WITHDRAW", bx + 16.0, by + 29.0, 16.0, RED);
            }
            TacticalOutcome::Withdrawn => {}
        }
    }

    fn draw_combat_hud(&self, atlas: &SpriteAtlas, audio: &AudioTelemetry) {
        let sw = screen_width();
        let sh = screen_height();
        let anim = ((self.fx.time_s * 6.0) as usize) % ANIM_FRAMES;

        // 1. TOP-LEFT COMPACT UNIFIED HEADER PANEL (never overlaps right HUD!)
        let right_w = (sw * 0.27).clamp(278.0, 322.0);
        let top_w = (sw - right_w - 36.0).clamp(420.0, 740.0);
        let top_h = if self.mission_name.is_some() { 142.0 } else { 108.0 };
        let header_border = lerp_color(SKYBLUE, MAGENTA, audio.kick_env * 0.5);
        draw_arcade_panel(12.0, 10.0, top_w, top_h, header_border, 0.91);

        let mode_title = match self.mode {
            Mode::Intercept if self.mission_profile.is_some_and(|p| p.kind == TacticalKind::GufDefense) => {
                "4 // GUF RELAY INTERCEPTION - DEFEND WORLD"
            }
            Mode::Intercept if self.mission_profile.is_some_and(|p| p.kind == TacticalKind::ConvoyEscort) => {
                "5 // CONVOY ESCORT - REPEL BANDIT RAIDERS"
            }
            Mode::Intercept if self.mission_profile.is_some_and(|p| p.kind == TacticalKind::HaloStrike) => {
                "6 // HALO STRIKE - 0.76c SIEGE BREACH"
            }
            Mode::Intercept => "1 // RELATIVISTIC FLEET INTERCEPT - ARCADE PIXEL PHYSICS",
            Mode::Tidal => "2 // WHITE-DWARF TIDAL INTERDICTION - STELLAR REMNANT",
            Mode::Boxing => "7 // M3 TRANSHUMAN CLOSE-CONTACT BOXING - MORPHOGENESIS",
        };
        draw_text(
            &clip_str(mode_title, top_w - 22.0, 18.0),
            22.0,
            34.0,
            18.0,
            SKYBLUE,
        );

        let controls_line = match self.mode {
            Mode::Boxing => "WASD MOVE | LMB/SPACE STRIKE | RMB/F MEMETIC PULSE | 1-5 MORPH FORM | TAB GALAXY",
            Mode::Tidal => "A PULL DWARF INTO BH (SHRED!) | D PUSH OUTWARD | Q/E TIME SPEED | TAB GALAXY",
            Mode::Intercept => "WASD MOVE | MOUSE AIM | LMB/SPACE FIRE | RMB/SHIFT BOOST | F EMP | 4/5/6 WEAPON | TAB GALAXY",
        };
        draw_text(
            &clip_str(controls_line, top_w - 22.0, 13.5),
            22.0,
            56.0,
            13.5,
            LIGHTGRAY,
        );

        let clock_line = format!(
            "SIM {:.2}x | TIME {:7.2}s | COMBO x{} | R RESET | ESC QUIT",
            self.sim_rate,
            self.current_time(),
            self.fx.combo_count.max(1)
        );
        draw_text(&clip_str(&clock_line, top_w - 22.0, 14.5), 22.0, 77.0, 14.5, GOLD);

        draw_text(
            &clip_str(
                "SI kinematics + Newtonian gravity // exotic shields, morphogenesis & breakup are game rules",
                top_w - 22.0,
                12.5,
            ),
            22.0,
            96.0,
            12.5,
            Color::new(0.62, 0.70, 0.80, 0.9),
        );

        if let Some(site) = self.mission_name {
            let status = match self.tactical_outcome() {
                TacticalOutcome::Victory => "OBJECTIVE COMPLETE",
                TacticalOutcome::Defeat => "SHIP / CHASSIS LOST",
                TacticalOutcome::Withdrawn => "ACTIVE ENGAGEMENT",
            };
            let banner = format!("CAMPAIGN: {site} // {status}");
            draw_text(&clip_str(&banner, top_w - 22.0, 15.0), 22.0, 119.0, 15.0, GOLD);
            let sub = if let Some(p) = self.mission_profile {
                if self.mode == Mode::Intercept {
                    format!(
                        "BOSS: {} | ESCORTS {} | OPP SHIELD {:.2e} J | FIRE {:.2}s",
                        self.cast.boss_title, p.escort_count, p.enemy_shield_j, p.enemy_fire_interval_s
                    )
                } else {
                    format!(
                        "HOLE {:.1} M_SUN | DWARF {:.2} M_SUN | TUG BURNS {} | 300s LIMIT",
                        p.hole_mass_solar, p.dwarf_mass_solar, self.tidal_tug_budget
                    )
                }
            } else if self.mode == Mode::Boxing {
                "CLOSE-CONTACT MORPH DUEL // MEMETIC PULSES FEED PATRICIA TRIE ON DEBRIEF".into()
            } else {
                format!("BESTIARY BOSS DUEL // TARGET: {}", self.cast.boss_title)
            };
            draw_text(&clip_str(&sub, top_w - 22.0, 13.0), 22.0, 138.0, 13.0, SKYBLUE);
        }

        // 2. TOP-RIGHT LIVE DARKSYNTH EQ + BOSS PORTRAIT & OVERDRIVE PANEL (always fits!)
        let rx = sw - right_w - 12.0;
        draw_synth_hud_bar(rx, 10.0, right_w, 68.0, audio);

        let card_y = 86.0;
        let card_h = 114.0;
        draw_arcade_panel(rx, card_y, right_w, card_h, MAGENTA, 0.90);
        // Animated pixel-art boss portrait badge
        atlas.draw_monster(
            self.cast.boss_sprite,
            anim,
            vec2(rx + 42.0, card_y + 44.0),
            62.0,
            0.0,
            WHITE,
        );
        let bx = rx + 82.0;
        let bw = right_w - 92.0;
        draw_text(&clip_str(self.cast.boss_title, bw, 13.5), bx, card_y + 20.0, 13.5, GOLD);
        draw_text(
            &clip_str(self.cast.boss_sprite.lore().tier, bw, 12.0),
            bx,
            card_y + 36.0,
            12.0,
            MAGENTA,
        );

        match self.mode {
            Mode::Intercept => {
                let active = self.intercept.escorts.iter().filter(|e| e.craft.alive()).count()
                    + usize::from(self.intercept.opponent.alive());
                let total = 1 + self.intercept.escorts.len();
                draw_text(&format!("FLEET: {active}/{total} LIVE"), bx, card_y + 54.0, 13.0, ORANGE);
                let arm = if let Some(p) = self.mission_profile {
                    format!(
                        "4 RKM  5 SIEGE:{}  6 FLAK:{}",
                        if p.siege_unlocked { "ON" } else { "-" },
                        if p.fan_unlocked { "ON" } else { "-" }
                    )
                } else {
                    "4 RKM  5 SIEGE:ON  6 FLAK:ON".into()
                };
                draw_text(&clip_str(&arm, bw, 12.0), bx, card_y + 70.0, 12.0, SKYBLUE);
            }
            Mode::Tidal => {
                draw_text(
                    &format!("TUG BURNS: {}", self.tidal_tug_budget),
                    bx,
                    card_y + 56.0,
                    13.5,
                    SKYBLUE,
                );
                draw_text(
                    &format!("PEAK q: {:.3}", self.tidal.peak_tidal_ratio),
                    bx,
                    card_y + 73.0,
                    13.0,
                    GOLD,
                );
            }
            Mode::Boxing => {
                draw_text(
                    &format!("OPP: {:.0} kg", self.boxing.opponent.mass_kg),
                    bx,
                    card_y + 54.0,
                    13.0,
                    ORANGE,
                );
                draw_text(
                    &format!("COH: {:.0}%", self.boxing.opponent.coherence * 100.0),
                    bx,
                    card_y + 70.0,
                    13.0,
                    MAGENTA,
                );
            }
        }
        // Overdrive / Hawking EMP Charge bar
        let oy = card_y + 84.0;
        draw_text(
            if self.fx.overdrive >= 0.45 {
                "OVERDRIVE [SHFT / F EMP READY]"
            } else {
                "OVERDRIVE CHARGE"
            },
            rx + 10.0,
            oy + 10.0,
            12.0,
            if self.fx.overdrive >= 0.45 { GOLD } else { LIGHTGRAY },
        );
        draw_rectangle(rx + 10.0, oy + 15.0, right_w - 20.0, 9.0, Color::new(0.05, 0.06, 0.14, 0.95));
        let od_col = lerp_color(SKYBLUE, MAGENTA, self.fx.overdrive);
        draw_rectangle(rx + 10.0, oy + 15.0, (right_w - 20.0) * self.fx.overdrive, 9.0, od_col);
        draw_rectangle_lines(rx + 10.0, oy + 15.0, right_w - 20.0, 9.0, 1.0, WHITE);

        // 3. LEFT COMPACT TELEMETRY STACK (dynamically fits above footer at ANY screen height!)
        let rows: Vec<(&str, String, Color)> = match self.mode {
            Mode::Intercept => {
                let p = &self.intercept.player;
                let f = &self.intercept.opponent;
                let dist = (f.pos_m - p.pos_m).len();
                let mut v = vec![
                    ("RANGE", format!("{:.0} Mm  (c-lag {:.2}s)", dist / 1e6, dist / C_SI), GOLD),
                    ("SPEED", format!("{:.4} c  (g={:.3})", p.vel_m_s.len() / C_SI, p.gamma()), SKYBLUE),
                    ("PROPER T", format!("{:.2} s", p.proper_time_s), WHITE),
                    ("PLAYER SHD", format!("{:.1}%", 100.0 * p.shield_energy_j / p.shield_capacity_j), SKYBLUE),
                    ("BOSS SHD", format!("{:.1}%", 100.0 * f.shield_energy_j / f.shield_capacity_j), MAGENTA),
                    ("WEAPON", self.intercept.player_weapon.name().into(), SKYBLUE),
                    (
                        "AMMO",
                        if self.mission_profile.is_some() {
                            format!("{} units", self.intercept.ammo_units)
                        } else {
                            "UNLIMITED".into()
                        },
                        GOLD,
                    ),
                    ("SCALE", format!("{:.0} km/px", self.camera.metres_per_pixel.0 / 1000.0), LIGHTGRAY),
                ];
                if let Some(evt) = self.intercept.last_impact() {
                    v.push(("LAST HIT", format!("{:.2e} J", evt.energy_j.0), YELLOW));
                }
                v
            }
            Mode::Tidal => {
                let b = &self.tidal.black_hole;
                let s = &self.tidal.white_dwarf;
                let dist = (b.pos_m - s.pos_m).len();
                let q = blighted_galaxy::physics::near_side_tidal_ratio_si(b, s).unwrap_or(f64::NAN);
                let mut v = vec![
                    ("SEPARATION", format!("{:.2} Mm", dist / 1e6), WHITE),
                    ("ORBIT SPD", format!("{:.1} km/s", s.vel_m_s.len() / 1000.0), SKYBLUE),
                    ("TIDAL / G", format!("{:.4}  (break >= 1)", q), GOLD),
                    ("PEAK q", format!("{:.4}", self.tidal.peak_tidal_ratio), YELLOW),
                    ("ELAPSED", format!("{:.1} s", self.tidal.time_s), LIGHTGRAY),
                    ("TOTAL MASS", format!("{:.3} M_SUN", self.tidal.total_visible_mass_kg().0 / SOLAR_MASS_KG), SKYBLUE),
                ];
                if let Some(ev) = self.tidal.disruption {
                    v.push(("DISRUPTED", format!("{:.1}s  ({} pcs)", ev.time_s, self.tidal.fragments.len()), MAGENTA));
                }
                v
            }
            Mode::Boxing => {
                let p = &self.boxing.player;
                let o = &self.boxing.opponent;
                vec![
                    ("PLAYER", p.form.label().into(), SKYBLUE),
                    ("MASS", format!("{:.0} / {:.0} kg", p.mass_kg, p.max_mass_kg), SKYBLUE),
                    ("ENERGY", format!("{:.0} MJ / {:.0} MW", p.energy_j / 1e6, p.wattage_w / 1e6), GOLD),
                    ("MATTER", format!("{:.0} / {:.0} kg", p.matter_kg, p.max_matter_kg), WHITE),
                    ("COH / HEAT", format!("{:.0}% / {:.0}%", p.coherence * 100.0, p.heat * 100.0), if p.coherence < 0.35 { RED } else { SKYBLUE }),
                    ("OPPONENT", o.form.label().into(), ORANGE),
                    ("OPP MASS", format!("{:.0} kg / COH {:.0}%", o.mass_kg, o.coherence * 100.0), ORANGE),
                    ("CONTACTS", format!("{} hits / {} memes", self.boxing.contacts_resolved, self.boxing.memetic_pulses_landed), GOLD),
                ]
            }
        };

        let max_avail = (sh - top_h - 46.0).max(96.0);
        let row_h = (max_avail / rows.len().max(1) as f32).clamp(15.5, 18.0);
        let box_h = rows.len() as f32 * row_h + 12.0;
        let box_w = 294.0_f32;
        let start_y = (sh - box_h - 30.0).max(top_h + 14.0);
        draw_arcade_panel(12.0, start_y - 6.0, box_w, box_h, Color::new(0.28, 0.52, 0.78, 0.72), 0.72);
        for (i, (label, val, col)) in rows.iter().enumerate() {
            let ry = start_y + 12.0 + i as f32 * row_h;
            draw_text(label, 20.0, ry, 13.8, Color::new(0.68, 0.76, 0.88, 0.95));
            draw_text(&clip_str(val, box_w - 116.0, 13.8), 118.0, ry, 13.8, *col);
        }

        // 3.5 CLICKABLE BOTTOM ACTION BAR (weapon / morph / tug / FX / return pills!)
        let mouse = vec2(mouse_position().0, mouse_position().1);
        for (rect, lbl, col, active) in self.combat_bar_pills() {
            let hov = rect.contains(mouse);
            let border = if hov || active { WHITE } else { col };
            draw_arcade_panel(rect.x, rect.y, rect.w, rect.h, border, if hov || active { 0.96 } else { 0.80 });
            draw_text(lbl, rect.x + 7.0, rect.y + 16.5, 12.2, if hov || active { WHITE } else { col });
        }

        // 4. CLEAN BOTTOM FOOTER (zero overlap with telemetry!)
        let footer = match self.mode {
            Mode::Intercept => "SHIELD RADII ARE FICTIONAL DEFENSE ENVELOPES // SHIP & MONSTER SPRITES SCALED FOR ARCADE READABILITY",
            Mode::Tidal => "NEAR-SIDE TIDAL ACCELERATION / SELF-GRAVITY // BREAKUP GATE AT q >= 1.0 (BALLISTIC/SPH PROXY)",
            Mode::Boxing => "M3 MORPHOGENESIS // UNIFORM-GRID BROAD-PHASE + SWEPT CIRCLE/AABB COLLISION + ENERGY-LIMITED REGEN",
        };
        draw_rectangle(0.0, sh - 24.0, sw, 24.0, Color::new(0.01, 0.014, 0.03, 0.85));
        draw_text(&clip_str(footer, sw - 28.0, 13.0), 14.0, sh - 7.0, 13.0, Color::new(0.62, 0.70, 0.82, 0.92));
    }

    /// Synchronize multi-threaded dynamic point lights, physical 2D shock wave fronts,
    /// spacetime ripples, and dynamically lit plasma sparks for all combat modes.
    fn sync_combat_fx(&self, combat_fx: &mut ThreadedFxRenderer, dt_s: f32) {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let shake = self.fx.shake_offset();
        let to_norm = |world: V2| -> (f32, f32) {
            let p = self.camera.screen_of(world, sw as f64, sh as f64);
            (((p.x as f32 + shake.x) / sw), ((p.y as f32 + shake.y) / sh))
        };

        combat_fx.core.clear_frame_sources();

        // Inject fresh physical 2D PDE wave-front rings for every newly triggered combat ShockRing!
        for r in &self.fx.rings {
            if r.age <= dt_s * 1.45 {
                let (nx, ny) = to_norm(r.pos);
                let amp = (r.end_px / 95.0).clamp(1.1, 3.2);
                let rgb = [r.color.r, r.color.g, r.color.b];
                combat_fx.core.waves.inject_ring_wave(nx, ny, 5.5, 2.2, amp, rgb);
                combat_fx.core.spawn_lit_burst(
                    nx,
                    ny,
                    0.0,
                    0.0,
                    28,
                    0.06,
                    0.28,
                    rgb,
                    3.2,
                    1.2,
                    0.42,
                    0.55,
                );
            }
        }

        match self.mode {
            Mode::Intercept => {
                // Player thruster / Magneto-Overdrive dynamic light
                if self.intercept.player.alive() {
                    let (pnx, pny) = to_norm(self.intercept.player.pos_m);
                    combat_fx.core.add_light(PointLight {
                        nx: pnx,
                        ny: pny,
                        radius: if self.boosting { 0.25 } else { 0.17 },
                        intensity: if self.boosting { 1.45 } else { 0.85 },
                        color: if self.boosting { [1.0, 0.28, 0.86] } else { [0.28, 0.84, 1.0] },
                    });
                }
                // Boss monster glow & kugelblitz spacetime curvature well!
                if self.intercept.opponent.alive() {
                    let (bnx, bny) = to_norm(self.intercept.opponent.pos_m);
                    let bt = self.cast.boss_tint;
                    combat_fx.core.add_light(PointLight {
                        nx: bnx,
                        ny: bny,
                        radius: 0.26,
                        intensity: 1.25 + self.boss_flash_s * 3.0,
                        color: [bt[0].max(0.35), bt[1].max(0.25), bt[2].max(0.45)],
                    });
                    combat_fx.core.add_gravity_well(GravityWell {
                        nx: bnx,
                        ny: bny,
                        strength: 0.032,
                        spin: 0.65,
                        core_r: 0.048,
                    });
                    let ph = self.fx.time_s * 5.2;
                    combat_fx.core.spacetime.push_gw_state(
                        dt_s,
                        bnx,
                        bny,
                        ph.cos() * 0.62,
                        ph.sin() * 0.62,
                        5.2,
                    );
                    if combat_fx.core.waves.sim_time_s < 0.04 {
                        combat_fx.core.waves.inject_ring_wave(
                            bnx,
                            bny,
                            8.0,
                            2.4,
                            2.4,
                            [bt[0].max(0.45), bt[1].max(0.30), bt[2].max(0.60)],
                        );
                    }
                    if combat_fx.core.particles.len() < 260 {
                        combat_fx.core.spawn_orbital_sparks(
                            bnx,
                            bny,
                            0.045,
                            0.18,
                            0.11,
                            6,
                            [bt[0].max(0.4), bt[1].max(0.3), bt[2].max(0.5)],
                        );
                    }
                }
                // Escort & live RKM / Siege projectile point lights!
                for esc in &self.intercept.escorts {
                    if esc.craft.alive() {
                        let (enx, eny) = to_norm(esc.craft.pos_m);
                        combat_fx.core.add_light(PointLight {
                            nx: enx,
                            ny: eny,
                            radius: 0.12,
                            intensity: 0.45,
                            color: [1.0, 0.36, 0.22],
                        });
                    }
                }
                for round in self.intercept.rounds.iter().take(24) {
                    let (rnx, rny) = to_norm(round.pos_m);
                    let col = if round.is_player { [0.42, 0.92, 1.0] } else { [1.0, 0.34, 0.48] };
                    combat_fx.core.add_light(PointLight {
                        nx: rnx,
                        ny: rny,
                        radius: 0.11,
                        intensity: 0.62,
                        color: col,
                    });
                    // Relativistic projectile Cherenkov / shock wake in the 2D wave PDE!
                    combat_fx.core.waves.inject_shock(rnx, rny, 1.8, 0.35, col);
                }
            }
            Mode::Tidal => {
                let (bnx, bny) = to_norm(self.tidal.black_hole.pos_m);
                let (wnx, wny) = to_norm(self.tidal.white_dwarf.pos_m);
                // Deep Kerr black hole curvature well + white dwarf companion well
                combat_fx.core.add_gravity_well(GravityWell {
                    nx: bnx,
                    ny: bny,
                    strength: 0.062,
                    spin: 0.88,
                    core_r: 0.048,
                });
                combat_fx.core.add_gravity_well(GravityWell {
                    nx: wnx,
                    ny: wny,
                    strength: 0.022,
                    spin: 0.15,
                    core_r: 0.036,
                });
                combat_fx.core.add_light(PointLight {
                    nx: bnx,
                    ny: bny,
                    radius: 0.28,
                    intensity: 0.88,
                    color: [1.0, 0.62, 0.24],
                });
                combat_fx.core.add_light(PointLight {
                    nx: wnx,
                    ny: wny,
                    radius: 0.22,
                    intensity: 0.78,
                    color: [0.55, 0.88, 1.0],
                });
                let ang = (self.tidal.white_dwarf.pos_m.y - self.tidal.black_hole.pos_m.y)
                    .atan2(self.tidal.white_dwarf.pos_m.x - self.tidal.black_hole.pos_m.x)
                    as f32;
                combat_fx.core.spacetime.push_gw_state(
                    dt_s,
                    bnx,
                    bny,
                    (2.0 * ang).cos() * 0.92,
                    (2.0 * ang).sin() * 0.92,
                    7.5,
                );
                if combat_fx.core.waves.sim_time_s < 0.04 {
                    combat_fx.core.waves.inject_ring_wave(bnx, bny, 9.0, 2.5, 2.2, [1.0, 0.58, 0.22]);
                    combat_fx.core.waves.inject_ring_wave(wnx, wny, 6.0, 2.0, 1.6, [0.45, 0.88, 1.0]);
                }
                if combat_fx.core.particles.len() < 320 {
                    combat_fx.core.spawn_orbital_sparks(bnx, bny, 0.075, 0.24, 0.14, 10, [1.0, 0.68, 0.26]);
                }
            }
            Mode::Boxing => {
                let cx = sw * 0.5;
                let cy = sh * 0.52;
                let scale = (sw.min(sh) * 0.34) / ARENA_HALF_EXTENT_M as f32;
                let box_norm = |w: V2| -> (f32, f32) {
                    ((cx + w.x as f32 * scale) / sw, (cy - w.y as f32 * scale) / sh)
                };
                let (pnx, pny) = box_norm(self.boxing.player.pos);
                let (onx, ony) = box_norm(self.boxing.opponent.pos);
                combat_fx.core.add_light(PointLight {
                    nx: pnx,
                    ny: pny,
                    radius: 0.22,
                    intensity: 1.05,
                    color: [0.28, 0.88, 1.0],
                });
                combat_fx.core.add_light(PointLight {
                    nx: onx,
                    ny: ony,
                    radius: 0.22,
                    intensity: 1.05,
                    color: [1.0, 0.34, 0.42],
                });
                let mid_x = 0.5 * (pnx + onx);
                let mid_y = 0.5 * (pny + ony);
                let ph = self.fx.time_s * 6.5;
                combat_fx.core.spacetime.push_gw_state(
                    dt_s,
                    mid_x,
                    mid_y,
                    ph.cos() * 0.55,
                    ph.sin() * 0.55,
                    6.5,
                );
                if combat_fx.core.waves.sim_time_s < 0.04 {
                    combat_fx.core.waves.inject_ring_wave(pnx, pny, 6.0, 2.2, 2.2, [0.28, 0.90, 1.0]);
                    combat_fx.core.waves.inject_ring_wave(onx, ony, 6.0, 2.2, 2.2, [1.0, 0.32, 0.52]);
                    combat_fx.core.spawn_lit_burst(mid_x, mid_y, 0.0, 0.0, 90, 0.06, 0.26, [0.65, 0.92, 1.0], 3.4, 1.4, 0.45, 0.0);
                }
            }
        }

        combat_fx.update_and_upload(dt_s, sw, sh);
    }

    fn draw(&self, atlas: &SpriteAtlas, audio: &AudioTelemetry, combat_fx: &ThreadedFxRenderer) {
        let sw = screen_width();
        let sh = screen_height();
        let cam_px = vec2(
            (self.camera.center_m.x / self.camera.metres_per_pixel.0) as f32 * 0.15,
            (self.camera.center_m.y / self.camera.metres_per_pixel.0) as f32 * 0.15,
        );
        let vel_c = if self.mode == Mode::Intercept {
            vec2(
                (self.intercept.player.vel_m_s.x / C_SI) as f32,
                (self.intercept.player.vel_m_s.y / C_SI) as f32,
            )
        } else {
            Vec2::ZERO
        };
        let boss_tint = Color::new(self.cast.boss_tint[0], self.cast.boss_tint[1], self.cast.boss_tint[2], 1.0);
        draw_darksynth_backdrop(cam_px, vel_c, audio, self.fx.time_s, boss_tint);

        // Multi-threaded Warped Spacetime Lattice + Dynamic Volumetric Lighting + Specular Wave Fronts!
        combat_fx.draw_backdrop_field(sw, sh);

        match self.mode {
            Mode::Intercept => self.paint_intercept(atlas, audio),
            Mode::Tidal => self.paint_tidal(audio),
            Mode::Boxing => self.paint_boxing(atlas, audio),
        }
        // Dynamically lit threaded embers + crisp pixel particles, shockwaves & HUD
        combat_fx.draw_lit_particles(sw, sh);
        self.fx.draw(&self.camera, sw, sh);
        self.draw_combat_hud(atlas, audio);
    }
}

/// Interactive 5-Campaign Selection Screen (F1).
fn draw_campaign_selector(
    selected_idx: usize,
    active_campaign: CampaignId,
    atlas: &SpriteAtlas,
    audio: &AudioTelemetry,
    time_s: f32,
) -> Option<usize> {
    let sw = screen_width();
    let sh = screen_height();
    let anim = ((time_s * 6.0) as usize) % ANIM_FRAMES;
    draw_darksynth_backdrop(vec2(time_s * 18.0, 0.0), vec2(0.06, 0.0), audio, time_s, MAGENTA);

    draw_text("BLIGHTED GALAXY // SELECT STORY CAMPAIGN (5 CANON ARCS)", 24.0, 38.0, 24.0, GOLD);
    draw_text(
        "UP/DOWN OR 1-5 SELECT  |  ENTER OR CLICK LAUNCH  |  F2 MONSTER BESTIARY  |  TAB RETURN",
        24.0,
        59.0,
        14.0,
        SKYBLUE,
    );
    draw_synth_hud_bar(sw - 318.0, 10.0, 304.0, 62.0, audio);

    let list_x = 24.0;
    let list_w = (sw * 0.45).clamp(380.0, 560.0);
    let top_y = 82.0;
    let avail_h = (sh - top_y - 26.0).max(340.0);
    let card_h = ((avail_h - 32.0) / 5.0).clamp(62.0, 118.0);
    let mouse = vec2(mouse_position().0, mouse_position().1);
    let mut clicked = None;

    for (i, id) in CampaignId::ALL.iter().enumerate() {
        let spec = id.spec();
        let cy = top_y + i as f32 * (card_h + 7.0);
        let rect = Rect::new(list_x, cy, list_w, card_h);
        let is_sel = i == selected_idx;
        let is_act = *id == active_campaign;
        let accent = Color::new(spec.accent_rgb[0], spec.accent_rgb[1], spec.accent_rgb[2], 1.0);
        let border = if is_sel { GOLD } else if rect.contains(mouse) { WHITE } else { accent };
        draw_arcade_panel(rect.x, rect.y, rect.w, rect.h, border, if is_sel { 0.95 } else { 0.80 });

        // Animated mini boss sprite icon on each card
        atlas.draw_monster(spec.flagship_boss, (anim + i) % ANIM_FRAMES, vec2(rect.x + 34.0, rect.y + card_h * 0.5), (card_h * 0.72).min(58.0), 0.0, WHITE);

        let tx = rect.x + 70.0;
        let tw = rect.w - 80.0;
        let tag = if is_act { " [ACTIVE]" } else { "" };
        draw_text(&clip_str(&format!("{}. {}{}", i + 1, spec.title, tag), tw, 15.5), tx, rect.y + 22.0, 15.5, if is_sel { GOLD } else { WHITE });
        draw_text(&clip_str(spec.era_label, tw, 12.5), tx, rect.y + 39.0, 12.5, accent);
        if card_h >= 72.0 {
            draw_text(&clip_str(spec.subtitle, tw, 12.5), tx, rect.y + 56.0, 12.5, LIGHTGRAY);
        }
        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
            clicked = Some(i);
        }
    }

    // Right-hand Spotlight Dossier for the highlighted campaign!
    let dx = list_x + list_w + 18.0;
    let dw = (sw - dx - 22.0).max(340.0);
    let dh = avail_h;
    let spec = CampaignId::ALL[selected_idx % CampaignId::ALL.len()].spec();
    let accent = Color::new(spec.accent_rgb[0], spec.accent_rgb[1], spec.accent_rgb[2], 1.0);
    draw_arcade_panel(dx, top_y, dw, dh, accent, 0.92);

    draw_text(&clip_str(spec.title, dw - 24.0, 21.0), dx + 14.0, top_y + 30.0, 21.0, GOLD);
    draw_text(&clip_str(&format!("SOURCE: {}", spec.source_docs), dw - 24.0, 13.5), dx + 14.0, top_y + 50.0, 13.5, accent);
    draw_text(&clip_str(&format!("SOUNDTRACK: {} / {}", spec.combat_track.name(), spec.boss_track.name()), dw - 24.0, 13.0), dx + 14.0, top_y + 68.0, 13.0, MAGENTA);

    // Side-by-side animated Hero vs Flagship Boss showcase!
    let showcase_y = top_y + 128.0;
    draw_arcade_panel(dx + 14.0, top_y + 78.0, dw - 28.0, 102.0, Color::new(0.35, 0.45, 0.72, 0.8), 0.75);
    atlas.draw_monster(spec.player_hero, anim, vec2(dx + dw * 0.28, showcase_y), 78.0, 0.0, WHITE);
    draw_text("VS", dx + dw * 0.48, showcase_y + 6.0, 22.0, MAGENTA);
    atlas.draw_monster(spec.flagship_boss, anim, vec2(dx + dw * 0.72, showcase_y), 86.0, 0.0, WHITE);
    draw_text(&clip_str(spec.player_hero.lore().name, dw * 0.4, 12.0), dx + 22.0, top_y + 174.0, 12.0, SKYBLUE);
    draw_text(&clip_str(spec.flagship_boss.lore().name, dw * 0.4, 12.0), dx + dw * 0.56, top_y + 174.0, 12.0, ORANGE);

    // Story synopsis + 6 chapters
    let mut y = top_y + 202.0;
    let words: Vec<&str> = spec.summary.split_whitespace().collect();
    let max_c = ((dw - 34.0) / 7.8).max(32.0) as usize;
    let mut line = String::new();
    for w in words {
        if line.len() + w.len() + 1 > max_c {
            draw_text(&line, dx + 14.0, y, 14.0, WHITE);
            y += 18.0;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        draw_text(&line, dx + 14.0, y, 14.0, WHITE);
        y += 24.0;
    }

    draw_text("CAMPAIGN CHAPTERS (6-PART ARC):", dx + 14.0, y, 15.0, GOLD);
    y += 20.0;
    let row_step = ((top_y + dh - y - 48.0) / 6.0).clamp(22.0, 38.0);
    for ch in &spec.chapters {
        if y > top_y + dh - 44.0 {
            break;
        }
        draw_text(
            &clip_str(&format!("[{}] {}", ch.numeral, ch.title), dw - 30.0, 14.0),
            dx + 16.0,
            y,
            14.0,
            SKYBLUE,
        );
        if row_step >= 30.0 {
            draw_text(&clip_str(ch.objective, dw - 36.0, 12.0), dx + 22.0, y + 14.0, 12.0, LIGHTGRAY);
        }
        y += row_step;
    }

    // Launch CTA button
    let launch_rect = Rect::new(dx + 14.0, top_y + dh - 40.0, dw - 28.0, 30.0);
    let hov = launch_rect.contains(mouse);
    draw_arcade_panel(launch_rect.x, launch_rect.y, launch_rect.w, launch_rect.h, if hov { WHITE } else { GOLD }, 0.94);
    draw_text("ENTER // LAUNCH THIS CAMPAIGN", launch_rect.x + 18.0, launch_rect.y + 20.0, 16.0, if hov { WHITE } else { GOLD });
    if is_mouse_button_pressed(MouseButton::Left) && hov {
        clicked = Some(selected_idx);
    }

    clicked
}

/// Interactive 12-Monster Pixel-Art Bestiary & Test-Fight Arena Launcher (F2).
fn draw_bestiary_screen(
    selected_idx: usize,
    atlas: &SpriteAtlas,
    audio: &AudioTelemetry,
    time_s: f32,
) -> (Option<usize>, bool) {
    let sw = screen_width();
    let sh = screen_height();
    let anim = ((time_s * 6.5) as usize) % ANIM_FRAMES;
    draw_darksynth_backdrop(vec2(-time_s * 14.0, 0.0), Vec2::ZERO, audio, time_s, Color::new(0.85, 0.16, 0.42, 1.0));

    draw_text("BLIGHTED GALAXY // PIXEL-ART MONSTER BESTIARY (12 CANON DESIGNS)", 24.0, 38.0, 23.0, MAGENTA);
    draw_text(
        "ARROWS / CLICK INSPECT  |  ENTER TEST-FIGHT MONSTER  |  F1 CAMPAIGNS  |  TAB GALAXY",
        24.0,
        59.0,
        14.0,
        SKYBLUE,
    );
    draw_synth_hud_bar(sw - 318.0, 10.0, 304.0, 62.0, audio);

    let top_y = 82.0;
    let avail_h = (sh - top_y - 22.0).max(340.0);
    let grid_w = (sw * 0.56).clamp(440.0, 820.0);
    let cols = 4;
    let rows = 3;
    let gap = 8.0;
    let cell_w = (grid_w - gap * (cols as f32 - 1.0)) / cols as f32;
    let cell_h = (avail_h - gap * (rows as f32 - 1.0)) / rows as f32;
    let mouse = vec2(mouse_position().0, mouse_position().1);
    let mut newly_selected = None;

    for (i, id) in MonsterId::ALL.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let cx = 24.0 + col as f32 * (cell_w + gap);
        let cy = top_y + row as f32 * (cell_h + gap);
        let rect = Rect::new(cx, cy, cell_w, cell_h);
        let sel = i == selected_idx;
        let hov = rect.contains(mouse);
        let border = if sel { GOLD } else if hov { WHITE } else { Color::new(0.32, 0.58, 0.86, 0.85) };
        draw_arcade_panel(rect.x, rect.y, rect.w, rect.h, border, if sel { 0.94 } else { 0.80 });

        let sprite_sz = (cell_w.min(cell_h - 32.0) * 0.84).clamp(48.0, 108.0);
        atlas.draw_monster(
            *id,
            (anim + i) % ANIM_FRAMES,
            vec2(rect.x + rect.w * 0.5, rect.y + (rect.h - 24.0) * 0.5),
            sprite_sz,
            0.0,
            WHITE,
        );
        let name = clip_str(id.lore().name, rect.w - 10.0, 12.0);
        draw_text(&name, rect.x + 6.0, rect.y + rect.h - 8.0, 12.0, if sel { GOLD } else { SKYBLUE });

        if is_mouse_button_pressed(MouseButton::Left) && hov {
            newly_selected = Some(i);
        }
    }

    // Right-hand 4x Zoomed Pixel-Art Spotlight & Canon Dossier
    let sx = 24.0 + grid_w + 16.0;
    let sw_panel = (sw - sx - 20.0).max(310.0);
    let lore = MonsterId::ALL[selected_idx % MonsterId::ALL.len()].lore();
    draw_arcade_panel(sx, top_y, sw_panel, avail_h, GOLD, 0.93);

    // Zoomed crisp pixel showcase box
    let box_h = (avail_h * 0.45).clamp(160.0, 270.0);
    draw_arcade_panel(sx + 14.0, top_y + 14.0, sw_panel - 28.0, box_h, MAGENTA, 0.85);
    let big_sz = (box_h * 0.84).min(sw_panel - 60.0);
    let kick = audio.kick_env;
    draw_circle(
        sx + sw_panel * 0.5,
        top_y + 14.0 + box_h * 0.5,
        big_sz * 0.46 + kick * 8.0,
        Color::new(1.0, 0.16, 0.52, 0.10 + kick * 0.08),
    );
    atlas.draw_monster(
        lore.id,
        anim,
        vec2(sx + sw_panel * 0.5, top_y + 14.0 + box_h * 0.5),
        big_sz,
        0.0,
        WHITE,
    );

    let mut y = top_y + box_h + 36.0;
    draw_text(&clip_str(lore.name, sw_panel - 28.0, 19.0), sx + 14.0, y, 19.0, GOLD);
    y += 20.0;
    draw_text(&clip_str(&format!("{} // {}", lore.tier, lore.faction), sw_panel - 28.0, 13.5), sx + 14.0, y, 13.5, MAGENTA);
    y += 18.0;
    draw_text(&clip_str(&format!("SOURCE: {} ({}x{} px x 4f)", lore.source_story, lore.size_px, lore.size_px), sw_panel - 28.0, 13.0), sx + 14.0, y, 13.0, SKYBLUE);
    y += 22.0;

    // Word-wrap canon lore description cleanly
    let max_c = ((sw_panel - 30.0) / 7.5).max(28.0) as usize;
    let mut line = String::new();
    for w in lore.description.split_whitespace() {
        if line.len() + w.len() + 1 > max_c {
            if y < top_y + avail_h - 46.0 {
                draw_text(&line, sx + 14.0, y, 14.0, WHITE);
                y += 18.0;
            }
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() && y < top_y + avail_h - 46.0 {
        draw_text(&line, sx + 14.0, y, 14.0, WHITE);
    }

    // Interactive TEST FIGHT button
    let fight_rect = Rect::new(sx + 14.0, top_y + avail_h - 40.0, sw_panel - 28.0, 30.0);
    let fhov = fight_rect.contains(mouse);
    draw_arcade_panel(fight_rect.x, fight_rect.y, fight_rect.w, fight_rect.h, if fhov { WHITE } else { MAGENTA }, 0.95);
    draw_text("ENTER // TEST-FIGHT THIS MONSTER!", fight_rect.x + 14.0, fight_rect.y + 20.0, 15.5, if fhov { WHITE } else { GOLD });
    let launch_fight = is_mouse_button_pressed(MouseButton::Left) && fhov;

    (newly_selected, launch_fight)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Pure headless OST WAV renderer (no GPU window needed!).
    if let Some(dir) = args
        .windows(2)
        .find(|p| p[0] == "--export-ost")
        .map(|p| PathBuf::from(&p[1]))
    {
        let secs = args
            .windows(2)
            .find(|p| p[0] == "--ost-seconds")
            .and_then(|p| p[1].parse::<f32>().ok())
            .unwrap_or(12.0);
        match export_ost_dir(&dir, secs) {
            Ok(files) => {
                for f in files {
                    println!("WROTE OST: {f}");
                }
            }
            Err(e) => {
                eprintln!("OST export failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    macroquad::Window::from_config(config(), run_game(args));
}

async fn run_game(args: Vec<String>) {
    let atlas = SpriteAtlas::build();
    let mut overworld = OverworldNav::new();

    if let Some(slug) = args
        .windows(2)
        .find(|pair| pair[0] == "--campaign")
        .map(|pair| pair[1].as_str())
    {
        if let Some(cid) = CampaignId::from_slug(slug) {
            overworld.load_campaign(cid);
        }
    }

    let save_path = args
        .windows(2)
        .find(|pair| pair[0] == "--save-file")
        .map(|pair| PathBuf::from(&pair[1]))
        .unwrap_or_else(|| PathBuf::from("blighted-galaxy-save.json"));

    let snapshot_path = args
        .windows(2)
        .find(|pair| pair[0] == "--snapshot-overworld")
        .map(|pair| pair[1].clone());

    let no_audio = snapshot_path.is_some() || args.iter().any(|a| a == "--no-audio");
    let mut audio = LiveAudioHandle::start(!no_audio, overworld.campaign_id.spec().overworld_track);

    if args.iter().any(|v| v == "--focus-orion") {
        overworld.focus_frontier();
    }

    let encounter_start = args.iter().any(|a| a == "--encounter");
    let demo_boxing = args.iter().any(|arg| arg == "--demo-boxing");
    let demo_escort = args.iter().any(|arg| arg == "--demo-convoy-escort");
    let demo_halo = args.iter().any(|arg| arg == "--demo-halo-strike");
    let demo_bestiary = args.iter().any(|arg| arg == "--demo-bestiary");
    let demo_campaigns = args.iter().any(|arg| arg == "--demo-campaigns");
    let demo_merger_slug = args
        .windows(2)
        .find(|pair| pair[0] == "--demo-merger")
        .map(|pair| pair[1].clone());

    let mut screen = if demo_merger_slug.is_some() {
        Screen::MergerLab
    } else if demo_campaigns {
        Screen::CampaignSelect
    } else if demo_bestiary {
        Screen::Bestiary
    } else if encounter_start || demo_boxing {
        Screen::Combat
    } else {
        Screen::Galaxy
    };

    let mut merger_lab: Option<EmbeddedMergerLab> = demo_merger_slug.as_deref().map(|slug| {
        let sc = CompactScenario::from_slug(slug)
            .unwrap_or(CompactScenario::BinaryNeutronStarMerger);
        let mut lab = EmbeddedMergerLab::new(sc, 576);
        // Advance demo snapshot right into dramatic peak merger / tidal disruption + lit wave fronts!
        for i in 0..240 {
            lab.sim.step(None);
            if i % 30 == 0 {
                lab.renderer.sync_and_step_fx(&lab.sim, &lab.cam, 0.032);
            }
        }
        lab
    });
    let mut combat_fx = ThreadedFxRenderer::new(192, 108);

    let init_cast = encounter_cast(overworld.campaign_id, TacticalKind::Intercept, None, None, 0);
    let mut game = Game::new_with_cast(Mode::Intercept, init_cast);
    let mut active_mission: Option<(usize, TacticalKind)> = None;
    let mut campaign_cursor = CampaignId::ALL
        .iter()
        .position(|&c| c == overworld.campaign_id)
        .unwrap_or(0);
    let mut bestiary_cursor = 0usize;
    let mut ui_time_s = 0.0_f32;

    if demo_boxing {
        game = Game::for_boxing_demo();
        screen = Screen::Combat;
    } else if let Some(raw_site) = args
        .windows(2)
        .find(|pair| pair[0] == "--demo-mission")
        .map(|pair| &pair[1])
        .cloned()
        .or_else(|| {
            if demo_escort {
                Some("3".into())
            } else if demo_halo {
                Some("6".into())
            } else {
                None
            }
        })
    {
        if let Ok(site) = raw_site.parse::<usize>() {
            let kind = if args.iter().any(|arg| arg == "--demo-tidal") {
                TacticalKind::Tidal
            } else if args.iter().any(|arg| arg == "--demo-guf-defense") {
                for i in [2, 3, 6] {
                    overworld.strategy.set_owner(i, Faction::Weena);
                    overworld.strategy.systems[i].energy = 500.0;
                    overworld.strategy.systems[i].array_node = true;
                }
                overworld.strategy.blight_autonomy = false;
                if let Ok(ready) = overworld.strategy.aim_guf(site) {
                    overworld.strategy.advance_to(ready);
                    overworld.strategy.array_charged = 100.0;
                    let _ = overworld.strategy.fire_guf(site);
                }
                TacticalKind::GufDefense
            } else if demo_escort {
                overworld.strategy.blight_autonomy = false;
                overworld.strategy.systems[3].material = 350.0;
                overworld.strategy.systems[3].energy = 350.0;
                let dest = if site == 3 { 5 } else { 3 };
                let src = if site < overworld.strategy.systems.len()
                    && overworld.strategy.systems[site].owner == Faction::Drummers
                {
                    site
                } else {
                    3
                };
                overworld.strategy.systems[src].material = 350.0;
                overworld.strategy.systems[src].energy = 350.0;
                let _ = overworld.strategy.send_convoy(src, dest);
                TacticalKind::ConvoyEscort
            } else if demo_halo {
                overworld.strategy.blight_autonomy = false;
                overworld.strategy.systems[5].kugelblitz = 2;
                if site < overworld.strategy.systems.len()
                    && !matches!(
                        overworld.strategy.systems[site].owner,
                        Faction::Blight | Faction::Weena
                    )
                {
                    overworld.strategy.set_owner(site, Faction::Weena);
                }
                TacticalKind::HaloStrike
            } else {
                TacticalKind::Intercept
            };
            if let Some(profile) = MissionProfile::from_strategy(&overworld.strategy, site, kind) {
                game = Game::for_mission(profile, overworld.campaign_id, overworld.campaign.active_chapter);
                game.demo_preview = true;
                screen = Screen::Combat;
            }
        }
    }

    let mut frame_count = 0usize;
    loop {
        if is_key_pressed(KeyCode::Escape) {
            if matches!(
                screen,
                Screen::CampaignSelect | Screen::Bestiary | Screen::MergerLab
            ) {
                screen = Screen::Galaxy;
                audio.play_sfx(SfxKind::UiSelect, 0.0);
            } else {
                break;
            }
        }

        // Global Darksynth Soundtrack Controls
        if is_key_pressed(KeyCode::F7) {
            let next = audio.cycle_track_manual();
            overworld.report_notice(&format!("OST TRACK: {}", next.name()));
        }
        if is_key_pressed(KeyCode::F8) {
            let muted = audio.toggle_mute();
            overworld.report_notice(if muted { "AUDIO MUTED" } else { "AUDIO UNMUTED" });
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            let vol = audio.adjust_volume(-0.10);
            overworld.report_notice(&format!("OST VOLUME {:.0}%", vol * 100.0));
        }
        if is_key_pressed(KeyCode::RightBracket) {
            let vol = audio.adjust_volume(0.10);
            overworld.report_notice(&format!("OST VOLUME {:.0}%", vol * 100.0));
        }
        if is_key_pressed(KeyCode::F1) && screen != Screen::Combat {
            screen = if screen == Screen::CampaignSelect {
                Screen::Galaxy
            } else {
                Screen::CampaignSelect
            };
            audio.play_sfx(SfxKind::UiSelect, 0.0);
        }
        if is_key_pressed(KeyCode::F2) && screen != Screen::Combat {
            screen = if screen == Screen::Bestiary {
                Screen::Galaxy
            } else {
                Screen::Bestiary
            };
            audio.play_sfx(SfxKind::UiSelect, 0.0);
        }
        if is_key_pressed(KeyCode::F3) && screen != Screen::Combat {
            screen = if screen == Screen::MergerLab {
                Screen::Galaxy
            } else {
                if merger_lab.is_none() {
                    merger_lab = Some(EmbeddedMergerLab::new(
                        CompactScenario::BinaryNeutronStarMerger,
                        if cfg!(target_arch = "wasm32") { 384 } else { 576 },
                    ));
                }
                Screen::MergerLab
            };
            audio.play_sfx(SfxKind::UiSelect, 0.0);
        }

        let dt = get_frame_time() as f64;
        ui_time_s += (dt as f32).clamp(0.0, 0.05);

        let (desired_track, desired_intensity) = match screen {
            Screen::Galaxy => (
                overworld.campaign_id.spec().overworld_track,
                (0.32 + (overworld.model.year / 200_000.0) as f32 * 0.35).clamp(0.30, 0.72),
            ),
            Screen::CampaignSelect => (
                CampaignId::ALL[campaign_cursor % CampaignId::ALL.len()]
                    .spec()
                    .combat_track,
                0.65,
            ),
            Screen::Bestiary => (SynthTrack::ChamberOfGuf, 0.72),
            Screen::MergerLab => {
                let sc = merger_lab
                    .as_ref()
                    .map(|m| m.sim.scenario)
                    .unwrap_or(CompactScenario::BinaryNeutronStarMerger);
                let tr = match sc {
                    CompactScenario::BinaryNeutronStarMerger
                    | CompactScenario::BlackHoleEatingNeutronStar => SynthTrack::BigRipEschaton,
                    CompactScenario::WhiteDwarfSuperShotgun
                    | CompactScenario::ElectronStarBinaryMerger => SynthTrack::RunSallyRun,
                    CompactScenario::BlackHoleEatingWhiteDwarf
                    | CompactScenario::BlackHoleEatingSunStar => SynthTrack::ChamberOfGuf,
                };
                (tr, 0.85)
            }
            Screen::Combat => (game.cast.track, game.combat_intensity()),
        };
        audio.update_context(desired_track, desired_intensity, dt);
        let telemetry = audio.telemetry();

        match screen {
            Screen::Galaxy => {
                if is_key_pressed(KeyCode::F5) {
                    let message = match campaign_save::save_file(
                        &save_path,
                        &overworld.model,
                        &overworld.strategy,
                    ) {
                        Ok(()) => format!("CAMPAIGN SAVED / {}", save_path.display()),
                        Err(e) => format!("SAVE FAILED: {e}"),
                    };
                    overworld.report_notice(&message);
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                if is_key_pressed(KeyCode::F9) {
                    let message = match campaign_save::load_file(&save_path) {
                        Ok((nav, strategy)) => {
                            overworld.import_campaign(nav, strategy);
                            format!("CAMPAIGN RESTORED / {}", save_path.display())
                        }
                        Err(e) => format!("LOAD FAILED: {e}"),
                    };
                    overworld.report_notice(&message);
                    active_mission = None;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }

                overworld.update(dt);
                let ui_action = overworld.take_ui_action();
                if let Some(action) = ui_action {
                    match action {
                        OverworldUiAction::OpenCampaigns => {
                            audio.play_sfx(SfxKind::UiSelect, 0.0);
                            screen = Screen::CampaignSelect;
                        }
                        OverworldUiAction::OpenBestiary => {
                            audio.play_sfx(SfxKind::UiSelect, 0.0);
                            screen = Screen::Bestiary;
                        }
                        OverworldUiAction::OpenMergerLab => {
                            audio.play_sfx(SfxKind::UiSelect, 0.0);
                            if merger_lab.is_none() {
                                merger_lab = Some(EmbeddedMergerLab::new(
                                    CompactScenario::BinaryNeutronStarMerger,
                                    if cfg!(target_arch = "wasm32") { 384 } else { 576 },
                                ));
                            }
                            screen = Screen::MergerLab;
                        }
                        OverworldUiAction::LaunchIntercept
                        | OverworldUiAction::LaunchTidal
                        | OverworldUiAction::LaunchBoxing => {}
                    }
                }

                let intercept = is_key_pressed(KeyCode::Key1)
                    || ui_action == Some(OverworldUiAction::LaunchIntercept);
                let tidal = is_key_pressed(KeyCode::Key2)
                    || ui_action == Some(OverworldUiAction::LaunchTidal);
                let guf = is_key_pressed(KeyCode::Key4);
                let escort = is_key_pressed(KeyCode::Key5);
                let halo = is_key_pressed(KeyCode::Key6);
                let boxing = is_key_pressed(KeyCode::Key7)
                    || ui_action == Some(OverworldUiAction::LaunchBoxing);

                if screen == Screen::Galaxy && boxing {
                    let site = overworld
                        .selected_tactical_site()
                        .or_else(|| overworld.current_ship_site());
                    let name = site.map(|i| overworld.site_label(i));
                    game = Game::for_boxing(site, name, overworld.campaign_id, overworld.campaign.active_chapter);
                    active_mission = None;
                    screen = Screen::Combat;
                    audio.play_sfx(SfxKind::MorphShift, 0.0);
                } else if screen == Screen::Galaxy && (intercept || tidal || guf || escort || halo) {
                    let kind = if guf {
                        TacticalKind::GufDefense
                    } else if escort {
                        TacticalKind::ConvoyEscort
                    } else if halo {
                        TacticalKind::HaloStrike
                    } else if tidal {
                        TacticalKind::Tidal
                    } else {
                        TacticalKind::Intercept
                    };
                    let site_opt = if escort {
                        overworld.selected_convoy_escort_site()
                    } else {
                        overworld.selected_tactical_site()
                    };
                    let profile = site_opt.and_then(|site| {
                        MissionProfile::from_strategy(&overworld.strategy, site, kind)
                    });
                    if let Some(profile) = profile {
                        game = Game::for_mission(
                            profile,
                            overworld.campaign_id,
                            overworld.campaign.active_chapter,
                        );
                        active_mission = Some((profile.site, kind));
                        screen = Screen::Combat;
                        audio.play_sfx(SfxKind::BossRoar, 0.0);
                    } else if guf {
                        overworld.report_notice(
                            "NO GUF DEFENSE MISSION: ARRIVE AT A THREATENED DRUMMER SYSTEM",
                        );
                    } else if escort {
                        overworld.report_notice(
                            "NO ESCORTABLE CONVOY: DISPATCH A DRUMMER CONVOY (M) NEAR YOUR SHIP",
                        );
                    } else if halo {
                        overworld.report_notice(
                            "NO HALO STRIKE: ARRIVE AT HOSTILE SYSTEM WITH STORED DRUMMER KUGELBLITZ",
                        );
                    } else {
                        let cast = encounter_cast(
                            overworld.campaign_id,
                            if tidal { TacticalKind::Tidal } else { TacticalKind::Intercept },
                            None,
                            None,
                            overworld.campaign.active_chapter,
                        );
                        game = Game::new_with_cast(if tidal { Mode::Tidal } else { Mode::Intercept }, cast);
                        active_mission = None;
                        screen = Screen::Combat;
                        audio.play_sfx(SfxKind::BossRoar, 0.0);
                    }
                }
                overworld.draw_with_audio(&atlas, &telemetry);
            }

            Screen::CampaignSelect => {
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    campaign_cursor = (campaign_cursor + CampaignId::ALL.len() - 1) % CampaignId::ALL.len();
                    audio.play_sfx(SfxKind::UiSelect, -0.2);
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    campaign_cursor = (campaign_cursor + 1) % CampaignId::ALL.len();
                    audio.play_sfx(SfxKind::UiSelect, 0.2);
                }
                for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5].iter().enumerate() {
                    if is_key_pressed(*key) {
                        campaign_cursor = i;
                        audio.play_sfx(SfxKind::UiSelect, 0.0);
                    }
                }
                if is_key_pressed(KeyCode::Tab) {
                    screen = Screen::Galaxy;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                let clicked = draw_campaign_selector(
                    campaign_cursor,
                    overworld.campaign_id,
                    &atlas,
                    &telemetry,
                    ui_time_s,
                );
                let launch = is_key_pressed(KeyCode::Enter) || clicked.is_some();
                if let Some(idx) = clicked {
                    campaign_cursor = idx;
                }
                if launch {
                    let chosen = CampaignId::ALL[campaign_cursor % CampaignId::ALL.len()];
                    overworld.load_campaign(chosen);
                    active_mission = None;
                    screen = Screen::Galaxy;
                    audio.play_sfx(SfxKind::VictoryFanfare, 0.0);
                }
            }

            Screen::Bestiary => {
                let n = MonsterId::ALL.len();
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    bestiary_cursor = (bestiary_cursor + 1) % n;
                    audio.play_sfx(SfxKind::UiSelect, 0.2);
                }
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                    bestiary_cursor = (bestiary_cursor + n - 1) % n;
                    audio.play_sfx(SfxKind::UiSelect, -0.2);
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    bestiary_cursor = (bestiary_cursor + 4) % n;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    bestiary_cursor = (bestiary_cursor + n - 4) % n;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                if is_key_pressed(KeyCode::Tab) {
                    screen = Screen::Galaxy;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                let (sel, fight_clicked) =
                    draw_bestiary_screen(bestiary_cursor, &atlas, &telemetry, ui_time_s);
                if let Some(idx) = sel {
                    bestiary_cursor = idx;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                if is_key_pressed(KeyCode::Enter) || fight_clicked {
                    let monster = MonsterId::ALL[bestiary_cursor % n];
                    game = Game::for_bestiary_duel(monster, overworld.campaign_id);
                    active_mission = None;
                    screen = Screen::Combat;
                    audio.play_sfx(SfxKind::BossRoar, 0.0);
                }
            }

            Screen::MergerLab => {
                if is_key_pressed(KeyCode::Tab) {
                    screen = Screen::Galaxy;
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                }
                let lab = merger_lab.get_or_insert_with(|| {
                    EmbeddedMergerLab::new(CompactScenario::BinaryNeutronStarMerger, 576)
                });
                lab.update((dt as f32).clamp(0.001, 0.05));
                lab.renderer.draw(
                    &lab.sim,
                    &lab.cam,
                    &telemetry,
                    lab.paused,
                    lab.sim_rate_mult,
                    true,
                );
            }

            Screen::Combat => {
                let return_key = game.return_to_galaxy
                    || if game.mode == Mode::Boxing {
                        is_key_pressed(KeyCode::Tab)
                    } else {
                        is_key_pressed(KeyCode::Key3) || is_key_pressed(KeyCode::Tab)
                    };
                if return_key {
                    game.return_to_galaxy = false;
                    if !game.demo_preview {
                        if game.mode == Mode::Boxing {
                            overworld.boxing_result(game.boxing.debrief());
                            active_mission = None;
                        } else if let Some((site, kind)) = active_mission.take() {
                            overworld.tactical_result(site, kind, game.tactical_outcome());
                        }
                    } else {
                        active_mission = None;
                    }
                    audio.play_sfx(SfxKind::UiSelect, 0.0);
                    screen = Screen::Galaxy;
                } else {
                    if is_key_pressed(KeyCode::L) {
                        combat_fx.core.lighting_mode = combat_fx.core.lighting_mode.next();
                    }
                    if is_key_pressed(KeyCode::O) {
                        combat_fx.core.show_spacetime_grid = !combat_fx.core.show_spacetime_grid;
                    }
                    if is_key_pressed(KeyCode::P) {
                        combat_fx.core.waves.inject_ring_wave(0.5, 0.5, 7.0, 2.2, 2.6, [0.35, 0.92, 1.0]);
                    }
                    game.input(
                        &audio,
                        overworld.campaign_id,
                        overworld.campaign.active_chapter,
                        &mut combat_fx,
                    );
                    if !game.return_to_galaxy {
                        game.advance(dt, &audio);
                        game.sync_combat_fx(&mut combat_fx, (dt as f32).clamp(0.001, 0.05));
                    }
                }
                game.draw(&atlas, &telemetry, &combat_fx);
            }
        }

        frame_count += 1;
        if let Some(path) = snapshot_path.as_ref() {
            if frame_count >= 4 {
                macroquad::prelude::get_screen_data().export_png(path);
                break;
            }
        }
        next_frame().await;
    }
}
