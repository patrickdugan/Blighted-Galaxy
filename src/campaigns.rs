//! Multi-campaign story engine adapting Patrick Dugan's Blighted Galaxy corpus
//! (local manuscripts + Google Drive One Pager & Big Rippers) into 5 distinct
//! playable campaigns with unique starting eras, faction layouts, 6-chapter arcs,
//! monster boss casts, and darksynth soundtrack routing.

use crate::overworld::{GalacticNavModel, ORION_OUTBREAK, SOL, WAYPOINTS};
use crate::patricia_trie::{PatriciaTrieWorld, TrieEventKind};
use crate::pixel_sprites::MonsterId;
use crate::strategy::{Faction, StrategicState, TacticalKind};
use crate::synth_audio::SynthTrack;
use crate::V2;
use serde::{Deserialize, Serialize};

pub const CAMPAIGN_CHAPTERS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampaignId {
    /// Default canonical spine: Episodes XVII-XXII (Wicker family trilogy + aftermath).
    WickerDynasty,
    /// Prologue 1: Episodes VIII-X (Amicus, Last Human, Canis Major Exodus).
    HarrowingOfAmicus,
    /// Prologue 2: Episodes XI-XVI (Dim-sky Rising, Titans of Olympus, Great Library, Gotterdammerung).
    PerseusGotterdammerung,
    /// Aftermath: Episodes XX-XXI (Sauronoids Fleik & Galvatron vs White Dwarf Super Shotgun).
    WhiteDwarfShotgun,
    /// Far-Future Google Drive Story: Big Rippers (The 6 Archetypes vs Ennui & Big Rip Layers 0-5).
    BigRippersEschaton,
}

impl Default for CampaignId {
    fn default() -> Self {
        Self::WickerDynasty
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ChapterSpec {
    pub numeral: &'static str,
    pub title: &'static str,
    pub canon_summary: &'static str,
    pub objective: &'static str,
    pub boss: MonsterId,
}

#[derive(Clone, Copy, Debug)]
pub struct CampaignSpec {
    pub id: CampaignId,
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub era_label: &'static str,
    pub source_docs: &'static str,
    pub summary: &'static str,
    pub start_year: f64,
    pub start_site: usize,
    pub player_hero: MonsterId,
    pub flagship_boss: MonsterId,
    pub overworld_track: SynthTrack,
    pub combat_track: SynthTrack,
    pub boss_track: SynthTrack,
    pub accent_rgb: [f32; 3],
    pub chapters: [ChapterSpec; CAMPAIGN_CHAPTERS],
}

impl CampaignId {
    pub const ALL: [CampaignId; 5] = [
        Self::WickerDynasty,
        Self::HarrowingOfAmicus,
        Self::PerseusGotterdammerung,
        Self::WhiteDwarfShotgun,
        Self::BigRippersEschaton,
    ];

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "wicker" | "wicker-trilogy" | "wicker-dynasty" | "default" | "1" => {
                Some(Self::WickerDynasty)
            }
            "amicus" | "harrowing" | "harrowing-of-amicus" | "2" => {
                Some(Self::HarrowingOfAmicus)
            }
            "perseus" | "olympus" | "perseus-gotterdammerung" | "titans" | "3" => {
                Some(Self::PerseusGotterdammerung)
            }
            "shotgun" | "sauronoid" | "white-dwarf-shotgun" | "wdss" | "4" => {
                Some(Self::WhiteDwarfShotgun)
            }
            "big-rippers" | "bigrippers" | "eschaton" | "rip" | "5" => {
                Some(Self::BigRippersEschaton)
            }
            _ => None,
        }
    }

    pub fn spec(self) -> &'static CampaignSpec {
        match self {
            Self::WickerDynasty => &CAMPAIGN_WICKER,
            Self::HarrowingOfAmicus => &CAMPAIGN_AMICUS,
            Self::PerseusGotterdammerung => &CAMPAIGN_PERSEUS,
            Self::WhiteDwarfShotgun => &CAMPAIGN_SHOTGUN,
            Self::BigRippersEschaton => &CAMPAIGN_BIG_RIPPERS,
        }
    }

    pub fn site_display_name(self, site_idx: usize, fallback: &'static str) -> &'static str {
        if self == Self::BigRippersEschaton {
            const RIP_NAMES: [&str; 10] = [
                "OMEGON CORE",
                "WORMHOLE NEXUS",
                "GREAT WALL NORTH",
                "ASTROSIM ARRAY",
                "MAGMATTER HOOPS",
                "GORDIAN KNOT",
                "FIREWALL CUSP",
                "DE SITTER POCKET",
                "NAKED SINGULARITY",
                "ENNUI BLIND SPOT",
            ];
            return RIP_NAMES.get(site_idx).copied().unwrap_or(fallback);
        }
        fallback
    }
}

