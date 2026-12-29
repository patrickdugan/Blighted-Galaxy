//! Procedural multi-frame pixel-art monster, ship, and M3 morphogenesis sprite atlas.
//!
//! Every sprite is rasterized deterministically at crisp pixel resolution with
//! `FilterMode::Nearest`, bold 1-pixel obsidian outlines, retro darksynth palettes,
//! and 4 animation frames. Monster designs draw directly from the surviving
//! Blighted Galaxy manuscripts, the Google Drive *Big Rippers* story, and the
//! author's original many-faced, spike-armored illustration in *White Dwarf Super Shotgun*.

use crate::morph_boxing::MorphForm;
use macroquad::prelude::*;

pub const ANIM_FRAMES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MonsterId {
    BlightSwarmAvatar,
    GreatAuntWeena,
    AbominationBomber,
    OfficerMikeThing,
    JenkinsSwarmDrone,
    SauronoidDragon,
    GozerWebArray,
    TitanColossus,
    GreatLibraryArchon,
    BigRipperLeviathan,
    DrummerCruiser,
    AlfonsoVishnu,
}

#[derive(Clone, Copy, Debug)]
pub struct MonsterLore {
    pub id: MonsterId,
    pub name: &'static str,
    pub tier: &'static str,
    pub faction: &'static str,
    pub source_story: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub size_px: u16,
}

impl MonsterId {
    pub const ALL: [MonsterId; 12] = [
        Self::BlightSwarmAvatar,
        Self::GreatAuntWeena,
        Self::AbominationBomber,
        Self::OfficerMikeThing,
        Self::JenkinsSwarmDrone,
        Self::SauronoidDragon,
        Self::GozerWebArray,
        Self::TitanColossus,
        Self::GreatLibraryArchon,
        Self::BigRipperLeviathan,
        Self::DrummerCruiser,
        Self::AlfonsoVishnu,
    ];

    pub fn lore(self) -> MonsterLore {
        match self {
            Self::BlightSwarmAvatar => MonsterLore {
                id: self,
                name: "BLIGHT SWARM AVATAR",
                tier: "TIER 5 / STELLAR SIEGE",
                faction: "JENKINS BLIGHT",
                source_story: "White Dwarf Super Shotgun (Ep XXI)",
                tagline: "100-armed many-faced duodecahedron wielding twin white dwarfs",
                description: "Moon-sized iron-and-bone horror studded with 1,000 km spikes, hollowed-eyed continent faces, and 100 articulated arms locking twin 98%-Chandrasekhar white dwarfs into magnetic railgun cages.",
                size_px: 64,
            },
            Self::GreatAuntWeena => MonsterLore {
                id: self,
                name: "GREAT AUNT WEENA (CHAMBER OF GUF)",
                tier: "TIER 5+ / LEVIATHAN",
                faction: "WEENA / FORMOI",
                source_story: "Blowing Up The Galaxy (Ep XIX)",
                tagline: "Moon-eyed leviathan with braided hydra dreadlocks & spinning black-hole womb",
                description: "A multi-moon post-human titan whose cavernous esophagus swallows a 12 M_sun hypernova black hole, ringed by 16 jeweled mirrors and a purple vertical-slit third X-ray eye.",
                size_px: 64,
            },
            Self::AbominationBomber => MonsterLore {
                id: self,
                name: "ABOMINATION CLUSTER BOMBER",
                tier: "TIER 3 / KAMIKAZE",
                faction: "WEENA / FORMOI",
                source_story: "Patricia Tries (Ep XVIII)",
                tagline: "Xylophonic ribcage, 15-eyed jeweled crown, Hawking belly bomb",
                description: "Baseline post-human defector packing an evaporating Hawking micro-black-hole in a magnetic cage inside its belly, crowned with 15 terrified eyes and hundred-spined shoulders.",
                size_px: 48,
            },
            Self::OfficerMikeThing => MonsterLore {
                id: self,
                name: "OFFICER MIKE (FULL-THING)",
                tier: "TIER 2-3 / MEMETIC INFECTED",
                faction: "PATRICIA TRIE VECTOR",
                source_story: "You Never Go Full Blight (Ep XVII)",
                tagline: "Split-faced quicksilver bloom singing the Patricia Trie harmony",
                description: "Gunnery officer infected by a single blue beam from a Blight swarm. His skull splits open into chrome lichenous tendrils and a gibbering silver multi-mouth.",
                size_px: 48,
            },
            Self::JenkinsSwarmDrone => MonsterLore {
                id: self,
                name: "JENKINS SWARM NODE",
                tier: "TIER 4 / COMPUTRONIUM",
                faction: "JENKINS BLIGHT",
                source_story: "Macro-history / Patricia Tries",
                tagline: "Diamondoid poly-tetrahedral fractal hunter with infrared eye",
                description: "Asteroid-mass diamondoid computronium war-node replicated across ten million shrouded stars, relaying signed Patricia Trie hashes at light speed.",
                size_px: 32,
            },
            Self::SauronoidDragon => MonsterLore {
                id: self,
                name: "SAURONOID SPACE DRAGON",
                tier: "TIER 3 / FRONTIER SCOUT",
                faction: "DRUMMERS / COALITION",
                source_story: "White Dwarf Super Shotgun (Ep XXI)",
                tagline: "Fleik & Galvatron: crystal-nanite wings & glandular fusion jets",
                description: "Hermaphroditic space-faring dragons patrolling Kuiper perimeters with a panoply of thermal eyes along their necks, belching 15g fusion beams.",
                size_px: 48,
            },
            Self::GozerWebArray => MonsterLore {
                id: self,
                name: "GOZER WEB-DEFLECTOR",
                tier: "TIER 4 / DYSON MATRIX",
                faction: "DRUMMERS / COALITION",
                source_story: "White Dwarf Super Shotgun (Ep XXI)",
                tagline: "Billion-km polymerase web channeling star-core force fields",
                description: "Colossal orbital web-creature linking system habitats and stretching thin polymerase carapaces to scatter relativistic kill missile salvos.",
                size_px: 48,
            },
            Self::TitanColossus => MonsterLore {
                id: self,
                name: "TITAN COLOSSUS (FUSED)",
                tier: "TIER 6 / PERSEUS FUSION",
                faction: "TITANS OF OLYMPUS",
                source_story: "Perseus' Last Stand (Ep XIII)",
                tagline: "Multi-ego fused Kerr war-god with polar relativistic jet wings",
                description: "Desperate psychic-and-physical fusion of Perseus Arm Trans-Singularity Titans, doubling spin energy to unleash twin astrophysical jet wings against encircling swarms.",
                size_px: 64,
            },
            Self::GreatLibraryArchon => MonsterLore {
                id: self,
                name: "GREAT LIBRARY ARCHON",
                tier: "TIER 5-6 / CANTICLE KEEPER",
                faction: "THE GREAT LIBRARY",
                source_story: "Roast of The Great Library (Ep XIV)",
                tagline: "Golden Dyson-archive spire around a chaotic N-body lavalamp",
                description: "K-2.1 Canticle Keeper cluster guardian weaving ancestral simulation rings around a chaotically feeding multi-black-hole gravitational lens.",
                size_px: 48,
            },
            Self::BigRipperLeviathan => MonsterLore {
                id: self,
                name: "GORDIAN KNOT & KREEECK! GUNNERY",
                tier: "S:SKEWES / ESCHATON",
                faction: "6 ARCHETYPES (BIG RIPPERS)",
                source_story: "Big Rippers (Google Drive)",
                tagline: "Magmatter singularity surfboard + Kreeeck! scorpion dark-matter railgun",
                description: "Spiral-diving past an ultramassive event horizon seconds before the Big Rip, sporting glowing wormhole ports and a curling exotic-matter scorpion railgun.",
                size_px: 64,
            },
            Self::DrummerCruiser => MonsterLore {
                id: self,
                name: "SS TAGOMI / DRUMMER HUNTER",
                tier: "TIER 2-3 / HALO DRIVE",
                faction: "DRUMMERS / REMNANT",
                source_story: "You Never Go Full Blight (Ep XVII)",
                tagline: "Ramjet micro-black-hole cruiser with scorpion-tail railgun",
                description: "Captain Wicker's evacuation flagship and Drummer hunter-killer class: arcs relativistic ionized hydrogen from its caged ramjet core through a dorsal scorpion-tail railgun.",
                size_px: 48,
            },
            Self::AlfonsoVishnu => MonsterLore {
                id: self,
                name: "ALFONSO (SUPER-BORG VISHNU)",
                tier: "TIER 3 / TRIE HYBRID",
                faction: "BEL-AIR / PATRICIA HYBRID",
                source_story: "Patricia Tries (Ep XVIII)",
                tagline: "Hyper-limbed glowing bionanoborg: 'Now I am become time!'",
                description: "Empowered by Patricia Trie super-nanites after First Contact, multiplying arms into a radiant kinetic-combat form capable of defusing black-hole bombs and wrestling Abominations.",
                size_px: 48,
            },
        }
    }
}

/// Low-level integer pixel canvas with crisp symmetry, shapes, dithering, and auto-outlines.
pub struct PixelCanvas {
    pub w: i32,
    pub h: i32,
    pub data: Vec<[u8; 4]>,
}

impl PixelCanvas {
    pub fn new(w: u16, h: u16) -> Self {
        Self {
            w: w as i32,
            h: h as i32,
            data: vec![[0, 0, 0, 0]; (w as usize) * (h as usize)],
        }
    }

    #[inline]
    pub fn px(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let idx = (y * self.w + x) as usize;
        if c[3] == 255 {
            self.data[idx] = c;
        } else if c[3] > 0 {
            let dst = self.data[idx];
            let a = c[3] as f32 / 255.0;
            let inv = 1.0 - a;
            self.data[idx] = [
                (c[0] as f32 * a + dst[0] as f32 * inv).min(255.0) as u8,
                (c[1] as f32 * a + dst[1] as f32 * inv).min(255.0) as u8,
                (c[2] as f32 * a + dst[2] as f32 * inv).min(255.0) as u8,
                ((c[3] as f32 + dst[3] as f32 * inv).min(255.0)) as u8,
            ];
        }
    }

    /// Set pixel mirrored across horizontal midline `y` (for right-facing space ships)
    /// or vertical midline `x` (for front-facing bosses).
    #[inline]
    pub fn px_sym_x(&mut self, x: i32, y: i32, c: [u8; 4]) {
        self.px(x, y, c);
        self.px(self.w - 1 - x, y, c);
    }

    #[inline]
    pub fn px_sym_y(&mut self, x: i32, y: i32, c: [u8; 4]) {
        self.px(x, y, c);
        self.px(x, self.h - 1 - y, c);
    }

    pub fn rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: [u8; 4]) {
        for y in y0..(y0 + h) {
            for x in x0..(x0 + w) {
                self.px(x, y, c);
            }
        }
    }

    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: [u8; 4]) {
        let r2 = r * r;
        let x0 = (cx - r).floor() as i32;
        let x1 = (cx + r).ceil() as i32;
        let y0 = (cy - r).floor() as i32;
        let y1 = (cy + r).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.px(x, y, c);
                }
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 4]) {
        let x0 = (cx - rx).floor() as i32;
        let x1 = (cx + rx).ceil() as i32;
        let y0 = (cy - ry).floor() as i32;
        let y1 = (cy + ry).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5 - cx) / rx.max(0.5);
                let dy = (y as f32 + 0.5 - cy) / ry.max(0.5);
                if dx * dx + dy * dy <= 1.0 {
                    self.px(x, y, c);
                }
            }
        }
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r_out: f32, r_in: f32, c: [u8; 4]) {
        let ro2 = r_out * r_out;
        let ri2 = r_in * r_in;
        let x0 = (cx - r_out).floor() as i32;
        let x1 = (cx + r_out).ceil() as i32;
        let y0 = (cy - r_out).floor() as i32;
        let y1 = (cy + r_out).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 <= ro2 && d2 >= ri2 {
                    self.px(x, y, c);
                }
            }
        }
    }

    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thickness: f32, c: [u8; 4]) {
        let steps = ((x1 - x0).hypot(y1 - y0) * 1.6).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = x0 + (x1 - x0) * t;
            let y = y0 + (y1 - y0) * t;
            if thickness <= 1.05 {
                self.px(x.round() as i32, y.round() as i32, c);
            } else {
                self.disc(x, y, thickness * 0.5, c);
            }
        }
    }

    /// Tapered pixel spike from `(x0,y0)` with base half-width `bw` to tip `(x1,y1)`.
    pub fn spike(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, bw: f32, c: [u8; 4], hi: [u8; 4]) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx.hypot(dy).max(1.0);
        let nx = -dy / len;
        let ny = dx / len;
        let steps = (len * 1.8).ceil() as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let hw = bw * (1.0 - t);
            let cx = x0 + dx * t;
            let cy = y0 + dy * t;
            let span = hw.ceil() as i32;
            for k in -span..=span {
                let kf = k as f32;
                if kf.abs() <= hw + 0.3 {
                    let px = (cx + nx * kf).round() as i32;
                    let py = (cy + ny * kf).round() as i32;
                    let col = if kf < -hw * 0.25 { hi } else { c };
                    self.px(px, py, col);
                }
            }
        }
    }

    /// Draw a miniature stark-ink hollowed-eyed face (signature motif of Patrick's WDSS art).
    pub fn draw_hollow_face(&mut self, cx: i32, cy: i32, r: i32, glow: [u8; 4]) {
        let bone = [235, 228, 214, 255];
        let shade = [148, 138, 136, 255];
        let void = [14, 10, 20, 255];
        self.ellipse(cx as f32, cy as f32, r as f32, (r as f32) * 1.15, shade);
        self.ellipse(
            cx as f32 - 0.5,
            cy as f32 - 0.5,
            (r as f32 - 0.7).max(1.0),
            (r as f32 * 1.05 - 0.5).max(1.0),
            bone,
        );
        let ex = (r / 2).max(1);
        let ey = cy - (r / 5).max(1);
        self.disc((cx - ex) as f32, ey as f32, (r as f32 * 0.28).max(0.9), void);
        self.disc((cx + ex) as f32, ey as f32, (r as f32 * 0.28).max(0.9), void);
        self.px(cx - ex, ey, glow);
        self.px(cx + ex, ey, glow);
        // Nose & screaming/hollow mouth
        self.px(cx, cy, shade);
        self.rect(cx - (ex / 2).max(1), cy + (r / 3).max(1), ex.max(2), 1 + (r >= 4) as i32, void);
    }

    /// Add a crisp 1px dark outline around all opaque pixels for true 16-bit arcade legibility.
    pub fn add_outline(&mut self, outline: [u8; 4]) {
        let snapshot = self.data.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let idx = (y * self.w + x) as usize;
                if snapshot[idx][3] > 20 {
                    continue;
                }
                let mut touches = false;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0 && ny >= 0 && nx < self.w && ny < self.h {
                        if snapshot[(ny * self.w + nx) as usize][3] > 180 {
                            touches = true;
                            break;
                        }
                    }
                }
                if touches {
                    self.data[idx] = outline;
                }
            }
        }
    }

    pub fn to_image(&self) -> Image {
        let mut bytes = Vec::with_capacity(self.data.len() * 4);
        for px in &self.data {
            bytes.extend_from_slice(px);
        }
        Image {
            bytes,
            width: self.w as u16,
            height: self.h as u16,
        }
    }

    pub fn opaque_pixel_count(&self) -> usize {
        self.data.iter().filter(|p| p[3] > 128).count()
    }
}