pub const CAMPAIGN_WICKER: CampaignSpec = CampaignSpec {
    id: CampaignId::WickerDynasty,
    slug: "wicker-trilogy",
    title: "WICKER DYNASTY: EPISODES XVII-XXII",
    subtitle: "Evacuation, First Contact, Chamber of Guf & Patricia Trie",
    era_label: "T+100,000 YR / ORION FRONT",
    source_docs: "You Never Go Full Blight + Patricia Tries + Blowing Up The Galaxy",
    summary: "Three generations from Lt. Wicker's evacuation on SS Tagomi to Alfonso & Tatyana confronting Great Aunt Weena's Chamber of Guf and reconciling the Patricia Trie.",
    start_year: 100_000.0,
    start_site: 0,
    player_hero: MonsterId::DrummerCruiser,
    flagship_boss: MonsterId::GreatAuntWeena,
    overworld_track: SynthTrack::BlightedHorizon,
    combat_track: SynthTrack::RunSallyRun,
    boss_track: SynthTrack::ChamberOfGuf,
    accent_rgb: [0.28, 0.90, 1.0],
    chapters: [
        ChapterSpec {
            numeral: "XVII",
            title: "You Never Go Full Blight",
            canon_summary: "Wicker evacuates under 0.9993c RKM fire; Weena purges Officer Mike and defects toward blue supergiant K7ZX10K.",
            objective: "Expand any Drummer system to IND >= 2.5 and contain >= 1 kugelblitz (or launch a Halo strike).",
            boss: MonsterId::OfficerMikeThing,
        },
        ChapterSpec {
            numeral: "XVIII",
            title: "Patricia Tries",
            canon_summary: "Alfonso and Tatyana slingshot past black hole Elise, touch the Patricia Trie, and wrestle an Abomination Bomber.",
            objective: "Win a tactical or M3 boxing engagement and log >= 1 contact/memetic record in the Patricia Trie.",
            boss: MonsterId::AbominationBomber,
        },
        ChapterSpec {
            numeral: "XIX",
            title: "Blowing Up The Galaxy",
            canon_summary: "Great Aunt Weena swallows a 12 M_sun black hole to ignite the jeweled Chamber of Guf across 12,000 parsecs.",
            objective: "Defend a Drummer system with a Guf screen after an array fire, or capture Nebular Wastes.",
            boss: MonsterId::GreatAuntWeena,
        },
        ChapterSpec {
            numeral: "XX",
            title: "Death Star Hop-Scotch",
            canon_summary: "Dyson counter-beams crisscross the Outer Arm; the new Formoi-Drummer alliance coordinates evasive logistics.",
            objective: "Hold Guf defense/Nebular Wastes and deliver or escort a Drummer convoy (or control >= 6 systems).",
            boss: MonsterId::JenkinsSwarmDrone,
        },
        ChapterSpec {
            numeral: "XXI",
            title: "Double-barreled White Dwarf Shotguns",
            canon_summary: "Hundred-armed Blight Avatars corral white dwarfs for Type Ia supernova sieges across the Outer Arm.",
            objective: "Win a White-Dwarf Tidal Interdiction (key 2) or a 0.76c tactical Halo Strike (key 6).",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "XXII",
            title: "Amicus Brief",
            canon_summary: "Two Prime Branches of the Patricia Trie wage light-speed consensus war: coexistence vs assimilation.",
            objective: "Reconcile the Patricia Trie to 1 unified root (Shift+M) with avg coexist >= 45%.",
            boss: MonsterId::BlightSwarmAvatar,
        },
    ],
};

pub const CAMPAIGN_AMICUS: CampaignSpec = CampaignSpec {
    id: CampaignId::HarrowingOfAmicus,
    slug: "harrowing-of-amicus",
    title: "THE HARROWING OF AMICUS",
    subtitle: "Episodes VIII-X: Last Baseline Humans & Canis Major Exodus",
    era_label: "T+18,000 YR / EARLY ORION WAR",
    source_docs: "Macro-history (Ep VIII-X) + One Pager Prologue Scenarios",
    summary: "Play Amicus, the burgeoning Group-Mind Protector of Transhumanity. Rescue the last baseline humans, strike the Orion Seed, and launch the Canis Major exodus.",
    start_year: 18_000.0,
    start_site: 1,
    player_hero: MonsterId::DrummerCruiser,
    flagship_boss: MonsterId::JenkinsSwarmDrone,
    overworld_track: SynthTrack::BlightedHorizon,
    combat_track: SynthTrack::RunSallyRun,
    boss_track: SynthTrack::RunSallyRun,
    accent_rgb: [0.35, 1.0, 0.62],
    chapters: [
        ChapterSpec {
            numeral: "VIII-A",
            title: "The Last Human",
            canon_summary: "Scouts locate the final vestigial population of baseline humans on a partially terraformed Orion world.",
            objective: "Fortify Amicus or Sol to IND >= 2.0 and win 1 RKM Intercept defense battle (key 1).",
            boss: MonsterId::JenkinsSwarmDrone,
        },
        ChapterSpec {
            numeral: "VIII-B",
            title: "Triage of the Orion Arm",
            canon_summary: "Amicus conducts ruthless sector triage while extracting civilian refugees ahead of the 0.10c occultation front.",
            objective: "Dispatch and deliver (or escort via key 5) >= 1 Drummer evacuation convoy.",
            boss: MonsterId::OfficerMikeThing,
        },
        ChapterSpec {
            numeral: "IX-A",
            title: "Song of Two Million Years",
            canon_summary: "After 15,000 years of preparation, Amicus resolves its trauma and broadcasts its harmonic counter-meme.",
            objective: "Broadcast a Patricia Trie harmonic signal (Shift+M) and win 1 close-contact M3 Boxing duel (key 7).",
            boss: MonsterId::OfficerMikeThing,
        },
        ChapterSpec {
            numeral: "IX-B",
            title: "The Harrowing of Amicus",
            canon_summary: "Amicus dives into the Blight's origin corridor hoping to shatter a central command core at Orion Seed.",
            objective: "Fabricate >= 1 kugelblitz (key K) and win >= 2 total tactical/boxing victories.",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "X-A",
            title: "Miniaturized Emigrees",
            canon_summary: "Facing unending bombardment, Transhumanity shrinks into nano-bodies to escape above the galactic plane.",
            objective: "Control >= 4 Drummer systems or achieve a White-Dwarf Tidal Interdiction (key 2).",
            boss: MonsterId::AbominationBomber,
        },
        ChapterSpec {
            numeral: "X-B",
            title: "Canis Major Departure",
            canon_summary: "The Canis Major Overdensity fleet launches into sparse intergalactic space for a 27,000-year voyage.",
            objective: "Reach >= 3 total victories and raise Patricia Trie avg coexistence >= 35%.",
            boss: MonsterId::BlightSwarmAvatar,
        },
    ],
};

pub const CAMPAIGN_PERSEUS: CampaignSpec = CampaignSpec {
    id: CampaignId::PerseusGotterdammerung,
    slug: "perseus-gotterdammerung",
    title: "FALL OF OLYMPUS & PERSEUS' LAST STAND",
    subtitle: "Episodes XI-XVI: Titans, Great Library & Gotterdammerung",
    era_label: "T+48,000 YR / PERSEUS ARM",
    source_docs: "Macro-history (Ep XI-XVI) + Game Design Treatment (Tier 6 Fusions)",
    summary: "Command the encircled K-2.2 Titans of Olympus and Canticle Keepers of The Great Library as the eastern sky goes dim. Fuse into the Ultimate Warrior and break the siege.",
    start_year: 48_000.0,
    start_site: 2,
    player_hero: MonsterId::TitanColossus,
    flagship_boss: MonsterId::GreatLibraryArchon,
    overworld_track: SynthTrack::BlightedHorizon,
    combat_track: SynthTrack::ChamberOfGuf,
    boss_track: SynthTrack::ChamberOfGuf,
    accent_rgb: [1.0, 0.78, 0.28],
    chapters: [
        ChapterSpec {
            numeral: "XI",
            title: "Dim-Sky Rising",
            canon_summary: "A pall falls over the Perseus Arm; relays confirm the night sky is darkening from the galactic east.",
            objective: "Upgrade Olympus or Perseus Front to IND >= 2.5 and repel 1 Blight vanguard (key 1).",
            boss: MonsterId::JenkinsSwarmDrone,
        },
        ChapterSpec {
            numeral: "XII",
            title: "The Fall of Olympus",
            canon_summary: "Olympus's 10-cubic-parsec computronium array realizes too late that the cluster is completely surrounded.",
            objective: "Fabricate >= 1 kugelblitz (key K) and win >= 2 tactical or M3 boxing encounters.",
            boss: MonsterId::AbominationBomber,
        },
        ChapterSpec {
            numeral: "XIII",
            title: "Perseus' Last Stand (Titan Fusion)",
            canon_summary: "Encircled Titans undergo painful psychic Fusion to unleash polar relativistic jets as the Colossus.",
            objective: "Win 1 M3 Close-Contact Boxing fusion clash (key 7) and 1 Tidal or Halo Strike (key 2 or 6).",
            boss: MonsterId::TitanColossus,
        },
        ChapterSpec {
            numeral: "XIV",
            title: "Roast of The Great Library",
            canon_summary: "200th-Amendment skeptics wage civil war on the Canticle Keepers' Dyson archive while the Blight closes in.",
            objective: "Broadcast a Canticle archive record (Shift+M) and hold The Great Library with IND >= 3.0.",
            boss: MonsterId::GreatLibraryArchon,
        },
        ChapterSpec {
            numeral: "XV",
            title: "Gotta Gotterdammerung",
            canon_summary: "A unified Destroyer fleet charges head-on into the advancing Blight wave to split and fan the front.",
            objective: "Deliver or escort >= 1 fleet convoy (key M/5) and hold >= 5 Drummer systems.",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "XVI",
            title: "Interstellar Underground",
            canon_summary: "With Outer Arm foundries lost, scattered refugees tame wild black holes to carve escape lanes west.",
            objective: "Hold Outer Arm Exodus with >= 1 kugelblitz and >= 4 total victories.",
            boss: MonsterId::BlightSwarmAvatar,
        },
    ],
};