// Retro Darksynth + Stark-Ink Monster Palette
const INK: [u8; 4] = [10, 8, 18, 255];
const BONE: [u8; 4] = [238, 232, 220, 255];
const BONE_SHADE: [u8; 4] = [160, 150, 146, 255];
const IRON: [u8; 4] = [68, 66, 86, 255];
const IRON_HI: [u8; 4] = [128, 128, 154, 255];
const IRON_DK: [u8; 4] = [34, 30, 48, 255];
const CRIMSON: [u8; 4] = [225, 28, 56, 255];
const BLOOD_DK: [u8; 4] = [120, 14, 34, 255];
const MAGENTA: [u8; 4] = [255, 36, 138, 255];
const VIOLET: [u8; 4] = [152, 66, 255, 255];
const VIOLET_DK: [u8; 4] = [64, 24, 126, 255];
const CYAN: [u8; 4] = [38, 240, 255, 255];
const CYAN_MID: [u8; 4] = [24, 148, 212, 255];
const CYAN_DK: [u8; 4] = [14, 62, 114, 255];
const GOLD: [u8; 4] = [255, 198, 58, 255];
const GOLD_DK: [u8; 4] = [178, 108, 24, 255];
const EMERALD: [u8; 4] = [48, 255, 148, 255];
const EMERALD_DK: [u8; 4] = [16, 128, 76, 255];
const ORANGE: [u8; 4] = [255, 112, 34, 255];
const WHITE_HOT: [u8; 4] = [255, 252, 245, 255];