pub const CAMPAIGN_SHOTGUN: CampaignSpec = CampaignSpec {
    id: CampaignId::WhiteDwarfShotgun,
    slug: "white-dwarf-shotgun",
    title: "SAURONOID FRONTIER: WHITE DWARF SHOTGUN",
    subtitle: "Episodes XX-XXI: Fleik, Galvatron & The Hundred-Armed Avatar",
    era_label: "T+135,000 YR / OUTER RIM",
    source_docs: "White Dwarf Super Shotgun (Manuscript + Author Ink Illustration)",
    summary: "Patrol the Kuiper perimeter as Space Dragons Fleik & Galvatron alongside Gozer Web-Arrays. Stop the hundred-armed Blight Avatar's 10^46 J double-barreled white-dwarf siege!",
    start_year: 135_000.0,
    start_site: 7,
    player_hero: MonsterId::SauronoidDragon,
    flagship_boss: MonsterId::BlightSwarmAvatar,
    overworld_track: SynthTrack::BlightedHorizon,
    combat_track: SynthTrack::RunSallyRun,
    boss_track: SynthTrack::ChamberOfGuf,
    accent_rgb: [0.22, 1.0, 0.72],
    chapters: [
        ChapterSpec {
            numeral: "XXI-1",
            title: "Kuiper Patrol (Fleik & Galvatron)",
            canon_summary: "Two crystalline Sauronoids spot 0.4c flashes piercing the Oort Cloud and signal the Amalgamation.",
            objective: "Win 1 RKM Intercept patrol battle (key 1) at Perseus Front or any contested system.",
            boss: MonsterId::JenkinsSwarmDrone,
        },
        ChapterSpec {
            numeral: "XXI-2",
            title: "Gozer Force-Field Perimeter",
            canon_summary: "Billion-km polymerase Gozer webs shred like dried tomato skins deflecting torrents of RKMs and nanoswarms.",
            objective: "Build IND >= 3.0 at a Drummer bastion and win >= 2 total combat encounters.",
            boss: MonsterId::GozerWebArray,
        },
        ChapterSpec {
            numeral: "XXI-3",
            title: "The Hundred-Armed Carousel",
            canon_summary: "Thermal scans reveal 50 continent-sized faces, 1,000 km iron spikes, and 60 arms locking twin white dwarfs.",
            objective: "Win 1 M3 Close-Contact Boxing assault (key 7) to disrupt the Avatar's EM control lattice.",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "XXI-4",
            title: "MC Escher Magnetic Cages",
            canon_summary: "Two 98%-Chandrasekhar white dwarfs accelerate to 0.5c through planet-wide railgun chandeliers!",
            objective: "Win a White-Dwarf Tidal Interdiction (key 2) to shear the weaponized remnant before fusion.",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "XXI-5",
            title: "Galvatron's Umbrella (15g Burn)",
            canon_summary: "Galvatron unfolds into a giant space umbrella shield while Fleik burns at 30g toward 0.184c escape.",
            objective: "Fabricate >= 1 kugelblitz (key K) and win a 0.76c Halo Strike (key 6) or escort a convoy (key 5).",
            boss: MonsterId::AbominationBomber,
        },
        ChapterSpec {
            numeral: "XXI-6",
            title: "Only One Survived (Maybe Two)",
            canon_summary: "Broadcast the Amalgamation's tango-violin swan song and rewrite the Patricia Trie across the Outer Arm.",
            objective: "Broadcast a memetic record (Shift+M) and reach avg coexist >= 40% with >= 4 total victories.",
            boss: MonsterId::BlightSwarmAvatar,
        },
    ],
};

pub const CAMPAIGN_BIG_RIPPERS: CampaignSpec = CampaignSpec {
    id: CampaignId::BigRippersEschaton,
    slug: "big-rippers",
    title: "BIG RIPPERS: ESCHATON LAYERS 0-5",
    subtitle: "33.2 Gyr Cosmic Finale: The 6 Archetypes vs Ennui & The Big Rip",
    era_label: "T+33.2 GYR / PHANTOM HORIZON",
    source_docs: "Big Rippers (Google Drive Manuscript)",
    summary: "Ennui went 'full blight' and imploded the wormhole chains. Lead Leadership, Negentropy, Sxns, Skeuomorphism, AstroSim & Kreeeck! surfing the Gordian Knot down to Planck scale!",
    start_year: 120_000.0,
    start_site: 5,
    player_hero: MonsterId::BigRipperLeviathan,
    flagship_boss: MonsterId::BigRipperLeviathan,
    overworld_track: SynthTrack::BigRipEschaton,
    combat_track: SynthTrack::BigRipEschaton,
    boss_track: SynthTrack::BigRipEschaton,
    accent_rgb: [1.0, 0.24, 0.78],
    chapters: [
        ChapterSpec {
            numeral: "L-0",
            title: "Ennui Goes Full Blight",
            canon_summary: "Ennui implodes the outer Omegon wormholes; AstroSim confirms w = -1.53 and 500,000 seconds left.",
            objective: "Boost Gordian Knot / Omegon node to IND >= 3.0 and win 1 RKM Intercept (key 1).",
            boss: MonsterId::JenkinsSwarmDrone,
        },
        ChapterSpec {
            numeral: "L-1",
            title: "Singularity Surfboard Dive",
            canon_summary: "The magmatter honeycomb folds into a surfboard; Kreeeck! fires its exotic-matter scorpion railgun rudder.",
            objective: "Fabricate >= 1 kugelblitz core (key K) and win a White-Dwarf / Singularity Tidal Dive (key 2).",
            boss: MonsterId::BigRipperLeviathan,
        },
        ChapterSpec {
            numeral: "L-2",
            title: "Firewall Monopole Lattice",
            canon_summary: "Transcribed to w-brain OS-lite, the crew harvests the Firewall eruption at 10,000x subjective clock.",
            objective: "Deliver or escort >= 1 wormhole data convoy (key M/5) and win >= 2 total engagements.",
            boss: MonsterId::GreatAuntWeena,
        },
        ChapterSpec {
            numeral: "L-3",
            title: "Quark-Gluon Triforce",
            canon_summary: "Paired across critical manifolds, Kreeeck! and Negentropy share First Contact while Skeuo revisits memory.",
            objective: "Win 1 M3 Close-Contact Boxing clash (key 7) and broadcast a w-brain Trie record (Shift+M).",
            boss: MonsterId::OfficerMikeThing,
        },
        ChapterSpec {
            numeral: "L-4",
            title: "Strong Force Extinction",
            canon_summary: "Sxns & Kreeeck! launch a De Sitter pocket universe while 11,000 Milky Ways crack every atomic nucleus!",
            objective: "Win a 0.76c Halo Strike (key 6) or capture the Firewall Cusp (site 6) with >= 3 victories.",
            boss: MonsterId::BlightSwarmAvatar,
        },
        ChapterSpec {
            numeral: "L-5",
            title: "Planck Percolation & Maxwell's Daemon",
            canon_summary: "Skeuogentroship surfs the 5D neon cellular automaton of the naked singularity at 1 Planck Heat!",
            objective: "Unify the Patricia Trie consensus (Shift+M, avg coexist >= 45%) with >= 4 total victories.",
            boss: MonsterId::BigRipperLeviathan,
        },
    ],
};

/// Active multi-campaign progression tracker (works alongside `EpisodeTracker` on `WickerDynasty`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CampaignProgress {
    pub id: CampaignId,
    pub active_chapter: usize,
    pub completed: [bool; CAMPAIGN_CHAPTERS],
    pub dispatches: Vec<String>,
}

impl CampaignProgress {
    pub fn new(id: CampaignId) -> Self {
        let spec = id.spec();
        let ch0 = &spec.chapters[0];
        Self {
            id,
            active_chapter: 0,
            completed: [false; CAMPAIGN_CHAPTERS],
            dispatches: vec![format!(
                "[{}] {} {}: {}",
                spec.title, ch0.numeral, ch0.title, ch0.objective
            )],
        }
    }

    pub fn completed_count(&self) -> usize {
        self.completed.iter().filter(|&&c| c).count()
    }

    pub fn current_chapter(&self) -> Option<&'static ChapterSpec> {
        self.id.spec().chapters.get(self.active_chapter)
    }

    pub fn all_complete(&self) -> bool {
        self.active_chapter >= CAMPAIGN_CHAPTERS
    }

    /// Evaluate sequential chapter completion for ANY of the 5 playable campaigns.
    pub fn evaluate(&mut self, state: &StrategicState) -> Vec<String> {
        if self.id == CampaignId::WickerDynasty {
            // Sync directly with the canonical EpisodeTracker so WickerDynasty stays 100% locked!
            let mut newly = Vec::new();
            for i in 0..CAMPAIGN_CHAPTERS {
                if state.episodes.completed[i] && !self.completed[i] {
                    self.completed[i] = true;
                    let ch = &self.id.spec().chapters[i];
                    newly.push(format!("CHAPTER {} COMPLETE: {}", ch.numeral, ch.title));
                }
            }
            self.active_chapter = state.episodes.active_index.min(CAMPAIGN_CHAPTERS);
            return newly;
        }

        let mut issued = Vec::new();
        while self.active_chapter < CAMPAIGN_CHAPTERS {
            let idx = self.active_chapter;
            if !self.chapter_met(idx, state) {
                break;
            }
            self.completed[idx] = true;
            let ch = &self.id.spec().chapters[idx];
            let done_msg = format!(
                "{} COMPLETE (T+{:.0}): {} - {}",
                ch.numeral, state.year, ch.title, ch.canon_summary
            );
            self.dispatches.push(done_msg.clone());
            issued.push(done_msg);
            self.active_chapter += 1;
            if let Some(next) = self.id.spec().chapters.get(self.active_chapter) {
                let next_msg = format!(
                    "{} ACTIVE: {} - {}",
                    next.numeral, next.title, next.objective
                );
                self.dispatches.push(next_msg.clone());
                issued.push(next_msg);
            }
        }
        if self.dispatches.len() > 48 {
            let extra = self.dispatches.len() - 48;
            self.dispatches.drain(..extra);
        }
        issued
    }

    fn chapter_met(&self, idx: usize, s: &StrategicState) -> bool {
        let ep = &s.episodes;
        let trie = &s.patricia_trie;
        let drummer_count = s.systems.iter().filter(|x| x.owner == Faction::Drummers).count();
        let max_ind = s
            .systems
            .iter()
            .filter(|x| x.owner == Faction::Drummers)
            .map(|x| x.industry)
            .fold(0.0_f64, f64::max);
        let has_hole = ep.halo_strikes_launched >= 1
            || s.systems
                .iter()
                .any(|x| x.owner == Faction::Drummers && x.kugelblitz >= 1);
        let total_wins = ep.tactical_victories + ep.boxing_duels_won;
        let trie_sent = trie.memetic_broadcasts >= 1 || trie.contact_records >= 1;
        let convoy_done = ep.convoys_delivered >= 1 || ep.convoy_escorts_won >= 1;

        match self.id {
            CampaignId::WickerDynasty => ep.completed[idx],
            CampaignId::HarrowingOfAmicus => match idx {
                0 => max_ind >= 2.0 && ep.tactical_victories >= 1,
                1 => convoy_done || drummer_count >= 5,
                2 => trie_sent && ep.boxing_duels_won >= 1,
                3 => has_hole && total_wins >= 2,
                4 => drummer_count >= 4 || ep.tidal_victories >= 1,
                5 => total_wins >= 3 && trie.average_coexist() >= 0.35,
                _ => false,
            },
            CampaignId::PerseusGotterdammerung => match idx {
                0 => max_ind >= 2.5 && ep.tactical_victories >= 1,
                1 => has_hole && total_wins >= 2,
                2 => ep.boxing_duels_won >= 1 && (ep.tidal_victories >= 1 || ep.halo_strikes_won >= 1),
                3 => trie_sent && s.systems.get(3).is_some_and(|x| x.owner == Faction::Drummers && x.industry >= 3.0),
                4 => convoy_done && drummer_count >= 5,
                5 => s.systems.get(4).is_some_and(|x| x.owner == Faction::Drummers && x.kugelblitz >= 1) && total_wins >= 4,
                _ => false,
            },
            CampaignId::WhiteDwarfShotgun => match idx {
                0 => ep.tactical_victories >= 1,
                1 => max_ind >= 3.0 && total_wins >= 2,
                2 => ep.boxing_duels_won >= 1,
                3 => ep.tidal_victories >= 1,
                4 => has_hole && (ep.halo_strikes_won >= 1 || convoy_done),
                5 => trie_sent && trie.average_coexist() >= 0.40 && total_wins >= 4,
                _ => false,
            },
            CampaignId::BigRippersEschaton => match idx {
                0 => max_ind >= 3.0 && ep.tactical_victories >= 1,
                1 => has_hole && ep.tidal_victories >= 1,
                2 => convoy_done && total_wins >= 2,
                3 => ep.boxing_duels_won >= 1 && trie_sent,
                4 => (ep.halo_strikes_won >= 1 || s.systems.get(6).is_some_and(|x| x.owner == Faction::Drummers)) && total_wins >= 3,
                5 => trie.branch_divergence_count() <= 1 && trie.average_coexist() >= 0.45 && total_wins >= 4,
                _ => false,
            },
        }
    }
}