/// Build the pixel canvas for a given monster & animation frame (`0..4`).
pub fn rasterize_monster(id: MonsterId, frame: usize) -> PixelCanvas {
    let f = frame % ANIM_FRAMES;
    let phase = f as f32 * std::f32::consts::FRAC_PI_2;
    let bob = (phase.sin() * 1.4).round() as i32;
    let pulse = 0.5 + 0.5 * phase.sin();

    match id {
        MonsterId::BlightSwarmAvatar => {
            // Directly inspired by Patrick's White Dwarf Super Shotgun ink illustration!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;
            let cy = 32.0 + bob as f32 * 0.5;

            // Back radial swarm of 16 huge protruding 1,000-km steel spikes
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0 + phase * 0.04;
                let len = if i % 2 == 0 { 29.0 } else { 24.0 };
                let x0 = cx + a.cos() * 11.0;
                let y0 = cy + a.sin() * 11.0;
                let x1 = cx + a.cos() * len;
                let y1 = cy + a.sin() * len;
                c.spike(x0, y0, x1, y1, 2.7, IRON_DK, BONE_SHADE);
            }

            // Writhing pale limbs fanning from the center (carousel of 100 arms)
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0 + 0.25 + (f as f32 * 0.08);
                let mx = cx + a.cos() * 17.0 + (a + 1.2).cos() * 3.0;
                let my = cy + a.sin() * 17.0 + (a + 1.2).sin() * 3.0;
                let ex = cx + a.cos() * 24.0;
                let ey = cy + a.sin() * 24.0;
                c.line(cx, cy, mx, my, 2.4, BONE_SHADE);
                c.line(mx, my, ex, ey, 2.0, BONE);
                c.disc(ex, ey, 1.5, BONE);
            }

            // Rotund dodecahedral studded iron core mass
            c.disc(cx, cy, 16.5, IRON_DK);
            c.disc(cx, cy, 14.5, IRON);
            c.ring(cx, cy, 15.0, 13.0, BONE_SHADE);

            // Crown of continent-sized hollowed faces (referencing the ink spread!)
            let eye_glow = if f % 2 == 0 { CRIMSON } else { MAGENTA };
            c.draw_hollow_face(21, 23 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(43, 23 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(22, 41 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(42, 41 + bob / 2, 4, eye_glow);
            // Central tri-head torso figure from the ink drawing
            c.draw_hollow_face(27, 25, 4, CRIMSON);
            c.draw_hollow_face(37, 25, 4, CRIMSON);
            c.draw_hollow_face(32, 23, 5, WHITE_HOT);
            // Spiked waist skirt & carved torso ribs
            c.rect(29, 30, 6, 8, BONE_SHADE);
            c.rect(30, 31, 4, 6, BONE);
            for k in -2..=2 {
                let a = std::f32::consts::FRAC_PI_2 + k as f32 * 0.42;
                c.spike(
                    cx + k as f32 * 2.0,
                    38.0,
                    cx + a.cos() * 14.0,
                    38.0 + a.sin() * 12.0,
                    2.0,
                    IRON_HI,
                    BONE,
                );
            }

            // Twin magnetic railgun cages holding 98%-Chandrasekhar White Dwarfs (left & right!)
            let charge = 4.5 + pulse * 1.6;
            for side in [-1.0_f32, 1.0_f32] {
                let wx = cx + side * 23.0;
                let wy = cy + side * (phase.sin() * 2.2);
                c.rect(wx as i32 - 5, wy as i32 - 6, 10, 12, IRON_DK);
                c.line(wx - 5.0, wy - 6.0, wx + 5.0, wy - 6.0, 1.2, GOLD);
                c.line(wx - 5.0, wy + 6.0, wx + 5.0, wy + 6.0, 1.2, GOLD);
                // White-hot degenerate white dwarf star inside the cage
                c.disc(wx, wy, charge, [80, 200, 255, 160]);
                c.disc(wx, wy, 3.2, CYAN);
                c.disc(wx, wy, 1.8, WHITE_HOT);
                // Arcing EM containment lightning
                c.line(cx + side * 14.0, cy, wx, wy, 1.0, [140, 240, 255, 220]);
            }

            c.add_outline(INK);
            c
        }

        MonsterId::GreatAuntWeena => {
            // Blowing Up The Galaxy: Moon-eyed leviathan with hydra dreadlocks,
            // purple third X-ray cat-eye, and jeweled Chamber of Guf black-hole womb!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;

            // Back 16-mirror golden receiver array behind her leviathan body
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0 + f as f32 * 0.12;
                let r = 27.5;
                let mx = cx + a.cos() * r;
                let my = 34.0 + a.sin() * r * 0.85;
                c.line(cx, 38.0, mx, my, 1.0, [255, 190, 60, 120]);
                c.disc(mx, my, 2.2, GOLD_DK);
                c.px(mx.round() as i32, my.round() as i32, if (i + f) % 3 == 0 { WHITE_HOT } else { GOLD });
            }

            // 6 writhing braided hydra dreadlocks tipped with snapping fanged mouths
            for side in [-1.0_f32, 1.0_f32] {
                for strand in 0..3 {
                    let s = strand as f32;
                    let base_x = cx + side * (8.0 + s * 2.5);
                    let base_y = 14.0 + s * 3.0;
                    let mid_x = cx + side * (19.0 + s * 3.0);
                    let mid_y = 10.0 + s * 9.0 + (phase + s).sin() * 3.0;
                    let tip_x = cx + side * (25.0 - s * 1.5);
                    let tip_y = 18.0 + s * 11.0 + (phase + s * 1.4).cos() * 3.2;
                    c.line(base_x, base_y, mid_x, mid_y, 3.0, VIOLET_DK);
                    c.line(mid_x, mid_y, tip_x, tip_y, 2.4, VIOLET);
                    // Snapping mouth at dreadlock tip
                    c.disc(tip_x, tip_y, 2.8, CRIMSON);
                    c.px(tip_x.round() as i32, tip_y.round() as i32, WHITE_HOT);
                }
            }

            // Leviathan neck, ribbed shoulders & gaping abdominal Chamber of Guf
            c.ellipse(cx, 38.0, 17.5, 17.0, VIOLET_DK);
            c.ellipse(cx, 38.0, 15.0, 14.5, [92, 42, 124, 255]);
            // T-rex multi-jointed arms gripping the seared edges of her abdomen
            c.line(18.0, 32.0, 14.0, 42.0, 2.6, BONE_SHADE);
            c.line(14.0, 42.0, 21.0, 44.0, 2.2, BONE);
            c.line(46.0, 32.0, 50.0, 42.0, 2.6, BONE_SHADE);
            c.line(50.0, 42.0, 43.0, 44.0, 2.2, BONE);

            // THE CHAMBER OF GUF: rainbow blue-shifted accretion ring + 12 M_sun black hole!
            let g_y = 40.0;
            c.ring(cx, g_y, 12.5, 9.5, [255, 64, 128, 220]);
            c.ring(cx, g_y, 10.0, 7.5, ORANGE);
            c.ring(cx, g_y, 8.2, 6.2, CYAN);
            c.ring(cx, g_y, 6.8, 5.2, WHITE_HOT);
            c.disc(cx, g_y, 5.2, INK);
            // Rotating jeweled mirror facets & escaping death-beam flare
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0 + phase * 0.5;
                c.px((cx + a.cos() * 11.0) as i32, (g_y + a.sin() * 11.0) as i32, GOLD);
            }
            if f % 2 == 1 {
                c.line(cx, g_y + 5.0, cx, 62.0, 2.2, [190, 240, 255, 220]);
                c.line(cx, g_y + 5.0, cx, 62.0, 1.0, WHITE_HOT);
            }

            // Bulbous skull head on top with glowing diamond eyes & purple 3rd X-ray cat-eye!
            let hy = 16.0 + bob as f32 * 0.5;
            c.ellipse(cx, hy, 11.5, 9.5, BONE_SHADE);
            c.ellipse(cx, hy - 0.8, 9.8, 8.2, BONE);
            // Twin huge glowing diamond eyes
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * 4.8;
                let ey = hy + 1.0;
                c.disc(ex, ey, 2.8, CYAN_DK);
                c.disc(ex, ey, 2.0, CYAN);
                c.px(ex as i32, ey as i32, WHITE_HOT);
            }
            // Third purple X-ray cat-eye on the forehead!
            c.ellipse(cx, hy - 4.2, 3.2, 2.2, VIOLET);
            c.ellipse(cx, hy - 4.2, 2.2, 1.4, MAGENTA);
            c.line(cx, hy - 5.6, cx, hy - 2.8, 1.0, INK); // vertical cat-eye slit
            // Astonished wide smiling maw
            c.ellipse(cx, hy + 5.4, 5.2, 2.1, INK);
            for tx in -3..=3 {
                if tx % 2 == 0 {
                    c.px(cx as i32 + tx, (hy + 4.3) as i32, WHITE_HOT);
                }
            }

            c.add_outline(INK);
            c
        }

        MonsterId::AbominationBomber => {
            // Patricia Tries: Mancubus belly Hawking bomb cage, xylophonic ribcage,
            // 15-eyed jeweled crown, hundred horny spined shoulders!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 25.0 + bob as f32 * 0.5;

            // Horny spined shoulders erupting outward
            for side in [-1.0_f32, 1.0_f32] {
                for s in 0..4 {
                    let a = if side < 0.0 {
                        2.5 + s as f32 * 0.35
                    } else {
                        0.64 - s as f32 * 0.35
                    };
                    c.spike(
                        cx + side * 9.0,
                        cy - 5.0 + s as f32 * 3.0,
                        cx + side * 9.0 + a.cos() * 11.0,
                        cy - 5.0 + s as f32 * 3.0 - a.sin() * 9.0,
                        2.0,
                        BLOOD_DK,
                        BONE,
                    );
                }
            }

            // Hulking bio-mechanical torso
            c.ellipse(cx, cy + 2.0, 14.5, 13.5, BLOOD_DK);
            c.ellipse(cx, cy + 1.0, 12.5, 11.5, [156, 36, 62, 255]);

            // Exposed xylophonic pale ribcage arching over the Hawking belly cage
            for r in 0..4 {
                let ry = cy - 2.0 + r as f32 * 3.2;
                c.line(cx - 11.0, ry, cx - 5.5, ry + 1.0, 1.5, BONE);
                c.line(cx + 11.0, ry, cx + 5.5, ry + 1.0, 1.5, BONE);
            }

            // Magnetic cage & blazing Hawking-radiation micro-black-hole in its belly!
            let flare = 4.2 + pulse * 2.2;
            c.disc(cx, cy + 4.0, flare + 2.0, [255, 140, 30, 130]);
            c.ring(cx, cy + 4.0, flare + 1.2, flare - 0.8, ORANGE);
            c.disc(cx, cy + 4.0, 3.6, GOLD);
            c.disc(cx, cy + 4.0, 2.2, if f % 2 == 0 { WHITE_HOT } else { MAGENTA });
            c.disc(cx, cy + 4.0, 1.2, INK);
            // Cage bars
            c.line(cx - 6.0, cy - 2.0, cx - 6.0, cy + 10.0, 1.2, IRON_HI);
            c.line(cx + 6.0, cy - 2.0, cx + 6.0, cy + 10.0, 1.2, IRON_HI);

            // 15-eyed jeweled crown head + melting mouth
            c.ellipse(cx, 11.0, 8.5, 6.2, VIOLET_DK);
            c.ellipse(cx, 11.0, 7.2, 5.0, [118, 42, 112, 255]);
            // Jeweled cluster of terrified glowing eyes
            for (ex, ey, col) in [
                (-5, 9, GOLD), (-2, 8, CRIMSON), (0, 7, WHITE_HOT), (2, 8, CRIMSON), (5, 9, GOLD),
                (-4, 11, CYAN), (-1, 10, MAGENTA), (1, 10, MAGENTA), (4, 11, CYAN),
                (-3, 12, GOLD), (0, 12, CRIMSON), (3, 12, GOLD),
            ] {
                c.px(cx as i32 + ex, ey, col);
            }
            // Reverse-thruster plasma glands at base
            for side in [-1.0_f32, 1.0_f32] {
                let flame = 4.0 + (f as f32 % 2.0) * 3.0;
                c.spike(cx + side * 6.0, 38.0, cx + side * 8.0, 38.0 + flame, 2.2, MAGENTA, WHITE_HOT);
            }

            c.add_outline(INK);
            c
        }

        MonsterId::OfficerMikeThing => {
            // You Never Go Full Blight: Split-faced chrome-nanite Thing with lichenous
            // tendrils, steel-blue uniform torso, and crimson Trie circuit veins!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;

            // Uniformed military lower torso (half-intact, half-corrupted)
            c.rect(16, 26, 16, 16, CYAN_DK);
            c.rect(18, 28, 12, 12, CYAN_MID);
            c.rect(22, 28, 4, 12, GOLD_DK); // uniform trim

            // Lunging quicksilver fungal-bloom tendrils erupting from arms & split skull!
            for i in 0..8 {
                let a = -std::f32::consts::PI + i as f32 * (std::f32::consts::PI / 7.0);
                let whip = (phase + i as f32 * 0.9).sin() * 3.0;
                let tx = cx + a.cos() * 20.0 + whip;
                let ty = 18.0 + a.sin() * 14.0;
                c.line(cx, 18.0, tx, ty, 2.2, IRON_HI);
                c.line(cx, 18.0, tx, ty, 1.0, WHITE_HOT);
                c.disc(tx, ty, 1.6, CRIMSON);
            }

            // Left half: square-jawed human face; Right half: split chrome nanite bloom!
            c.ellipse(20.5, 16.0, 5.5, 7.0, BONE_SHADE);
            c.ellipse(20.0, 15.5, 4.5, 6.0, BONE);
            c.px(19, 14, CYAN); // frantic eye
            // Split right half opening into gibbering silver multi-mouth
            c.ellipse(27.5, 16.0, 7.5 + pulse * 1.5, 8.5, IRON);
            c.ellipse(28.0, 16.0, 5.5 + pulse, 6.5, CRIMSON);
            c.ellipse(28.5, 16.0, 3.8, 4.5, INK);
            // Jagged metallic teeth inside the widening multi-mouth
            for k in -3..=3 {
                c.px(26 + (k & 1), 16 + k, WHITE_HOT);
                c.px(31 - (k & 1), 16 + k, WHITE_HOT);
            }
            // Crimson Patricia Trie circuit veins crawling down the chest
            c.line(24.0, 22.0, 28.0, 34.0, 1.2, CRIMSON);
            c.line(24.0, 26.0, 19.0, 36.0, 1.2, MAGENTA);

            c.add_outline(INK);
            c
        }

        MonsterId::JenkinsSwarmDrone => {
            // Obsidian diamondoid poly-tetrahedron with blood-red infrared eye
            let mut c = PixelCanvas::new(32, 32);
            let cx = 16.0;
            let cy = 16.0;

            // Orbiting micro-nanite swarm flecks
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.5;
                let r = 12.5 + (i % 2) as f32 * 1.8;
                c.px((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, if i % 2 == 0 { CRIMSON } else { IRON_HI });
            }

            // Sharp faceted diamondoid poly-tetrahedron body (pointing right)
            c.spike(10.0, cy, 29.0, cy, 9.0, IRON_DK, IRON_HI);
            c.spike(14.0, cy, 4.0, cy - 10.0, 4.5, IRON_DK, IRON);
            c.spike(14.0, cy, 4.0, cy + 10.0, 4.5, IRON_DK, IRON);
            c.disc(15.0, cy, 6.2, IRON);
            // Glowing infrared blood-red Patricia Trie eye
            c.disc(16.5, cy, 3.4, BLOOD_DK);
            c.disc(16.5, cy, 2.2, CRIMSON);
            c.px(17, cy as i32, if f % 2 == 0 { WHITE_HOT } else { ORANGE });

            c.add_outline(INK);
            c
        }

        MonsterId::SauronoidDragon => {
            // White Dwarf Super Shotgun (Fleik & Galvatron): Crystalline space dragon
            // with flapping luminous nano-wings, neck panoply of eyes, glandular fusion flame!
            let mut c = PixelCanvas::new(48, 48);
            let cy = 24.0;
            let wing_flap = (phase.sin() * 5.0).round();

            // Sweeping translucent crystal-nanite wings (top & bottom symmetric for top-down 2D!)
            for side in [-1.0_f32, 1.0_f32] {
                let wy_mid = cy + side * (14.0 + wing_flap * 0.5);
                let wy_tip = cy + side * (21.0 + wing_flap * 0.35);
                c.spike(22.0, cy, 13.0, wy_tip, 6.0, CYAN_DK, CYAN);
                c.line(23.0, cy + side * 3.0, 12.0, wy_tip, 1.5, EMERALD);
                c.line(20.0, cy + side * 3.0, 9.0, wy_mid, 1.2, WHITE_HOT);
                // Secondary wing membrane
                c.spike(17.0, cy + side * 4.0, 8.0, wy_mid, 3.5, EMERALD_DK, CYAN_MID);
            }

            // Sleek elongated serpentine dragon tail & glandular fusion thruster plume
            c.spike(16.0, cy, 3.0, cy + (phase.cos() * 2.5), 3.6, CYAN_DK, CYAN_MID);
            // Blue-white glandular fusion jet exhaust
            let jet = 6.0 + pulse * 4.0;
            c.spike(14.0, cy - 3.0, 14.0 - jet, cy - 4.0, 2.0, CYAN, WHITE_HOT);
            c.spike(14.0, cy + 3.0, 14.0 - jet, cy + 4.0, 2.0, CYAN, WHITE_HOT);

            // Elongated dragon body & neck lined with a panoply of glowing eyes!
            c.ellipse(23.0, cy, 9.0, 4.8, CYAN_MID);
            c.line(26.0, cy, 37.0, cy, 4.2, EMERALD_DK);
            c.line(26.0, cy - 0.5, 37.0, cy - 0.5, 2.5, EMERALD);
            for i in 0..4 {
                let ex = 27 + i * 2;
                c.px(ex, cy as i32 - 2, GOLD);
                c.px(ex, cy as i32 + 2, GOLD);
            }

            // Horned draconic skull & fusion mouth glow
            c.spike(35.0, cy, 44.0, cy, 4.0, CYAN, WHITE_HOT);
            c.spike(36.0, cy - 2.0, 32.0, cy - 7.0, 1.6, GOLD_DK, GOLD);
            c.spike(36.0, cy + 2.0, 32.0, cy + 7.0, 1.6, GOLD_DK, GOLD);
            c.px(39, cy as i32 - 1, MAGENTA);
            c.px(39, cy as i32 + 1, MAGENTA);

            c.add_outline(INK);
            c
        }

        MonsterId::GozerWebArray => {
            // White Dwarf Super Shotgun: Giant orbital web-creature with golden Dyson reflectors
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0;

            // 8 outstretched polymerase lattice legs & glowing web rings
            for ring_r in [10.0_f32, 17.5] {
                let col = if ring_r > 14.0 { [255, 198, 58, 170] } else { [152, 66, 255, 200] };
                for i in 0..8 {
                    let a0 = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                    let a1 = (i + 1) as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                    c.line(
                        cx + a0.cos() * ring_r,
                        cy + a0.sin() * ring_r,
                        cx + a1.cos() * ring_r,
                        cy + a1.sin() * ring_r,
                        1.1,
                        col,
                    );
                }
            }
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                let tx = cx + a.cos() * 21.5;
                let ty = cy + a.sin() * 21.5;
                c.line(cx, cy, tx, ty, 2.0, VIOLET_DK);
                c.line(cx, cy, tx, ty, 1.0, GOLD);
                c.disc(tx, ty, 2.2, if (i + f) % 2 == 0 { CYAN } else { GOLD });
            }
            // Central glowing neural-beacon core
            c.disc(cx, cy, 6.5, VIOLET);
            c.disc(cx, cy, 4.0 + pulse, GOLD);
            c.disc(cx, cy, 2.0, WHITE_HOT);

            c.add_outline(INK);
            c
        }

        MonsterId::TitanColossus => {
            // Episodes XII-XIII: Fused Perseus Arm Titan War-God with twin Kerr cores & jet wings!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;
            let cy = 32.0 + bob as f32 * 0.5;

            // Huge blazing polar relativistic jet wings
            for side in [-1.0_f32, 1.0_f32] {
                for feather in 0..4 {
                    let fy = cy - 12.0 + feather as f32 * 7.5;
                    let reach = 27.0 - feather as f32 * 2.5 + pulse * 2.0;
                    c.spike(
                        cx + side * 8.0,
                        fy,
                        cx + side * reach,
                        fy - 7.0 + feather as f32 * 4.0,
                        3.0,
                        MAGENTA,
                        GOLD,
                    );
                }
            }

            // Towering obsidian-and-gold armored chassis
            c.rect(23, 20, 18, 26, IRON_DK);
            c.rect(25, 22, 14, 22, IRON);
            // Golden shoulder pauldrons
            c.ellipse(20.0, 23.0, 6.0, 5.0, GOLD_DK);
            c.ellipse(44.0, 23.0, 6.0, 5.0, GOLD_DK);
            c.ellipse(20.0, 22.0, 4.0, 3.2, GOLD);
            c.ellipse(44.0, 22.0, 4.0, 3.2, GOLD);

            // Twin counter-rotating Kerr singularity cores in chest!
            for side in [-1.0_f32, 1.0_f32] {
                let kx = cx + side * 4.5;
                let ky = cy + 1.0;
                c.ring(kx, ky, 4.6, 2.8, CYAN);
                c.disc(kx, ky, 2.6, INK);
                c.px((kx + (phase * side).cos() * 3.5) as i32, (ky + (phase * side).sin() * 3.5) as i32, WHITE_HOT);
            }

            // Radiant golden halo & fused tri-visage crown
            c.ring(cx, 13.0, 10.5, 9.0, GOLD);
            c.draw_hollow_face(27, 14, 3, CYAN);
            c.draw_hollow_face(37, 14, 3, CYAN);
            c.draw_hollow_face(32, 13, 4, GOLD);

            // Twin thruster legs
            c.spike(27.0, 46.0, 25.0, 59.0 + pulse * 2.0, 3.0, CYAN, WHITE_HOT);
            c.spike(37.0, 46.0, 39.0, 59.0 + pulse * 2.0, 3.0, CYAN, WHITE_HOT);

            c.add_outline(INK);
            c
        }

        MonsterId::GreatLibraryArchon => {
            // Episode XIV: Canticle Keeper golden archive rings around N-body black-hole lavalamp
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0;

            // Concentric astrolabe Dyson archive rings
            c.ring(cx, cy, 20.5, 18.2, GOLD_DK);
            c.ring(cx, cy, 19.6, 18.8, GOLD);
            c.ring(cx, cy, 14.5, 12.8, CYAN_MID);

            // 4 cardinal archive spires
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + phase * 0.25;
                c.spike(cx + a.cos() * 14.0, cy + a.sin() * 14.0, cx + a.cos() * 23.0, cy + a.sin() * 23.0, 2.2, GOLD_DK, WHITE_HOT);
            }

            // Chaotic 3-body black-hole gravitational lavalamp core!
            c.disc(cx, cy, 11.0, [96, 30, 170, 170]);
            for k in 0..3 {
                let a = phase + k as f32 * std::f32::consts::TAU / 3.0;
                let bx = cx + a.cos() * 5.2;
                let by = cy + a.sin() * 5.2;
                c.ring(bx, by, 4.2, 2.6, if k == 0 { MAGENTA } else if k == 1 { CYAN } else { GOLD });
                c.disc(bx, by, 2.5, INK);
            }

            c.add_outline(INK);
            c
        }

        MonsterId::BigRipperLeviathan => {
            // Google Drive Big Rippers: Serpentine magmatter surfboard studded with wormholes
            // + Kreeeck!'s curled spiky emerald scorpion railgun + Planck cellular automaton aura!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;

            // Planck-scale 5D cellular-automaton neon disco gliders around the perimeter
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0 + phase * 0.35;
                let r = 24.0 + ((i + f) % 3) as f32 * 2.5;
                let gx = (cx + a.cos() * r) as i32;
                let gy = (32.0 + a.sin() * r) as i32;
                let col = match (i + f) % 3 {
                    0 => CYAN,
                    1 => MAGENTA,
                    _ => EMERALD,
                };
                c.rect(gx, gy, 2, 2, col);
            }

            // Serpentine magmatter singularity surfboard hull (sleek diagonal sweep)
            c.line(10.0, 46.0, 54.0, 26.0, 9.5, VIOLET_DK);
            c.line(12.0, 45.0, 52.0, 27.0, 6.2, IRON_HI);
            c.line(14.0, 44.0, 50.0, 28.0, 2.6, CYAN);

            // String-of-pearls wormhole mouths along the board
            for i in 0..5 {
                let t = 0.16 + i as f32 * 0.17;
                let wx = 10.0 + 44.0 * t;
                let wy = 46.0 - 20.0 * t;
                c.disc(wx, wy, 3.3, MAGENTA);
                c.disc(wx, wy, 2.0, INK);
                c.px(wx as i32, wy as i32, if (i + f) % 2 == 0 { WHITE_HOT } else { CYAN });
            }

            // Kreeeck!'s curling spiky emerald scorpion dark-matter railgun arcing overhead!
            let tail_pts = [
                (22.0, 38.0),
                (14.0, 28.0),
                (18.0, 16.0),
                (30.0, 11.0 + bob as f32),
                (44.0, 14.0 + bob as f32),
            ];
            for w in tail_pts.windows(2) {
                c.line(w[0].0, w[0].1, w[1].0, w[1].1, 4.4, EMERALD_DK);
                c.line(w[0].0, w[0].1, w[1].0, w[1].1, 2.2, EMERALD);
            }
            // Spiky emerald thorns & exotic-matter stinger flare
            c.spike(18.0, 16.0, 11.0, 10.0, 2.2, EMERALD_DK, EMERALD);
            c.spike(30.0, 11.0, 28.0, 4.0, 2.2, EMERALD_DK, EMERALD);
            c.spike(44.0, 14.0 + bob as f32, 57.0, 12.0 + bob as f32, 3.2, MAGENTA, WHITE_HOT);
            // Surfing Firewall plasma wake beneath board
            c.line(8.0, 52.0, 46.0, 36.0, 2.5, ORANGE);
            c.line(12.0, 55.0, 42.0, 42.0, 1.5, GOLD);

            c.add_outline(INK);
            c
        }

        MonsterId::DrummerCruiser => {
            // Player Ship (SS Tagomi / Bel-Air Hunter-Killer, facing RIGHT +X!)
            let mut c = PixelCanvas::new(48, 48);
            let cy = 24.0;

            // Ramjet micro-black-hole plasma afterburner plume (left stern)
            let flame = 8.0 + pulse * 5.0;
            c.spike(13.0, cy, 13.0 - flame, cy, 5.2, MAGENTA, WHITE_HOT);
            c.spike(14.0, cy - 6.0, 14.0 - flame * 0.7, cy - 7.0, 2.4, CYAN, WHITE_HOT);
            c.spike(14.0, cy + 6.0, 14.0 - flame * 0.7, cy + 7.0, 2.4, CYAN, WHITE_HOT);

            // Swept retro-arcade starfighter wings
            c.spike(24.0, cy, 11.0, cy - 17.0, 5.5, CYAN_DK, CYAN_MID);
            c.spike(24.0, cy, 11.0, cy + 17.0, 5.5, CYAN_DK, CYAN_MID);
            c.line(23.0, cy - 5.0, 13.0, cy - 15.0, 1.6, CYAN);
            c.line(23.0, cy + 5.0, 13.0, cy + 15.0, 1.6, CYAN);

            // Armored titanium-cyan fuselage needle nose
            c.spike(14.0, cy, 44.0, cy, 6.8, IRON, BONE);
            c.spike(18.0, cy, 42.0, cy, 4.2, CYAN_MID, CYAN);
            c.line(20.0, cy, 43.0, cy, 1.4, WHITE_HOT);

            // Caged ramjet black-hole engine core in stern
            c.disc(16.0, cy, 4.4, GOLD);
            c.disc(16.0, cy, 2.8, ORANGE);
            c.disc(16.0, cy, 1.6, INK);

            // Officer Mike's arcing magnetic scorpion-tail exhaust railgun over dorsal spine
            c.line(16.0, cy - 4.0, 22.0, cy - 11.0, 2.2, GOLD_DK);
            c.line(22.0, cy - 11.0, 34.0, cy - 8.0, 2.0, GOLD);
            c.disc(35.0, cy - 8.0, 2.0, if f % 2 == 0 { WHITE_HOT } else { CYAN });

            // Crimson cockpit visor
            c.ellipse(31.0, cy, 3.6, 2.0, CRIMSON);
            c.px(32, cy as i32, WHITE_HOT);

            c.add_outline(INK);
            c
        }

        MonsterId::AlfonsoVishnu => {
            // Patricia Tries / M3 Boxing Hero: Multi-armed glowing super-borg Alfonso!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0 + bob as f32 * 0.5;

            // Radiant Patricia Trie fractal halo behind Alfonso
            c.ring(cx, cy - 2.0, 18.0 + pulse * 1.5, 16.5, [48, 255, 180, 150]);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 + phase * 0.25;
                c.px((cx + a.cos() * 19.5) as i32, (cy - 2.0 + a.sin() * 19.5) as i32, GOLD);
            }

            // 6 multiplied kinetic striker arms ("Now I am become time!")
            for side in [-1.0_f32, 1.0_f32] {
                for arm in 0..3 {
                    let a_off = (arm as f32 - 1.0) * 0.55 + (phase + arm as f32).sin() * 0.14;
                    let sx = cx + side * 5.0;
                    let sy = cy - 4.0 + arm as f32 * 3.0;
                    let ex = cx + side * (16.5 + (arm == 1) as i32 as f32 * 4.5);
                    let ey = sy + a_off * 14.0;
                    c.line(sx, sy, ex, ey, 2.6, CYAN_MID);
                    c.line(sx, sy, ex, ey, 1.2, EMERALD);
                    // Blazing kinetic fist gauntlet
                    c.disc(ex, ey, 2.8, GOLD);
                    c.disc(ex, ey, 1.5, WHITE_HOT);
                }
            }

            // Glowing nano-armored humanoid core & golden Trie circuit chest stencil
            c.ellipse(cx, cy + 1.0, 6.5, 9.5, CYAN_DK);
            c.ellipse(cx, cy, 5.2, 8.0, CYAN);
            c.line(cx, cy - 6.0, cx, cy + 6.0, 1.3, GOLD);
            c.line(cx - 3.5, cy - 1.0, cx + 3.5, cy - 1.0, 1.3, GOLD);
            // Head with blazing cyber-visor
            c.disc(cx, cy - 10.5, 4.5, BONE);
            c.rect(cx as i32 - 3, (cy - 11.5) as i32, 7, 2, MAGENTA);
            c.px(cx as i32, (cy - 11.0) as i32, WHITE_HOT);
            // Thruster boots
            c.spike(cx - 3.0, cy + 10.0, cx - 4.0, cy + 18.0 + pulse * 2.0, 2.2, CYAN, WHITE_HOT);
            c.spike(cx + 3.0, cy + 10.0, cx + 4.0, cy + 18.0 + pulse * 2.0, 2.2, CYAN, WHITE_HOT);

            c.add_outline(INK);
            c
        }
    }
}

/// Rasterize crisp 32x32 animated M3 Boxing sprites for each `MorphForm` (player or foe palette).
pub fn rasterize_morph_form(form: MorphForm, is_player: bool, frame: usize) -> PixelCanvas {
    let mut c = PixelCanvas::new(32, 32);
    let cx = 16.0;
    let cy = 16.0;
    let phase = (frame % ANIM_FRAMES) as f32 * std::f32::consts::FRAC_PI_2;
    let pulse = 0.5 + 0.5 * phase.sin();

    let (pri, mid, dk, accent) = if is_player {
        (CYAN, CYAN_MID, CYAN_DK, GOLD)
    } else {
        (ORANGE, CRIMSON, BLOOD_DK, MAGENTA)
    };

    match form {
        MorphForm::Streamlined => {
            // Blazing needle-jet bionanoborg facing RIGHT (+X)
            let flame = 4.0 + pulse * 4.0;
            c.spike(9.0, cy, 9.0 - flame, cy, 3.0, accent, WHITE_HOT);
            c.spike(8.0, cy, 30.0, cy, 6.2, dk, pri);
            c.spike(11.0, cy, 28.0, cy, 3.4, mid, WHITE_HOT);
            c.spike(15.0, cy - 3.0, 7.0, cy - 11.0, 2.6, dk, pri);
            c.spike(15.0, cy + 3.0, 7.0, cy + 11.0, 2.6, dk, pri);
        }
        MorphForm::AegisGuard => {
            // Heavy hexagonal diamondoid phalanx shield carapace
            c.disc(cx, cy, 12.5, dk);
            c.ring(cx, cy, 13.0, 10.2, accent);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 + phase * 0.12;
                c.line(cx, cy, cx + a.cos() * 12.0, cy + a.sin() * 12.0, 1.4, accent);
            }
            c.disc(cx, cy, 6.5, mid);
            c.disc(cx + 2.0, cy, 3.0, WHITE_HOT);
        }
        MorphForm::StrikerLimb => {
            // Hyper-limbed melee brawler with huge forward kinetic striker fist/blade!
            c.disc(12.0, cy, 7.2, dk);
            c.disc(12.0, cy, 5.4, pri);
            // Extended pulsing striker lance/fist
            let ext = 27.0 + pulse * 3.0;
            c.line(14.0, cy, ext, cy, 3.6, accent);
            c.line(14.0, cy, ext, cy, 1.5, WHITE_HOT);
            c.disc(ext - 1.0, cy, 3.5, GOLD);
            // Swept secondary balance limbs
            c.line(12.0, cy - 4.0, 19.0, cy - 10.0, 2.0, mid);
            c.line(12.0, cy + 4.0, 19.0, cy + 10.0, 2.0, mid);
        }
        MorphForm::SwarmErode => {
            // Corrosive emerald-violet nanite cloud & writhing tendrils
            let cloud = if is_player { EMERALD } else { VIOLET };
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::TAU / 10.0 + phase * 0.5;
                let r = 8.5 + ((i + frame) % 3) as f32 * 2.0;
                c.line(cx, cy, cx + a.cos() * r, cy + a.sin() * r, 1.6, cloud);
                c.disc(cx + a.cos() * r, cy + a.sin() * r, 1.6, accent);
            }
            c.disc(cx, cy, 6.2, dk);
            c.disc(cx, cy, 4.2, pri);
            c.px(cx as i32 + 2, cy as i32 - 1, WHITE_HOT);
            c.px(cx as i32 + 2, cy as i32 + 1, WHITE_HOT);
        }
        MorphForm::SingularityCore => {
            // Blazing violet-gold event-horizon halo core with smoothly rotating orbital arcs!
            let rot = (frame % ANIM_FRAMES) as f32 * (std::f32::consts::FRAC_PI_4 * 0.5);
            c.ring(cx, cy, 13.0 + pulse * 0.8, 10.0, VIOLET);
            c.ring(cx, cy, 10.2, 8.2, accent);
            c.disc(cx, cy, 7.6, INK);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + rot;
                c.disc(cx + a.cos() * 11.0, cy + a.sin() * 11.0, 2.0, WHITE_HOT);
            }
        }
    }

    c.add_outline(INK);
    c
}