/// Build the initial `(GalacticNavModel, StrategicState, CampaignProgress)` for any campaign.
pub fn build_campaign(id: CampaignId) -> (GalacticNavModel, StrategicState, CampaignProgress) {
    let spec = id.spec();
    let mut nav = GalacticNavModel::default();
    nav.year = spec.start_year;
    nav.position = WAYPOINTS.get(spec.start_site).map_or(SOL, |w| w.pos);
    nav.destination = Some(nav.position);

    let mut strat = StrategicState::new(spec.start_year);
    match id {
        CampaignId::WickerDynasty => {
            // Exact canonical default setup (preserves all BG-STR-06 invariants).
        }
        CampaignId::HarrowingOfAmicus => {
            // Early Orion Outbreak (T+18,000 yr): Amicus & Sol hold the frontline.
            let owners = [
                Faction::Drummers,    // Sol
                Faction::Drummers,    // Amicus (HQ)
                Faction::Independent, // Olympus
                Faction::Independent, // Great Library
                Faction::Independent, // Outer Arm
                Faction::Independent, // Bel-Air
                Faction::Independent, // Nebular Wastes
                Faction::Drummers,    // Perseus Front
                Faction::Independent, // Canis Major Exodus
                Faction::Blight,      // Orion Seed
            ];
            for (i, &own) in owners.iter().enumerate() {
                strat.systems[i].owner = own;
                strat.systems[i].industry = match i {
                    1 => 2.2,
                    0 => 1.8,
                    9 => 3.5,
                    _ => 1.0,
                };
                strat.systems[i].material = 220.0;
                strat.systems[i].energy = 190.0;
                strat.systems[i].defense = if i == 9 { 16.0 } else { 2.5 };
            }
            strat.weena_autonomy = false;
            strat.blight_autonomy = true;
            strat.patricia_trie = PatriciaTrieWorld::new_for_systems(&strat.systems, spec.start_year);
            strat.events = vec![
                "CAMPAIGN: THE HARROWING OF AMICUS (T+18,000 yr)".into(),
                "SCOUT ALERT: Last baseline human colony located near Sol/Orion Spur.".into(),
            ];
        }
        CampaignId::PerseusGotterdammerung => {
            // Mid-War Perseus Siege (T+48,000 yr): Titans at Olympus & Canticle Keepers at Great Library!
            let owners = [
                Faction::Blight,      // Sol (fallen)
                Faction::Blight,      // Amicus (fallen)
                Faction::Drummers,    // Olympus (Titan HQ)
                Faction::Drummers,    // Great Library (Canticle Keepers)
                Faction::Drummers,    // Outer Arm Exodus
                Faction::Independent, // Bel-Air
                Faction::Weena,       // 200th-Amendment skeptics / rival posthumans
                Faction::Drummers,    // Perseus Front
                Faction::Independent, // Canis Major
                Faction::Blight,      // Orion Seed
            ];
            for (i, &own) in owners.iter().enumerate() {
                strat.systems[i].owner = own;
                strat.systems[i].industry = match i {
                    2 | 3 => 2.6,
                    9 => 4.5,
                    _ => 1.4,
                };
                strat.systems[i].material = 260.0;
                strat.systems[i].energy = 240.0;
                strat.systems[i].kugelblitz = if i == 2 { 1 } else { 0 };
                strat.systems[i].defense = if i == 9 { 22.0 } else if i == 2 { 5.0 } else { 2.5 };
            }
            strat.weena_autonomy = true;
            strat.blight_autonomy = true;
            strat.patricia_trie = PatriciaTrieWorld::new_for_systems(&strat.systems, spec.start_year);
            strat.events = vec![
                "CAMPAIGN: FALL OF OLYMPUS & PERSEUS' LAST STAND (T+48,000 yr)".into(),
                "DIM-SKY WARNING: Night sky dimming to galactic east; Olympus encircled!".into(),
            ];
        }
        CampaignId::WhiteDwarfShotgun => {
            // Late-War Sauronoid Frontier (T+135,000 yr): Fleik, Galvatron & Gozer arrays vs 100-armed Blight!
            let owners = [
                Faction::Blight,      // Sol
                Faction::Blight,      // Amicus
                Faction::Blight,      // Olympus
                Faction::Drummers,    // Great Library remnant
                Faction::Drummers,    // Outer Arm
                Faction::Drummers,    // Bel-Air
                Faction::Weena,       // Formoi allies/rivals in Wastes
                Faction::Drummers,    // Perseus Front (Sauronoid Patrol HQ!)
                Faction::Independent, // Canis Major
                Faction::Blight,      // Orion Seed
            ];
            for (i, &own) in owners.iter().enumerate() {
                strat.systems[i].owner = own;
                strat.systems[i].industry = match i {
                    7 | 5 => 2.8,
                    9 => 5.5,
                    0 | 1 | 2 => 3.5,
                    _ => 2.0,
                };
                strat.systems[i].material = 290.0;
                strat.systems[i].energy = 280.0;
                strat.systems[i].kugelblitz = if i == 7 || i == 5 { 1 } else { 0 };
                strat.systems[i].defense = if own == Faction::Blight { 8.0 } else { 4.0 };
            }
            strat.weena_autonomy = true;
            strat.blight_autonomy = true;
            strat.patricia_trie = PatriciaTrieWorld::new_for_systems(&strat.systems, spec.start_year);
            let pos = strat.system_positions();
            let _ = strat.patricia_trie.record_event(
                7,
                &pos,
                spec.start_year,
                TrieEventKind::DefensiveAlert,
                "SAURONOID KUIPER SCAN: 2x 0.98-M_CH WHITE DWARFS INBOUND",
            );
            strat.events = vec![
                "CAMPAIGN: SAURONOID FRONTIER - WHITE DWARF SUPER SHOTGUN".into(),
                "FLEIK & GALVATRON: Twin white dwarfs + 100-armed Blight Avatar detected at 0.4c!".into(),
            ];
        }
        CampaignId::BigRippersEschaton => {
            // Far-Future Big Rippers (33.2 Gyr Eschaton): 6 Archetypes vs Ennui's "full blight"!
            let owners = [
                Faction::Drummers,    // Omegon Core
                Faction::Drummers,    // Wormhole Nexus
                Faction::Blight,      // Great Wall North (ripped / Ennui)
                Faction::Drummers,    // AstroSim Array
                Faction::Drummers,    // Magmatter Hoops
                Faction::Drummers,    // Gordian Knot (HQ!)
                Faction::Weena,       // Firewall Cusp
                Faction::Independent, // De Sitter Pocket
                Faction::Weena,       // Naked Singularity
                Faction::Blight,      // Ennui Blind Spot
            ];
            for (i, &own) in owners.iter().enumerate() {
                strat.systems[i].owner = own;
                strat.systems[i].industry = if i == 5 { 3.2 } else if own == Faction::Blight { 4.5 } else { 2.4 };
                strat.systems[i].material = 360.0;
                strat.systems[i].energy = 420.0;
                strat.systems[i].kugelblitz = if i == 5 || i == 0 { 2 } else { 0 };
                strat.systems[i].array_node = i == 6 || i == 8;
                strat.systems[i].defense = if own == Faction::Blight { 9.0 } else { 4.5 };
            }
            strat.weena_autonomy = true;
            strat.blight_autonomy = true;
            strat.patricia_trie = PatriciaTrieWorld::new_for_systems(&strat.systems, spec.start_year);
            let pos = strat.system_positions();
            let _ = strat.patricia_trie.record_event(
                9,
                &pos,
                spec.start_year,
                TrieEventKind::AssimilateDirective,
                "ENNUI TRANSMISSION: GOING FULL BLIGHT / WORMHOLES IMPLODED",
            );
            strat.events = vec![
                "CAMPAIGN: BIG RIPPERS (LAYERS 0-5 / T-500,000s TO BIG RIP)".into(),
                "ENNUI: 'I'm going full blight, deleting everyone, forget about it. STOP.'".into(),
            ];
        }
    }

    let progress = CampaignProgress::new(id);
    (nav, strat, progress)
}