/// GPU-ready nearest-neighbor pixel-art texture cache loaded once on Macroquad startup.
pub struct SpriteAtlas {
    monsters: Vec<[Texture2D; ANIM_FRAMES]>,
    player_morphs: Vec<[Texture2D; ANIM_FRAMES]>,
    enemy_morphs: Vec<[Texture2D; ANIM_FRAMES]>,
}

impl SpriteAtlas {
    pub fn build() -> Self {
        let make_tex = |canvas: PixelCanvas| {
            let tex = Texture2D::from_image(&canvas.to_image());
            tex.set_filter(FilterMode::Nearest);
            tex
        };

        let monsters = MonsterId::ALL
            .iter()
            .map(|&id| std::array::from_fn(|f| make_tex(rasterize_monster(id, f))))
            .collect();

        let player_morphs = MorphForm::ALL
            .iter()
            .map(|&form| std::array::from_fn(|f| make_tex(rasterize_morph_form(form, true, f))))
            .collect();

        let enemy_morphs = MorphForm::ALL
            .iter()
            .map(|&form| std::array::from_fn(|f| make_tex(rasterize_morph_form(form, false, f))))
            .collect();

        Self {
            monsters,
            player_morphs,
            enemy_morphs,
        }
    }

    pub fn monster_tex(&self, id: MonsterId, frame: usize) -> &Texture2D {
        let idx = MonsterId::ALL.iter().position(|&m| m == id).unwrap_or(0);
        &self.monsters[idx][frame % ANIM_FRAMES]
    }