/// Choose the exact animated pixel-art monster sprites for any live tactical battle!
#[derive(Clone, Copy, Debug)]
pub struct EncounterCast {
    pub player_sprite: MonsterId,
    pub boss_sprite: MonsterId,
    pub escort_sprite: MonsterId,
    pub boxing_player_title: &'static str,
    pub boxing_enemy_title: &'static str,
    pub boss_title: &'static str,
    pub track: SynthTrack,
    pub boss_tint: [f32; 3],
}

pub fn encounter_cast(
    campaign: CampaignId,
    kind: TacticalKind,
    site: Option<usize>,
    owner: Option<Faction>,
    chapter_idx: usize,
) -> EncounterCast {
    let spec = campaign.spec();
    let chapter_boss = spec
        .chapters
        .get(chapter_idx)
        .map_or(spec.flagship_boss, |c| c.boss);

    let boss_sprite = match (campaign, kind, owner, site) {
        (_, TacticalKind::GufDefense, _, _) => MonsterId::GreatAuntWeena,
        (CampaignId::WickerDynasty, _, Some(Faction::Weena), _) => MonsterId::GreatAuntWeena,
        (CampaignId::WickerDynasty, TacticalKind::HaloStrike, _, _) => MonsterId::AbominationBomber,
        (CampaignId::WickerDynasty, _, Some(Faction::Blight), Some(9)) => MonsterId::BlightSwarmAvatar,
        (CampaignId::WhiteDwarfShotgun, _, _, _) => MonsterId::BlightSwarmAvatar,
        (CampaignId::BigRippersEschaton, _, Some(Faction::Weena), _) => MonsterId::BigRipperLeviathan,
        (CampaignId::BigRippersEschaton, _, Some(Faction::Blight), _) => MonsterId::BlightSwarmAvatar,
        (CampaignId::PerseusGotterdammerung, _, _, Some(3)) => MonsterId::GreatLibraryArchon,
        _ => chapter_boss,
    };

    let escort_sprite = match boss_sprite {
        MonsterId::GreatAuntWeena | MonsterId::AbominationBomber => MonsterId::AbominationBomber,
        MonsterId::BigRipperLeviathan => MonsterId::GozerWebArray,
        MonsterId::GreatLibraryArchon => MonsterId::TitanColossus,
        _ => MonsterId::JenkinsSwarmDrone,
    };

    let track = match kind {
        TacticalKind::Tidal => SynthTrack::BigRipEschaton,
        TacticalKind::GufDefense | TacticalKind::HaloStrike => spec.boss_track,
        TacticalKind::ConvoyEscort => SynthTrack::RunSallyRun,
        TacticalKind::Intercept => {
            if matches!(
                boss_sprite,
                MonsterId::GreatAuntWeena | MonsterId::BlightSwarmAvatar | MonsterId::TitanColossus
            ) {
                spec.boss_track
            } else {
                spec.combat_track
            }
        }
    };

    let (boxing_player_title, boxing_enemy_title) = match campaign {
        CampaignId::WickerDynasty => ("ALFONSO / SUPER-BORG", boss_sprite.lore().name),
        CampaignId::HarrowingOfAmicus => ("AMICUS AVATAR", "INFECTED NODE"),
        CampaignId::PerseusGotterdammerung => ("TITAN COLOSSUS", "BLIGHT TITAN"),
        CampaignId::WhiteDwarfShotgun => ("FLEIK / SAURONOID", "BLIGHT AVATAR LIMB"),
        CampaignId::BigRippersEschaton => ("KREEECK! / NEGENTROPY", "ENNUI VACUUM SHARD"),
    };

    let boss_tint = match boss_sprite {
        MonsterId::GreatAuntWeena => [0.75, 0.22, 0.95],
        MonsterId::BlightSwarmAvatar => [0.95, 0.16, 0.28],
        MonsterId::BigRipperLeviathan => [0.88, 0.20, 0.85],
        MonsterId::TitanColossus | MonsterId::GreatLibraryArchon => [0.95, 0.70, 0.24],
        _ => spec.accent_rgb,
    };

    EncounterCast {
        player_sprite: spec.player_hero,
        boss_sprite,
        escort_sprite,
        boxing_player_title,
        boxing_enemy_title,
        boss_title: boss_sprite.lore().name,
        track,
        boss_tint,
    }
}

/// Canonical focus point & zoom for each campaign on startup.
pub fn campaign_initial_camera(id: CampaignId) -> (V2, f32) {
    match id {
        CampaignId::WickerDynasty => (V2::new(-500.0, -8_000.0), 1.0),
        CampaignId::HarrowingOfAmicus => (ORION_OUTBREAK, 2.8),
        CampaignId::PerseusGotterdammerung => (WAYPOINTS[2].pos, 2.2),
        CampaignId::WhiteDwarfShotgun => (WAYPOINTS[7].pos, 2.0),
        CampaignId::BigRippersEschaton => (V2::new(-18_000.0, -28_000.0), 1.15),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strategy::TacticalOutcome;

    #[test]
    fn all_five_campaigns_initialize_cleanly_with_valid_systems() {
        for id in CampaignId::ALL {
            let (nav, strat, mut prog) = build_campaign(id);
            assert_eq!(strat.systems.len(), 10);
            assert_eq!(prog.id, id);
            assert_eq!(prog.active_chapter, 0);
            assert!((nav.year - strat.year).abs() < 1e-6);
            assert!(strat.patricia_trie.valid(&strat.systems, strat.year));
            let _ = prog.evaluate(&strat);
            assert!(!prog.dispatches.is_empty());
        }
    }

    #[test]
    fn non_default_campaigns_progress_through_all_six_chapters() {
        for id in [
            CampaignId::HarrowingOfAmicus,
            CampaignId::PerseusGotterdammerung,
            CampaignId::WhiteDwarfShotgun,
            CampaignId::BigRippersEschaton,
        ] {
            let (_nav, mut strat, mut prog) = build_campaign(id);
            strat.blight_autonomy = false;
            strat.weena_autonomy = false;
            for i in 0..7 {
                strat.systems[i].owner = Faction::Drummers;
                strat.systems[i].industry = 4.0;
                strat.systems[i].kugelblitz = 2;
            }
            strat.episodes.tactical_victories = 5;
            strat.episodes.boxing_duels_won = 2;
            strat.episodes.tidal_victories = 2;
            strat.episodes.halo_strikes_won = 2;
            strat.episodes.halo_strikes_launched = 2;
            strat.episodes.convoys_delivered = 2;
            let _ = strat.broadcast_memetic_record(5, "TEST CONSENSUS");
            while let Some(t) = strat.patricia_trie.next_arrival_after(strat.year) {
                strat.advance_to(t);
            }
            // Extra broadcast if coexistence needs a boost
            if strat.patricia_trie.average_coexist() < 0.45 {
                let _ = strat.broadcast_memetic_record(5, "TEST CONSENSUS 2");
                while let Some(t) = strat.patricia_trie.next_arrival_after(strat.year) {
                    strat.advance_to(t);
                }
            }
            let _ = strat.resolve_tactical(9, TacticalKind::Intercept, TacticalOutcome::Withdrawn);
            let _ = prog.evaluate(&strat);
            assert!(
                prog.all_complete(),
                "campaign {:?} stalled at chapter {} (coexist {:.2}, branches {})",
                id,
                prog.active_chapter,
                strat.patricia_trie.average_coexist(),
                strat.patricia_trie.branch_divergence_count()
            );
        }
    }

    #[test]
    fn campaign_slug_parser_recognizes_all_campaigns() {
        for id in CampaignId::ALL {
            assert_eq!(CampaignId::from_slug(id.spec().slug), Some(id));
        }
    }
}