    pub fn morph_tex(&self, form: MorphForm, is_player: bool, frame: usize) -> &Texture2D {
        let idx = MorphForm::ALL.iter().position(|&m| m == form).unwrap_or(0);
        if is_player {
            &self.player_morphs[idx][frame % ANIM_FRAMES]
        } else {
            &self.enemy_morphs[idx][frame % ANIM_FRAMES]
        }
    }

    pub fn draw_monster(
        &self,
        id: MonsterId,
        frame: usize,
        center: Vec2,
        draw_size: f32,
        rotation_rad: f32,
        tint: Color,
    ) {
        let tex = self.monster_tex(id, frame);
        draw_texture_ex(
            tex,
            center.x - draw_size * 0.5,
            center.y - draw_size * 0.5,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(draw_size, draw_size)),
                rotation: rotation_rad,
                pivot: Some(center),
                ..Default::default()
            },
        );
    }

    pub fn draw_morph(
        &self,
        form: MorphForm,
        is_player: bool,
        frame: usize,
        center: Vec2,
        draw_size: f32,
        rotation_rad: f32,
        tint: Color,
    ) {
        let tex = self.morph_tex(form, is_player, frame);
        draw_texture_ex(
            tex,
            center.x - draw_size * 0.5,
            center.y - draw_size * 0.5,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(draw_size, draw_size)),
                rotation: rotation_rad,
                pivot: Some(center),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_monster_and_morph_has_distinct_nonempty_animated_frames() {
        for id in MonsterId::ALL {
            let lore = id.lore();
            let f0 = rasterize_monster(id, 0);
            let f1 = rasterize_monster(id, 1);
            assert_eq!(f0.w as u16, lore.size_px);
            assert_eq!(f0.h as u16, lore.size_px);
            assert!(
                f0.opaque_pixel_count() > 140,
                "{:?} has too few opaque pixels: {}",
                id,
                f0.opaque_pixel_count()
            );
            assert_ne!(f0.data, f1.data, "{:?} frame 0 and 1 should animate", id);
        }
        for form in MorphForm::ALL {
            for is_player in [true, false] {
                let c0 = rasterize_morph_form(form, is_player, 0);
                let c1 = rasterize_morph_form(form, is_player, 1);
                assert!(c0.opaque_pixel_count() > 80);
                assert_ne!(c0.data, c1.data);
            }
        }
    }
}
