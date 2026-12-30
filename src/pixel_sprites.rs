//! Procedural multi-frame 16-bit SNES pixel-art monster, flagship, and M3 transhuman
//! morphogenesis sprite atlas.
//!
//! Every sprite is rasterized deterministically at crisp pixel resolution with
//! `FilterMode::Nearest`, 5-tone hue-shifted SNES color ramps, top-left directional
//! shading with Bayer 2x2 ordered dithering, specular highlights, selective colored
//! outlines ("selout"), and 4 animation frames.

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

/// 5-tone hue-shifted SNES color ramp (deep cool shadow -> dark -> mid -> warm lit -> specular).
#[derive(Clone, Copy)]
struct SnesRamp {
    deep: [u8; 4],
    dark: [u8; 4],
    mid: [u8; 4],
    lit: [u8; 4],
    spec: [u8; 4],
}

impl SnesRamp {
    #[inline]
    fn sample(self, shade: f32, x: i32, y: i32) -> [u8; 4] {
        // 2x2 Bayer ordered pixel dithering gives authentic 16-bit SNES metallic/organic texture!
        let bayer = match ((x & 1) << 1) | (y & 1) {
            0 => -0.055,
            3 => -0.015,
            1 => 0.025,
            _ => 0.060,
        };
        let s = (shade + bayer).clamp(0.0, 1.0);
        if s < 0.22 {
            self.deep
        } else if s < 0.44 {
            self.dark
        } else if s < 0.68 {
            self.mid
        } else if s < 0.89 {
            self.lit
        } else {
            self.spec
        }
    }
}

// 16-bit SNES Hue-Shifted Color Ramps (Chrono Trigger / Mega Man X / Super Metroid inspired)
const RAMP_CHROME: SnesRamp = SnesRamp {
    deep: [24, 24, 46, 255],
    dark: [56, 62, 92, 255],
    mid: [118, 130, 166, 255],
    lit: [194, 212, 238, 255],
    spec: [248, 252, 255, 255],
};
const RAMP_OBSIDIAN: SnesRamp = SnesRamp {
    deep: [16, 14, 30, 255],
    dark: [36, 32, 58, 255],
    mid: [70, 68, 98, 255],
    lit: [122, 126, 158, 255],
    spec: [190, 200, 230, 255],
};
const RAMP_COBALT: SnesRamp = SnesRamp {
    deep: [10, 26, 68, 255],
    dark: [18, 66, 138, 255],
    mid: [30, 136, 214, 255],
    lit: [72, 224, 255, 255],
    spec: [224, 252, 255, 255],
};
const RAMP_GOLD: SnesRamp = SnesRamp {
    deep: [74, 34, 14, 255],
    dark: [148, 82, 22, 255],
    mid: [226, 154, 36, 255],
    lit: [255, 216, 86, 255],
    spec: [255, 250, 210, 255],
};
const RAMP_CRIMSON: SnesRamp = SnesRamp {
    deep: [58, 10, 28, 255],
    dark: [130, 20, 44, 255],
    mid: [206, 38, 68, 255],
    lit: [255, 102, 118, 255],
    spec: [255, 218, 212, 255],
};
const RAMP_ORANGE: SnesRamp = SnesRamp {
    deep: [78, 22, 16, 255],
    dark: [164, 52, 20, 255],
    mid: [236, 108, 32, 255],
    lit: [255, 178, 64, 255],
    spec: [255, 244, 186, 255],
};
const RAMP_VIOLET: SnesRamp = SnesRamp {
    deep: [34, 12, 66, 255],
    dark: [74, 28, 134, 255],
    mid: [134, 62, 212, 255],
    lit: [206, 128, 255, 255],
    spec: [248, 224, 255, 255],
};
const RAMP_EMERALD: SnesRamp = SnesRamp {
    deep: [10, 46, 44, 255],
    dark: [18, 106, 76, 255],
    mid: [38, 192, 124, 255],
    lit: [104, 255, 176, 255],
    spec: [224, 255, 238, 255],
};
const RAMP_BONE: SnesRamp = SnesRamp {
    deep: [66, 56, 72, 255],
    dark: [122, 110, 120, 255],
    mid: [186, 176, 174, 255],
    lit: [232, 226, 214, 255],
    spec: [255, 252, 244, 255],
};
const RAMP_SKIN: SnesRamp = SnesRamp {
    deep: [84, 42, 42, 255],
    dark: [148, 86, 72, 255],
    mid: [208, 146, 118, 255],
    lit: [242, 194, 162, 255],
    spec: [255, 234, 214, 255],
};

// Direct neon / accent colors
const INK: [u8; 4] = [10, 8, 20, 255];
const IRON_DK: [u8; 4] = [34, 30, 52, 255];
const CRIMSON: [u8; 4] = [236, 36, 68, 255];
const MAGENTA: [u8; 4] = [255, 42, 154, 255];
const CYAN: [u8; 4] = [56, 240, 255, 255];
const CYAN_DK: [u8; 4] = [14, 56, 116, 255];
const GOLD: [u8; 4] = [255, 206, 66, 255];
const EMERALD: [u8; 4] = [64, 255, 162, 255];
const ORANGE: [u8; 4] = [255, 120, 38, 255];
const WHITE_HOT: [u8; 4] = [255, 252, 246, 255];

/// Low-level integer pixel canvas with 16-bit SNES directional shading, dithering & selective outlines.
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

    /// 3D-shaded SNES ellipsoid with top-left key light, rim bounce, and Bayer 2x2 pixel dithering.
    fn shaded_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ramp: SnesRamp) {
        let x0 = (cx - rx).floor() as i32;
        let x1 = (cx + rx).ceil() as i32;
        let y0 = (cy - ry).floor() as i32;
        let y1 = (cy + ry).ceil() as i32;
        let irx = 1.0 / rx.max(0.6);
        let iry = 1.0 / ry.max(0.6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let nx = (x as f32 + 0.5 - cx) * irx;
                let ny = (y as f32 + 0.5 - cy) * iry;
                let d2 = nx * nx + ny * ny;
                if d2 <= 1.0 {
                    let nz = (1.0 - d2).sqrt();
                    let diff = (-0.58 * nx - 0.62 * ny + 0.53 * nz).clamp(0.0, 1.0);
                    let rim = if d2 > 0.72 && (nx + ny) > 0.3 { 0.14 } else { 0.0 };
                    let spec = (-0.42 * nx - 0.48 * ny + 0.77 * nz).max(0.0).powi(8) * 0.42;
                    let shade = (0.14 + 0.76 * diff + rim + spec).clamp(0.0, 1.0);
                    self.px(x, y, ramp.sample(shade, x, y));
                }
            }
        }
    }

    /// 3D-shaded SNES sphere.
    fn shaded_sphere(&mut self, cx: f32, cy: f32, r: f32, ramp: SnesRamp) {
        self.shaded_ellipse(cx, cy, r, r, ramp);
    }

    /// Bevelled 16-bit SNES metallic armor plate with specular top-left bevel and recessed shadow edge.
    fn shaded_plate(&mut self, x0: i32, y0: i32, w: i32, h: i32, ramp: SnesRamp) {
        if w <= 0 || h <= 0 {
            return;
        }
        let wf = (w - 1).max(1) as f32;
        let hf = (h - 1).max(1) as f32;
        for dy in 0..h {
            for dx in 0..w {
                let x = x0 + dx;
                let y = y0 + dy;
                let u = dx as f32 / wf;
                let v = dy as f32 / hf;
                let col = if dy == 0 || dx == 0 {
                    if dx + dy <= 2 { ramp.spec } else { ramp.lit }
                } else if dy == h - 1 || dx == w - 1 {
                    ramp.deep
                } else {
                    let shade = (0.86 - 0.36 * u - 0.34 * v).clamp(0.15, 0.92);
                    ramp.sample(shade, x, y)
                };
                self.px(x, y, col);
            }
        }
    }

    /// 3D-shaded cylindrical capsule limb / tendril / barrel with directional highlight along its spine.
    fn shaded_capsule(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, ramp: SnesRamp) {
        let vx = x1 - x0;
        let vy = y1 - y0;
        let len2 = (vx * vx + vy * vy).max(1e-4);
        let min_x = (x0.min(x1) - r).floor() as i32;
        let max_x = (x0.max(x1) + r).ceil() as i32;
        let min_y = (y0.min(y1) - r).floor() as i32;
        let max_y = (y0.max(y1) + r).ceil() as i32;
        let inv_r = 1.0 / r.max(0.5);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let t = (((px - x0) * vx + (py - y0) * vy) / len2).clamp(0.0, 1.0);
                let cx = x0 + vx * t;
                let cy = y0 + vy * t;
                let dx = (px - cx) * inv_r;
                let dy = (py - cy) * inv_r;
                let d2 = dx * dx + dy * dy;
                if d2 <= 1.0 {
                    let nz = (1.0 - d2).sqrt();
                    let diff = (-0.56 * dx - 0.60 * dy + 0.57 * nz).clamp(0.0, 1.0);
                    let shade = (0.16 + 0.78 * diff + 0.10 * (1.0 - t * 0.35)).clamp(0.0, 1.0);
                    self.px(x, y, ramp.sample(shade, x, y));
                }
            }
        }
    }

    /// Faceted 3D-shaded blade / starfighter wing / spike with lit top bevel and shaded lower facet.
    fn shaded_blade(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, bw: f32, ramp: SnesRamp) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx.hypot(dy).max(1.0);
        let nx = -dy / len;
        let ny = dx / len;
        let steps = (len * 2.0).ceil() as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let hw = bw * (1.0 - t);
            let cx = x0 + dx * t;
            let cy = y0 + dy * t;
            let span = hw.ceil() as i32;
            for k in -span..=span {
                let kf = k as f32;
                if kf.abs() <= hw + 0.35 {
                    let px = (cx + nx * kf).round() as i32;
                    let py = (cy + ny * kf).round() as i32;
                    let u = if hw > 0.25 { kf / hw } else { 0.0 };
                    // Facet ridge along center: top/left side catches key light, bottom side shaded!
                    let ridge = 1.0 - u.abs() * 0.55;
                    let side_bias = (-nx * u * 0.35 - ny * u * 0.45).clamp(-0.35, 0.35);
                    let shade = (0.34 + 0.42 * ridge + side_bias + 0.14 * t).clamp(0.05, 0.98);
                    self.px(px, py, ramp.sample(shade, px, py));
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

    fn shaded_ring(&mut self, cx: f32, cy: f32, r_out: f32, r_in: f32, ramp: SnesRamp) {
        let ro2 = r_out * r_out;
        let ri2 = r_in * r_in;
        let x0 = (cx - r_out).floor() as i32;
        let x1 = (cx + r_out).ceil() as i32;
        let y0 = (cy - r_out).floor() as i32;
        let y1 = (cy + r_out).ceil() as i32;
        let mid_r = 0.5 * (r_out + r_in);
        let half_w = (0.5 * (r_out - r_in)).max(0.5);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 <= ro2 && d2 >= ri2 {
                    let r = d2.sqrt().max(0.1);
                    let tube = (1.0 - ((r - mid_r) / half_w).powi(2)).max(0.0).sqrt();
                    let dir_l = (-0.55 * (dx / r) - 0.62 * (dy / r)) * 0.35 + 0.52;
                    let shade = (dir_l * 0.65 + tube * 0.42).clamp(0.05, 0.98);
                    self.px(x, y, ramp.sample(shade, x, y));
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

    /// Sculpted SNES hollowed-eyed stark-ink face (signature motif of *White Dwarf Super Shotgun*).
    pub fn draw_hollow_face(&mut self, cx: i32, cy: i32, r: i32, glow: [u8; 4]) {
        let void = [14, 10, 22, 255];
        self.shaded_ellipse(cx as f32, cy as f32, r as f32, (r as f32) * 1.15, RAMP_BONE);
        let ex = (r / 2).max(1);
        let ey = cy - (r / 5).max(1);
        self.disc((cx - ex) as f32, ey as f32, (r as f32 * 0.30).max(0.95), void);
        self.disc((cx + ex) as f32, ey as f32, (r as f32 * 0.30).max(0.95), void);
        self.px(cx - ex, ey, glow);
        self.px(cx + ex, ey, glow);
        self.px(cx, cy, RAMP_BONE.dark);
        self.rect(cx - (ex / 2).max(1), cy + (r / 3).max(1), ex.max(2), 1 + (r >= 4) as i32, void);
    }

    /// Selective colored 16-bit SNES outline ("selout"): derives a dark hue-shifted border
    /// from the brightest adjacent opaque pixel so outlines look richly integrated, not harsh black.
    pub fn add_selective_outline(&mut self) {
        let snapshot = self.data.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let idx = (y * self.w + x) as usize;
                if snapshot[idx][3] > 28 {
                    continue;
                }
                let mut best: Option<[u8; 4]> = None;
                let mut best_luma = 0u32;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0 && ny >= 0 && nx < self.w && ny < self.h {
                        let nb = snapshot[(ny * self.w + nx) as usize];
                        if nb[3] > 175 {
                            let l = nb[0] as u32 + nb[1] as u32 + nb[2] as u32;
                            if l >= best_luma {
                                best_luma = l;
                                best = Some(nb);
                            }
                        }
                    }
                }
                if let Some(nb) = best {
                    // Cool-shifted deep outline (22% of neighbor RGB + indigo shadow floor)
                    let r = ((nb[0] as u32 * 22) / 100 + 8).min(56) as u8;
                    let g = ((nb[1] as u32 * 20) / 100 + 7).min(52) as u8;
                    let b = ((nb[2] as u32 * 28) / 100 + 18).min(78) as u8;
                    self.data[idx] = [r, g, b, 255];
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

/// Build the 16-bit SNES pixel canvas for a given monster/hero & animation frame (`0..4`).
pub fn rasterize_monster(id: MonsterId, frame: usize) -> PixelCanvas {
    let f = frame % ANIM_FRAMES;
    let phase = f as f32 * std::f32::consts::FRAC_PI_2;
    let bob = (phase.sin() * 1.4).round() as i32;
    let pulse = 0.5 + 0.5 * phase.sin();

    match id {
        MonsterId::BlightSwarmAvatar => {
            // SNES Boss: 100-armed many-faced iron-and-bone duodecahedron wielding twin white dwarfs
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;
            let cy = 32.0 + bob as f32 * 0.5;

            // Back radial crown of 16 faceted steel spikes
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0 + phase * 0.04;
                let len = if i % 2 == 0 { 29.0 } else { 24.5 };
                c.shaded_blade(
                    cx + a.cos() * 11.0,
                    cy + a.sin() * 11.0,
                    cx + a.cos() * len,
                    cy + a.sin() * len,
                    2.8,
                    if i % 2 == 0 { RAMP_CHROME } else { RAMP_OBSIDIAN },
                );
            }

            // 12 articulated shaded bone-arm carousel reaching outward
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0 + 0.25 + (f as f32 * 0.08);
                let mx = cx + a.cos() * 16.5 + (a + 1.2).cos() * 3.0;
                let my = cy + a.sin() * 16.5 + (a + 1.2).sin() * 3.0;
                let ex = cx + a.cos() * 24.0;
                let ey = cy + a.sin() * 24.0;
                c.shaded_capsule(cx, cy, mx, my, 1.5, RAMP_BONE);
                c.shaded_capsule(mx, my, ex, ey, 1.2, RAMP_BONE);
                c.shaded_sphere(ex, ey, 1.7, RAMP_GOLD);
            }

            // 3D-shaded obsidian-steel dodecahedral boss carapace with bone girdle
            c.shaded_sphere(cx, cy, 16.8, RAMP_OBSIDIAN);
            c.shaded_ring(cx, cy, 15.8, 13.4, RAMP_CHROME);

            // Sculpted hollowed-eyed continent faces
            let eye_glow = if f % 2 == 0 { CRIMSON } else { MAGENTA };
            c.draw_hollow_face(21, 23 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(43, 23 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(22, 41 + bob / 2, 4, eye_glow);
            c.draw_hollow_face(42, 41 + bob / 2, 4, eye_glow);
            // Central tri-head torso figure
            c.draw_hollow_face(27, 25, 4, CRIMSON);
            c.draw_hollow_face(37, 25, 4, CRIMSON);
            c.draw_hollow_face(32, 23, 5, WHITE_HOT);
            c.shaded_plate(29, 30, 6, 8, RAMP_BONE);
            for k in -2..=2 {
                let a = std::f32::consts::FRAC_PI_2 + k as f32 * 0.40;
                c.shaded_blade(
                    cx + k as f32 * 2.0,
                    38.0,
                    cx + a.cos() * 14.0,
                    38.0 + a.sin() * 12.0,
                    2.1,
                    RAMP_CHROME,
                );
            }

            // Twin magnetic railgun cages holding blazing white-hot Chandrasekhar white dwarfs
            let charge = 4.6 + pulse * 1.5;
            for side in [-1.0_f32, 1.0_f32] {
                let wx = cx + side * 23.0;
                let wy = cy + side * (phase.sin() * 2.2);
                c.shaded_plate(wx as i32 - 5, wy as i32 - 6, 10, 12, RAMP_OBSIDIAN);
                c.shaded_plate(wx as i32 - 5, wy as i32 - 6, 10, 2, RAMP_GOLD);
                c.shaded_plate(wx as i32 - 5, wy as i32 + 4, 10, 2, RAMP_GOLD);
                c.disc(wx, wy, charge, [76, 210, 255, 145]);
                c.shaded_sphere(wx, wy, 3.4, RAMP_COBALT);
                c.disc(wx, wy, 1.8, WHITE_HOT);
                c.line(cx + side * 14.0, cy, wx, wy, 1.1, [140, 242, 255, 225]);
            }

            c.add_selective_outline();
            c
        }

        MonsterId::GreatAuntWeena => {
            // SNES Final-Boss Posthuman Leviathan: FFVI-tier sculpted matriarch + Chamber of Guf!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;

            // Back 16-mirror gilded receiver halo
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0 + f as f32 * 0.12;
                let mx = cx + a.cos() * 27.5;
                let my = 34.0 + a.sin() * 23.5;
                c.line(cx, 38.0, mx, my, 1.0, [255, 198, 72, 115]);
                c.shaded_sphere(mx, my, 2.3, RAMP_GOLD);
                if (i + f) % 3 == 0 {
                    c.px(mx.round() as i32, my.round() as i32, WHITE_HOT);
                }
            }

            // 6 multi-segmented shaded violet serpent-hydra dreadlocks with fanged heads
            for side in [-1.0_f32, 1.0_f32] {
                for strand in 0..3 {
                    let s = strand as f32;
                    let base_x = cx + side * (8.0 + s * 2.5);
                    let base_y = 14.0 + s * 3.0;
                    let mid_x = cx + side * (19.0 + s * 3.0);
                    let mid_y = 10.0 + s * 9.0 + (phase + s).sin() * 3.0;
                    let tip_x = cx + side * (25.5 - s * 1.4);
                    let tip_y = 18.0 + s * 11.0 + (phase + s * 1.4).cos() * 3.0;
                    c.shaded_capsule(base_x, base_y, mid_x, mid_y, 2.1, RAMP_VIOLET);
                    c.shaded_capsule(mid_x, mid_y, tip_x, tip_y, 1.8, RAMP_VIOLET);
                    c.shaded_sphere(tip_x, tip_y, 2.9, RAMP_CRIMSON);
                    c.px(tip_x.round() as i32, tip_y.round() as i32, WHITE_HOT);
                    c.px(tip_x.round() as i32 - side as i32, tip_y.round() as i32 - 1, GOLD);
                }
            }

            // Imperial-violet sculpted leviathan torso & ornate gilded collar ribs
            c.shaded_ellipse(cx, 38.0, 17.5, 16.8, RAMP_VIOLET);
            c.shaded_ring(cx, 25.0, 12.0, 9.2, RAMP_GOLD);
            // Articulated bone-chrome cyber-arms framing the Chamber of Guf
            for side in [-1.0_f32, 1.0_f32] {
                c.shaded_capsule(cx + side * 14.0, 31.0, cx + side * 18.5, 41.0, 1.8, RAMP_BONE);
                c.shaded_capsule(cx + side * 18.5, 41.0, cx + side * 11.5, 44.0, 1.5, RAMP_BONE);
                c.shaded_sphere(cx + side * 11.0, 44.0, 2.0, RAMP_GOLD);
            }

            // THE CHAMBER OF GUF: relativistic Doppler rainbow accretion ring + 12 M_sun black hole!
            let g_y = 40.0;
            c.ring(cx, g_y, 12.6, 9.6, [255, 64, 140, 230]);
            c.ring(cx, g_y, 10.0, 7.6, ORANGE);
            c.ring(cx, g_y, 8.2, 6.2, CYAN);
            c.ring(cx, g_y, 6.8, 5.2, WHITE_HOT);
            c.disc(cx, g_y, 5.2, INK);
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0 + phase * 0.5;
                c.shaded_sphere(cx + a.cos() * 11.0, g_y + a.sin() * 11.0, 1.5, RAMP_GOLD);
            }
            if f % 2 == 1 {
                c.line(cx, g_y + 5.0, cx, 62.0, 2.6, [150, 235, 255, 225]);
                c.line(cx, g_y + 5.0, cx, 62.0, 1.1, WHITE_HOT);
            }

            // Sculpted alabaster posthuman face with gilded brow crown, diamond eyes & 3rd X-ray eye
            let hy = 15.5 + bob as f32 * 0.5;
            c.shaded_ellipse(cx, hy, 11.4, 9.4, RAMP_BONE);
            c.shaded_plate(cx as i32 - 8, (hy - 9.5) as i32, 16, 3, RAMP_GOLD);
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * 4.8;
                let ey = hy + 0.8;
                c.disc(ex, ey, 2.9, CYAN_DK);
                c.disc(ex, ey, 2.0, CYAN);
                c.px(ex as i32, ey as i32, WHITE_HOT);
                c.px((ex - side) as i32, (ey - 1.0) as i32, WHITE_HOT);
            }
            c.shaded_ellipse(cx, hy - 4.0, 3.4, 2.3, RAMP_VIOLET);
            c.ellipse(cx, hy - 4.0, 2.2, 1.4, MAGENTA);
            c.line(cx, hy - 5.5, cx, hy - 2.6, 1.0, INK);
            c.ellipse(cx, hy + 5.2, 5.2, 2.1, INK);
            for tx in -3..=3 {
                if tx % 2 == 0 {
                    c.px(cx as i32 + tx, (hy + 4.2) as i32, WHITE_HOT);
                }
            }

            c.add_selective_outline();
            c
        }

        MonsterId::AbominationBomber => {
            // Super Metroid SNES Bio-Horror: shaded muscle, curved ivory ribs, glowing Hawking belly!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 25.0 + bob as f32 * 0.5;

            for side in [-1.0_f32, 1.0_f32] {
                for s in 0..4 {
                    let a = if side < 0.0 {
                        2.5 + s as f32 * 0.35
                    } else {
                        0.64 - s as f32 * 0.35
                    };
                    c.shaded_blade(
                        cx + side * 9.0,
                        cy - 5.0 + s as f32 * 3.0,
                        cx + side * 9.0 + a.cos() * 11.5,
                        cy - 5.0 + s as f32 * 3.0 - a.sin() * 9.5,
                        2.2,
                        RAMP_BONE,
                    );
                }
            }

            // Shaded muscular crimson torso
            c.shaded_ellipse(cx, cy + 1.5, 14.2, 13.0, RAMP_CRIMSON);

            // Curved 3D-shaded xylophonic ribs arching over the Hawking cage
            for r in 0..4 {
                let ry = cy - 2.5 + r as f32 * 3.1;
                c.shaded_capsule(cx - 11.2, ry, cx - 5.6, ry + 1.0, 1.2, RAMP_BONE);
                c.shaded_capsule(cx + 11.2, ry, cx + 5.6, ry + 1.0, 1.2, RAMP_BONE);
            }

            // Magnetic containment cage & blazing Hawking micro-black-hole!
            let flare = 4.3 + pulse * 2.1;
            c.disc(cx, cy + 4.0, flare + 2.2, [255, 140, 30, 135]);
            c.shaded_ring(cx, cy + 4.0, flare + 1.2, flare - 0.8, RAMP_ORANGE);
            c.shaded_sphere(cx, cy + 4.0, 3.6, RAMP_GOLD);
            c.disc(cx, cy + 4.0, 2.2, if f % 2 == 0 { WHITE_HOT } else { MAGENTA });
            c.disc(cx, cy + 4.0, 1.2, INK);
            c.shaded_plate(cx as i32 - 7, (cy - 2.0) as i32, 2, 12, RAMP_CHROME);
            c.shaded_plate(cx as i32 + 5, (cy - 2.0) as i32, 2, 12, RAMP_CHROME);

            // 15-eyed jeweled amethyst cranium
            c.shaded_ellipse(cx, 11.0, 8.6, 6.2, RAMP_VIOLET);
            for (ex, ey, col) in [
                (-5, 9, GOLD), (-2, 8, CRIMSON), (0, 7, WHITE_HOT), (2, 8, CRIMSON), (5, 9, GOLD),
                (-4, 11, CYAN), (-1, 10, MAGENTA), (1, 10, MAGENTA), (4, 11, CYAN),
                (-3, 12, GOLD), (0, 12, CRIMSON), (3, 12, GOLD),
            ] {
                c.px(cx as i32 + ex, ey, col);
            }
            for side in [-1.0_f32, 1.0_f32] {
                let flame = 4.5 + (f as f32 % 2.0) * 3.0;
                c.shaded_blade(cx + side * 6.0, 38.0, cx + side * 8.0, 38.0 + flame, 2.4, RAMP_ORANGE);
                c.spike(cx + side * 6.0, 38.0, cx + side * 7.2, 38.0 + flame * 0.65, 1.2, GOLD, WHITE_HOT);
            }

            c.add_selective_outline();
            c
        }

        MonsterId::OfficerMikeThing => {
            // SNES 16-bit Transhuman Biomechanical Horror: sculpted armored officer torso +
            // intact shaded left face violently erupting into liquid-chrome quicksilver maw & tendrils!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let bob_f = bob as f32 * 0.4;

            // Back whipping liquid-mercury Patricia Trie tendrils with 3D chrome sheen
            for i in 0..8 {
                let a = -std::f32::consts::PI * 0.95 + i as f32 * (std::f32::consts::PI / 7.2);
                let whip = (phase + i as f32 * 0.9).sin() * 3.2;
                let mx = cx + a.cos() * 12.0;
                let my = 18.0 + a.sin() * 8.5 + bob_f;
                let tx = cx + a.cos() * 20.5 + whip;
                let ty = 17.5 + a.sin() * 14.0 + bob_f;
                c.shaded_capsule(cx + 2.0, 18.0 + bob_f, mx, my, 1.8, RAMP_CHROME);
                c.shaded_capsule(mx, my, tx, ty, 1.3, RAMP_CHROME);
                c.shaded_sphere(tx, ty, 1.9, RAMP_CRIMSON);
                c.px(tx as i32, ty as i32, WHITE_HOT);
            }

            // Sculpted naval transhuman space-suit torso (cobalt armor cuirass + gold epaulette + belt)
            c.shaded_ellipse(cx - 1.0, 34.0 + bob_f, 9.5, 10.5, RAMP_COBALT);
            c.shaded_plate(18, (27.0 + bob_f) as i32, 11, 10, RAMP_COBALT);
            // Left intact armored shoulder pauldron & gold officer rank epaulette
            c.shaded_sphere(13.5, 29.0 + bob_f, 4.4, RAMP_CHROME);
            c.shaded_plate(11, (26.0 + bob_f) as i32, 5, 2, RAMP_GOLD);
            // Left armored arm clutching chest
            c.shaded_capsule(13.0, 31.0 + bob_f, 15.0, 39.0 + bob_f, 2.3, RAMP_COBALT);
            c.shaded_sphere(16.0, 40.0 + bob_f, 2.4, RAMP_CHROME);
            // Armored officer belt & gold buckle
            c.shaded_plate(16, (38.0 + bob_f) as i32, 15, 3, RAMP_OBSIDIAN);
            c.shaded_plate(21, (38.0 + bob_f) as i32, 4, 3, RAMP_GOLD);
            // Right shoulder ruptured into pulsing crimson-chrome nanite armor bloom!
            c.shaded_sphere(33.5, 29.5 + bob_f, 5.2, RAMP_CRIMSON);
            c.shaded_capsule(34.0, 30.0 + bob_f, 40.0, 38.0 + bob_f, 2.1, RAMP_CHROME);
            c.shaded_blade(39.0, 37.0 + bob_f, 44.0, 43.0 + bob_f, 2.4, RAMP_CHROME);

            // Intact shaded human left face & neck + terrified cyan cyber-eye
            c.shaded_plate(21, (22.0 + bob_f) as i32, 5, 5, RAMP_SKIN);
            c.shaded_ellipse(19.8, 15.8 + bob_f, 5.4, 7.2, RAMP_SKIN);
            // Neat dark hair / naval visor brow on left side
            c.shaded_ellipse(19.0, 10.2 + bob_f, 5.0, 2.6, RAMP_OBSIDIAN);
            c.px(18, (14.5 + bob_f) as i32, INK);
            c.px(19, (14.5 + bob_f) as i32, CYAN);
            c.px(19, (13.5 + bob_f) as i32, WHITE_HOT);

            // Right half of skull violently split open into chrome-petal quicksilver maw!
            c.shaded_ellipse(28.5, 16.0 + bob_f, 8.2 + pulse * 1.4, 9.0, RAMP_CHROME);
            c.shaded_ellipse(28.8, 16.0 + bob_f, 6.2 + pulse, 7.0, RAMP_CRIMSON);
            c.ellipse(29.2, 16.0 + bob_f, 4.1, 4.8, INK);
            // Gleaming jagged metallic fangs lining the split jaw
            for k in -3..=3 {
                let yy = (16.0 + bob_f) as i32 + k;
                c.px(26 + (k & 1), yy, WHITE_HOT);
                c.px(32 - (k & 1), yy, WHITE_HOT);
            }
            // Glowing crimson Patricia Trie circuit veins crawling across his chest armor
            c.line(24.0, 23.0 + bob_f, 29.0, 34.0 + bob_f, 1.3, CRIMSON);
            c.line(24.0, 27.0 + bob_f, 19.0, 36.0 + bob_f, 1.2, MAGENTA);

            c.add_selective_outline();
            c
        }

        MonsterId::JenkinsSwarmDrone => {
            // Faceted SNES diamondoid computronium hunter-killer
            let mut c = PixelCanvas::new(32, 32);
            let cx = 16.0;
            let cy = 16.0;

            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.5;
                let r = 12.6 + (i % 2) as f32 * 1.8;
                c.px((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, if i % 2 == 0 { CRIMSON } else { CYAN });
            }
            c.shaded_blade(14.0, cy, 3.5, cy - 10.5, 4.6, RAMP_OBSIDIAN);
            c.shaded_blade(14.0, cy, 3.5, cy + 10.5, 4.6, RAMP_OBSIDIAN);
            c.shaded_blade(9.5, cy, 29.5, cy, 9.2, RAMP_CHROME);
            c.shaded_sphere(15.2, cy, 6.2, RAMP_OBSIDIAN);
            c.shaded_ring(16.2, cy, 4.4, 2.8, RAMP_CRIMSON);
            c.disc(16.5, cy, 2.4, CRIMSON);
            c.px(17, cy as i32, if f % 2 == 0 { WHITE_HOT } else { ORANGE });

            c.add_selective_outline();
            c
        }

        MonsterId::SauronoidDragon => {
            // Shaded crystalline-emerald SNES space dragon with flapping translucent wings
            let mut c = PixelCanvas::new(48, 48);
            let cy = 24.0;
            let wing_flap = (phase.sin() * 5.0).round();

            for side in [-1.0_f32, 1.0_f32] {
                let wy_mid = cy + side * (14.0 + wing_flap * 0.5);
                let wy_tip = cy + side * (21.5 + wing_flap * 0.35);
                c.shaded_blade(22.0, cy, 13.0, wy_tip, 6.4, RAMP_COBALT);
                c.shaded_blade(17.5, cy + side * 4.0, 8.0, wy_mid, 3.8, RAMP_EMERALD);
                c.line(23.0, cy + side * 3.0, 12.0, wy_tip, 1.4, EMERALD);
                c.line(20.0, cy + side * 3.0, 9.5, wy_mid, 1.1, WHITE_HOT);
            }

            c.shaded_blade(16.0, cy, 2.5, cy + (phase.cos() * 2.5), 3.8, RAMP_COBALT);
            let jet = 6.5 + pulse * 4.0;
            c.shaded_blade(14.0, cy - 3.0, 14.0 - jet, cy - 4.0, 2.2, RAMP_COBALT);
            c.shaded_blade(14.0, cy + 3.0, 14.0 - jet, cy + 4.0, 2.2, RAMP_COBALT);

            c.shaded_ellipse(23.0, cy, 9.2, 5.0, RAMP_COBALT);
            c.shaded_capsule(26.0, cy, 37.5, cy, 2.6, RAMP_EMERALD);
            for i in 0..4 {
                let ex = 27 + i * 2;
                c.px(ex, cy as i32 - 2, GOLD);
                c.px(ex, cy as i32 + 2, GOLD);
            }
            c.shaded_blade(35.0, cy, 45.0, cy, 4.2, RAMP_COBALT);
            c.shaded_blade(36.0, cy - 2.0, 32.0, cy - 7.5, 1.8, RAMP_GOLD);
            c.shaded_blade(36.0, cy + 2.0, 32.0, cy + 7.5, 1.8, RAMP_GOLD);
            c.px(39, cy as i32 - 1, MAGENTA);
            c.px(39, cy as i32 + 1, MAGENTA);

            c.add_selective_outline();
            c
        }

        MonsterId::GozerWebArray => {
            // Shaded gilded Dyson polymerase web-creature
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0;

            for ring_r in [10.0_f32, 17.5] {
                let col = if ring_r > 14.0 { [255, 206, 72, 180] } else { [164, 82, 255, 210] };
                for i in 0..8 {
                    let a0 = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                    let a1 = (i + 1) as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                    c.line(
                        cx + a0.cos() * ring_r,
                        cy + a0.sin() * ring_r,
                        cx + a1.cos() * ring_r,
                        cy + a1.sin() * ring_r,
                        1.2,
                        col,
                    );
                }
            }
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + phase * 0.06;
                let tx = cx + a.cos() * 21.5;
                let ty = cy + a.sin() * 21.5;
                c.shaded_capsule(cx, cy, tx, ty, 1.4, RAMP_VIOLET);
                c.line(cx, cy, tx, ty, 0.9, GOLD);
                c.shaded_sphere(tx, ty, 2.5, if (i + f) % 2 == 0 { RAMP_COBALT } else { RAMP_GOLD });
            }
            c.shaded_sphere(cx, cy, 6.8, RAMP_VIOLET);
            c.shaded_sphere(cx, cy, 4.2 + pulse * 0.8, RAMP_GOLD);
            c.disc(cx, cy, 2.0, WHITE_HOT);

            c.add_selective_outline();
            c
        }

        MonsterId::TitanColossus => {
            // Xenogears / Chrono Trigger SNES Fused Posthuman War-God!
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;
            let cy = 32.0 + bob as f32 * 0.5;

            // Layered 4-tone crimson-gold-white relativistic plasma jet wings
            for side in [-1.0_f32, 1.0_f32] {
                for feather in 0..4 {
                    let fy = cy - 12.0 + feather as f32 * 7.5;
                    let reach = 28.0 - feather as f32 * 2.5 + pulse * 2.2;
                    c.shaded_blade(
                        cx + side * 8.0,
                        fy,
                        cx + side * reach,
                        fy - 7.0 + feather as f32 * 4.0,
                        3.4,
                        if feather % 2 == 0 { RAMP_CRIMSON } else { RAMP_GOLD },
                    );
                    c.line(
                        cx + side * 9.0,
                        fy,
                        cx + side * (reach - 3.0),
                        fy - 5.5 + feather as f32 * 3.5,
                        1.1,
                        WHITE_HOT,
                    );
                }
            }

            // Sculpted bevelled obsidian-and-gold mecha-god chassis
            c.shaded_plate(22, 20, 20, 26, RAMP_OBSIDIAN);
            c.shaded_plate(25, 22, 14, 14, RAMP_CHROME);
            c.shaded_plate(26, 38, 12, 6, RAMP_GOLD);
            // Swept heavy golden shoulder pauldrons
            c.shaded_ellipse(19.0, 23.0, 6.4, 5.2, RAMP_GOLD);
            c.shaded_ellipse(45.0, 23.0, 6.4, 5.2, RAMP_GOLD);
            c.shaded_plate(17, 21, 4, 3, RAMP_CHROME);
            c.shaded_plate(43, 21, 4, 3, RAMP_CHROME);

            // Twin counter-rotating Kerr singularity cores in chest
            for side in [-1.0_f32, 1.0_f32] {
                let kx = cx + side * 4.6;
                let ky = cy + 0.5;
                c.shaded_ring(kx, ky, 4.8, 2.8, RAMP_COBALT);
                c.disc(kx, ky, 2.6, INK);
                c.px((kx + (phase * side).cos() * 3.6) as i32, (ky + (phase * side).sin() * 3.6) as i32, WHITE_HOT);
            }

            // Radiant golden astrolabe crown halo & fused tri-visage war masks
            c.shaded_ring(cx, 13.0, 11.2, 9.2, RAMP_GOLD);
            c.draw_hollow_face(27, 14, 3, CYAN);
            c.draw_hollow_face(37, 14, 3, CYAN);
            c.draw_hollow_face(32, 13, 4, GOLD);

            // Armored thruster greaves & plasma exhaust cones
            c.shaded_plate(24, 45, 5, 5, RAMP_CHROME);
            c.shaded_plate(35, 45, 5, 5, RAMP_CHROME);
            c.shaded_blade(26.5, 49.0, 24.5, 60.5 + pulse * 2.0, 3.2, RAMP_COBALT);
            c.shaded_blade(37.5, 49.0, 39.5, 60.5 + pulse * 2.0, 3.2, RAMP_COBALT);

            c.add_selective_outline();
            c
        }

        MonsterId::GreatLibraryArchon => {
            // Shaded gilded Dyson archive rings around chaotic 3-body black-hole lavalamp
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0;

            c.shaded_ring(cx, cy, 20.8, 17.8, RAMP_GOLD);
            c.shaded_ring(cx, cy, 14.8, 12.6, RAMP_COBALT);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + phase * 0.25;
                c.shaded_blade(
                    cx + a.cos() * 13.5,
                    cy + a.sin() * 13.5,
                    cx + a.cos() * 23.2,
                    cy + a.sin() * 23.2,
                    2.5,
                    RAMP_GOLD,
                );
            }
            c.disc(cx, cy, 11.2, [96, 32, 180, 165]);
            for k in 0..3 {
                let a = phase + k as f32 * std::f32::consts::TAU / 3.0;
                let bx = cx + a.cos() * 5.2;
                let by = cy + a.sin() * 5.2;
                c.shaded_ring(
                    bx,
                    by,
                    4.4,
                    2.6,
                    if k == 0 { RAMP_CRIMSON } else if k == 1 { RAMP_COBALT } else { RAMP_GOLD },
                );
                c.disc(bx, by, 2.5, INK);
            }

            c.add_selective_outline();
            c
        }

        MonsterId::BigRipperLeviathan => {
            // Big Rippers SNES Boss: shaded magmatter singularity surfboard + Kreeeck! scorpion railgun
            let mut c = PixelCanvas::new(64, 64);
            let cx = 32.0;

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

            // Shaded serpentine magmatter board
            c.shaded_capsule(10.0, 46.0, 54.0, 26.0, 5.2, RAMP_VIOLET);
            c.shaded_capsule(12.0, 45.0, 52.0, 27.0, 3.0, RAMP_CHROME);
            c.line(14.0, 44.0, 50.0, 28.0, 1.8, CYAN);

            for i in 0..5 {
                let t = 0.16 + i as f32 * 0.17;
                let wx = 10.0 + 44.0 * t;
                let wy = 46.0 - 20.0 * t;
                c.shaded_sphere(wx, wy, 3.4, RAMP_CRIMSON);
                c.disc(wx, wy, 2.0, INK);
                c.px(wx as i32, wy as i32, if (i + f) % 2 == 0 { WHITE_HOT } else { CYAN });
            }

            // Kreeeck!'s segmented shaded emerald scorpion railgun arching overhead
            let tail_pts = [
                (22.0, 38.0),
                (14.0, 28.0),
                (18.0, 16.0),
                (30.0, 11.0 + bob as f32),
                (44.0, 14.0 + bob as f32),
            ];
            for w in tail_pts.windows(2) {
                c.shaded_capsule(w[0].0, w[0].1, w[1].0, w[1].1, 2.6, RAMP_EMERALD);
            }
            c.shaded_blade(18.0, 16.0, 11.0, 9.5, 2.3, RAMP_EMERALD);
            c.shaded_blade(30.0, 11.0, 28.0, 3.5, 2.3, RAMP_EMERALD);
            c.shaded_blade(44.0, 14.0 + bob as f32, 58.0, 12.0 + bob as f32, 3.4, RAMP_CRIMSON);
            c.line(45.0, 14.0 + bob as f32, 57.0, 12.0 + bob as f32, 1.2, WHITE_HOT);
            c.line(8.0, 52.0, 46.0, 36.0, 2.5, ORANGE);
            c.line(12.0, 55.0, 42.0, 42.0, 1.5, GOLD);

            c.add_selective_outline();
            c
        }

        MonsterId::DrummerCruiser => {
            // SNES Axelay / R-Type III Hero Flagship (SS Tagomi, facing RIGHT +X!)
            let mut c = PixelCanvas::new(48, 48);
            let cy = 24.0;

            // Multi-stage roaring plasma afterburner plumes (magenta outer -> cyan mid -> white core)
            let flame = 8.5 + pulse * 5.0;
            c.shaded_blade(13.5, cy, 13.5 - flame, cy, 5.4, RAMP_CRIMSON);
            c.shaded_blade(14.0, cy, 14.0 - flame * 0.72, cy, 3.2, RAMP_COBALT);
            c.spike(14.0, cy, 14.0 - flame * 0.48, cy, 1.8, CYAN, WHITE_HOT);
            for side in [-1.0_f32, 1.0_f32] {
                c.shaded_blade(14.5, cy + side * 6.5, 14.5 - flame * 0.65, cy + side * 7.2, 2.6, RAMP_COBALT);
                c.spike(14.5, cy + side * 6.5, 14.5 - flame * 0.35, cy + side * 6.8, 1.1, CYAN, WHITE_HOT);
            }

            // Swept double-delta titanium & cobalt wings with golden leading-edge wingtips
            for side in [-1.0_f32, 1.0_f32] {
                c.shaded_blade(26.0, cy + side * 2.0, 10.5, cy + side * 18.5, 6.2, RAMP_COBALT);
                c.shaded_blade(21.0, cy + side * 5.5, 13.0, cy + side * 15.0, 3.2, RAMP_CHROME);
                // Wingtip golden stabilizer fin & plasma emitter node
                c.shaded_blade(14.0, cy + side * 15.5, 22.0, cy + side * 17.5, 2.2, RAMP_GOLD);
                c.disc(22.5, cy + side * 17.5, 1.5, if f % 2 == 0 { CYAN } else { WHITE_HOT });
                // Forward canard fins
                c.shaded_blade(33.0, cy + side * 2.5, 28.0, cy + side * 8.5, 2.4, RAMP_CHROME);
            }

            // Layered 3D-shaded titanium-chrome armored fuselage & cobalt dorsal spine
            c.shaded_blade(12.0, cy, 45.0, cy, 7.2, RAMP_CHROME);
            c.shaded_blade(16.0, cy, 43.0, cy, 4.4, RAMP_COBALT);
            c.shaded_plate(18, 21, 14, 6, RAMP_CHROME);
            // Crisp panel seam & specular nose ridge
            c.line(22.0, cy, 43.5, cy, 1.1, WHITE_HOT);
            c.px(25, 21, IRON_DK);
            c.px(25, 26, IRON_DK);

            // Caged Kerr micro-black-hole ramjet reactor in stern
            c.shaded_ring(16.2, cy, 4.8, 2.4, RAMP_GOLD);
            c.disc(16.2, cy, 2.3, ORANGE);
            c.disc(16.2, cy, 1.3, INK);

            // Articulated golden dorsal scorpion-tail railgun with capacitor coils
            c.shaded_capsule(16.5, cy - 3.5, 22.5, cy - 11.0, 1.8, RAMP_GOLD);
            c.shaded_capsule(22.5, cy - 11.0, 35.0, cy - 8.2, 1.6, RAMP_GOLD);
            c.px(27, (cy - 10.0) as i32, CYAN);
            c.px(31, (cy - 9.0) as i32, CYAN);
            c.disc(36.0, cy - 8.0, 2.3, if f % 2 == 0 { WHITE_HOT } else { CYAN });

            // Shaded ruby-glass armored cockpit canopy with crisp diagonal specular gleam
            c.shaded_ellipse(32.0, cy, 4.4, 2.3, RAMP_CRIMSON);
            c.line(31.0, cy - 1.0, 34.0, cy - 1.0, 1.0, WHITE_HOT);

            c.add_selective_outline();
            c
        }

        MonsterId::AlfonsoVishnu => {
            // Mega Man X / Chrono Trigger SNES Transhuman Hero: Alfonso Super-Borg Vishnu!
            let mut c = PixelCanvas::new(48, 48);
            let cx = 24.0;
            let cy = 24.0 + bob as f32 * 0.5;

            // Radiant Patricia Trie golden-emerald chakra halo
            c.shaded_ring(cx, cy - 3.0, 18.8 + pulse * 1.4, 16.8, RAMP_EMERALD);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 + phase * 0.25;
                c.shaded_sphere(cx + a.cos() * 19.2, cy - 3.0 + a.sin() * 19.2, 1.7, RAMP_GOLD);
            }

            // 6 articulated multi-jointed cyber-Vishnu kinetic arms (bicep -> elbow -> golden gauntlet!)
            for side in [-1.0_f32, 1.0_f32] {
                for arm in 0..3 {
                    let a_off = (arm as f32 - 1.0) * 0.55 + (phase + arm as f32).sin() * 0.14;
                    let sx = cx + side * 5.8;
                    let sy = cy - 4.5 + arm as f32 * 3.0;
                    let mx = cx + side * (11.5 + (arm == 1) as i32 as f32 * 2.0);
                    let my = sy + a_off * 6.5;
                    let ex = cx + side * (17.5 + (arm == 1) as i32 as f32 * 4.2);
                    let ey = sy + a_off * 14.0;
                    c.shaded_capsule(sx, sy, mx, my, 1.6, RAMP_COBALT);
                    c.shaded_capsule(mx, my, ex, ey, 1.5, RAMP_CHROME);
                    // Blazing shaded golden plasma fist gauntlet
                    c.shaded_sphere(ex, ey, 3.1, RAMP_GOLD);
                    c.disc(ex, ey, 1.3, WHITE_HOT);
                }
            }

            // Articulated armored legs & cobalt ion-thruster greaves
            for side in [-1.0_f32, 1.0_f32] {
                c.shaded_capsule(cx + side * 3.2, cy + 7.5, cx + side * 4.2, cy + 14.5, 2.1, RAMP_COBALT);
                c.shaded_blade(cx + side * 4.2, cy + 14.0, cx + side * 5.0, cy + 21.5 + pulse * 2.0, 2.4, RAMP_COBALT);
                c.spike(cx + side * 4.2, cy + 14.5, cx + side * 4.7, cy + 19.0 + pulse * 1.5, 1.0, CYAN, WHITE_HOT);
            }

            // Sculpted V-taper armored transhuman chest cuirass & heavy chrome/gold pauldrons
            c.shaded_ellipse(cx, cy + 1.0, 6.8, 9.2, RAMP_COBALT);
            c.shaded_plate(cx as i32 - 5, (cy - 5.5) as i32, 10, 8, RAMP_CHROME);
            c.shaded_ellipse(cx - 7.0, cy - 4.5, 3.8, 3.0, RAMP_GOLD);
            c.shaded_ellipse(cx + 7.0, cy - 4.5, 3.8, 3.0, RAMP_GOLD);
            // Glowing golden Patricia Trie sternum core & belt
            c.shaded_sphere(cx, cy - 1.5, 2.5, RAMP_GOLD);
            c.px(cx as i32, (cy - 2.0) as i32, WHITE_HOT);
            c.shaded_plate(cx as i32 - 4, (cy + 5.0) as i32, 8, 3, RAMP_GOLD);

            // Sculpted transhuman face + chrome cyber-crest helmet + blazing magenta visor!
            c.shaded_sphere(cx, cy - 11.2, 5.2, RAMP_SKIN);
            // Swept cobalt-chrome cyber-helmet crown & twin cranial fins
            c.shaded_ellipse(cx, cy - 14.2, 5.6, 3.2, RAMP_COBALT);
            c.shaded_blade(cx - 4.0, cy - 14.0, cx - 8.5, cy - 18.5, 1.8, RAMP_GOLD);
            c.shaded_blade(cx + 4.0, cy - 14.0, cx + 8.5, cy - 18.5, 1.8, RAMP_GOLD);
            c.shaded_plate(cx as i32 - 1, (cy - 17.0) as i32, 2, 4, RAMP_GOLD);
            // Glowing tactical cyber-visor with crisp white glint
            c.rect(cx as i32 - 4, (cy - 12.2) as i32, 9, 2, MAGENTA);
            c.px(cx as i32 - 2, (cy - 12.0) as i32, WHITE_HOT);
            c.px(cx as i32 + 1, (cy - 12.0) as i32, WHITE_HOT);

            c.add_selective_outline();
            c
        }
    }
}

/// Rasterize true 16-bit SNES 48x48 animated M3 Transhuman / Posthuman Bio-Nanoborg sprites
/// for each `MorphForm` (facing RIGHT `+X`, player cobalt/gold or opponent crimson/orange palette).
pub fn rasterize_morph_form(form: MorphForm, is_player: bool, frame: usize) -> PixelCanvas {
    let mut c = PixelCanvas::new(48, 48);
    let cx = 24.0;
    let cy = 24.0;
    let phase = (frame % ANIM_FRAMES) as f32 * std::f32::consts::FRAC_PI_2;
    let pulse = 0.5 + 0.5 * phase.sin();

    let (armor, trim, visor_col, energy) = if is_player {
        (RAMP_COBALT, RAMP_GOLD, MAGENTA, RAMP_EMERALD)
    } else {
        (RAMP_CRIMSON, RAMP_ORANGE, CYAN, RAMP_VIOLET)
    };

    match form {
        MorphForm::Streamlined => {
            // SNES Sonic Chrome Valkyrie-Cyborg: sleek crouched transhuman speedster lunging RIGHT (+X)
            let flame = 8.0 + pulse * 5.0;
            c.shaded_blade(13.0, cy - 4.0, 13.0 - flame, cy - 6.0, 3.2, trim);
            c.shaded_blade(13.0, cy + 4.0, 13.0 - flame, cy + 6.0, 3.2, trim);
            c.spike(12.5, cy, 12.5 - flame * 1.15, cy, 3.4, if is_player { CYAN } else { ORANGE }, WHITE_HOT);

            // Swept aero-blade shoulder fins (top & bottom)
            c.shaded_blade(26.0, cy - 4.5, 11.0, cy - 17.0, 4.6, armor);
            c.shaded_blade(26.0, cy + 4.5, 11.0, cy + 17.0, 4.6, armor);
            c.line(25.0, cy - 6.0, 13.0, cy - 15.5, 1.3, WHITE_HOT);
            c.line(25.0, cy + 6.0, 13.0, cy + 15.5, 1.3, WHITE_HOT);

            // Armored transhuman torso & articulated chrome shoulder pauldrons
            c.shaded_ellipse(21.0, cy, 10.5, 6.2, armor);
            c.shaded_sphere(22.0, cy - 6.2, 4.2, RAMP_CHROME);
            c.shaded_sphere(22.0, cy + 6.2, 4.2, RAMP_CHROME);
            // Forward spear-blade arm gauntlets
            c.shaded_blade(24.0, cy - 4.5, 43.0, cy - 1.5, 2.8, RAMP_CHROME);
            c.shaded_blade(24.0, cy + 4.5, 43.0, cy + 1.5, 2.8, RAMP_CHROME);
            // Sculpted aero cyber-helmet & gleaming visor
            c.shaded_ellipse(30.5, cy, 6.2, 4.6, RAMP_CHROME);
            c.shaded_blade(31.0, cy, 40.0, cy, 2.8, trim);
            c.line(32.5, cy - 2.2, 32.5, cy + 2.2, 1.6, visor_col);
            c.px(33, cy as i32, WHITE_HOT);
        }

        MorphForm::AegisGuard => {
            // SNES Mega Man X Fortress Paladin-Borg: heavy layered armor + glowing hexagonal hard-light tower shield!
            // Rear stabilizer thrusters
            let flame = 4.0 + pulse * 3.0;
            c.shaded_blade(12.0, cy - 6.5, 12.0 - flame, cy - 7.5, 2.4, armor);
            c.shaded_blade(12.0, cy + 6.5, 12.0 - flame, cy + 7.5, 2.4, armor);

            // Massive armored torso & twin heavy gold-beveled tower pauldrons
            c.shaded_ellipse(18.5, cy, 9.5, 11.5, armor);
            c.shaded_plate(12, 14, 11, 20, RAMP_CHROME);
            c.shaded_ellipse(18.0, cy - 11.5, 6.5, 5.2, trim);
            c.shaded_ellipse(18.0, cy + 11.5, 6.5, 5.2, trim);
            c.shaded_plate(15, 10, 6, 4, RAMP_CHROME);
            c.shaded_plate(15, 34, 6, 4, RAMP_CHROME);

            // Sculpted armored cyber-knight helmet with glowing T-visor
            c.shaded_sphere(23.0, cy, 6.2, RAMP_CHROME);
            c.shaded_plate(20, 22, 6, 4, trim);
            c.line(26.5, cy - 3.2, 26.5, cy + 3.2, 1.8, visor_col);
            c.px(27, cy as i32, WHITE_HOT);

            // Curved forward hard-light diamondoid buckler shield arcing across front (+X)!
            for k in -6_i32..=6 {
                let ang = k as f32 * 0.16;
                let sx = 24.0 + ang.cos() * 16.5;
                let sy = cy + ang.sin() * 16.5;
                c.shaded_sphere(sx, sy, 2.6 + pulse * 0.4, trim);
                let ix = 24.0 + ang.cos() * 14.0;
                let iy = cy + ang.sin() * 14.0;
                c.disc(ix, iy, 1.6, if (k.unsigned_abs() as usize + frame) % 2 == 0 { WHITE_HOT } else { CYAN });
            }
            c.shaded_capsule(31.0, cy - 14.0, 39.5, cy - 7.0, 1.7, RAMP_CHROME);
            c.shaded_capsule(31.0, cy + 14.0, 39.5, cy + 7.0, 1.7, RAMP_CHROME);
            c.shaded_capsule(39.5, cy - 7.0, 39.5, cy + 7.0, 2.0, trim);
        }

        MorphForm::StrikerLimb => {
            // SNES Hyper-Gauntlet Cyber-Brawler: athletic transhuman lunging with colossal piston plasma fist!
            let ext = 37.0 + pulse * 4.5;

            // Balanced rear guard arm & shoulder thruster flare
            c.shaded_capsule(14.0, cy + 7.0, 21.0, cy + 14.5, 2.6, armor);
            c.shaded_sphere(22.5, cy + 15.0, 3.3, RAMP_CHROME);
            c.shaded_blade(10.0, cy, 4.0 - pulse * 2.5, cy, 3.2, trim);

            // Sculpted cyber-boxer torso & armored shoulder joints
            c.shaded_ellipse(16.0, cy, 8.2, 9.2, armor);
            c.shaded_sphere(16.0, cy - 8.2, 4.8, RAMP_CHROME);
            c.shaded_sphere(15.0, cy + 8.0, 4.4, RAMP_CHROME);
            // Head with sleek visor facing target
            c.shaded_sphere(19.5, cy - 1.5, 5.4, RAMP_CHROME);
            c.line(23.2, cy - 4.0, 23.2, cy + 1.0, 1.8, visor_col);
            c.px(24, (cy - 1.5) as i32, WHITE_HOT);

            // Colossal articulated hydraulic striker arm & glowing golden pile-bunker fist!
            c.shaded_capsule(18.0, cy - 6.0, 28.0, cy - 2.0, 3.0, RAMP_CHROME);
            c.shaded_capsule(27.0, cy - 2.0, ext - 4.0, cy, 3.4, trim);
            // Shock-piston knuckles & crackling plasma lightning!
            c.shaded_ellipse(ext, cy, 5.4, 5.8, trim);
            c.shaded_plate((ext - 1.0) as i32, (cy - 4.5) as i32, 4, 9, RAMP_CHROME);
            c.disc(ext + 1.0, cy, 2.5, WHITE_HOT);
            // Crackling energy arcs around fist
            let arc_y = if frame % 2 == 0 { -7.5 } else { 7.5 };
            c.line(28.0, cy - 2.0, ext - 2.0, cy + arc_y, 1.2, if is_player { CYAN } else { MAGENTA });
            c.line(ext - 2.0, cy + arc_y, ext + 3.0, cy, 1.1, WHITE_HOT);
        }

        MorphForm::SwarmErode => {
            // SNES Posthuman Bio-Nanite Shroud Wraith: armored upper phantom dissolving into writhing shaded tendrils!
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::TAU / 10.0 + phase * 0.45;
                let r1 = 10.5;
                let r2 = 16.5 + ((i + frame) % 3) as f32 * 2.5;
                let bend = (phase + i as f32).sin() * 0.28;
                let mx = cx + (a + bend).cos() * r1;
                let my = cy + (a + bend).sin() * r1;
                let ex = cx + a.cos() * r2;
                let ey = cy + a.sin() * r2;
                c.shaded_capsule(cx, cy, mx, my, 1.8, energy);
                c.shaded_capsule(mx, my, ex, ey, 1.2, energy);
                c.shaded_sphere(ex, ey, 1.9, trim);
            }
            // Hooded obsidian-chrome cyber-wraith torso & razor shoulder mantles
            c.shaded_ellipse(cx - 1.0, cy, 8.8, 9.6, RAMP_OBSIDIAN);
            c.shaded_blade(cx, cy - 5.0, cx - 10.0, cy - 13.0, 3.2, armor);
            c.shaded_blade(cx, cy + 5.0, cx - 10.0, cy + 13.0, 3.2, armor);
            c.shaded_sphere(cx + 2.5, cy, 5.6, RAMP_CHROME);
            // Piercing twin glowing cyber-eyes
            c.disc(cx + 5.2, cy - 2.0, 1.6, visor_col);
            c.disc(cx + 5.2, cy + 2.0, 1.6, visor_col);
            c.px((cx + 5.5) as i32, (cy - 2.0) as i32, WHITE_HOT);
            c.px((cx + 5.5) as i32, (cy + 2.0) as i32, WHITE_HOT);
        }

        MorphForm::SingularityCore => {
            // SNES Ascended Posthuman Event-Horizon Avatar: chrome-amethyst demigod inside a lensed accretion halo!
            let rot = (frame % ANIM_FRAMES) as f32 * (std::f32::consts::FRAC_PI_4 * 0.5);
            // Outer violet-gold lensed photon halo & orbiting relativistic photon knots
            c.shaded_ring(cx, cy, 20.5 + pulse * 0.8, 17.2, RAMP_VIOLET);
            c.shaded_ring(cx, cy, 16.2, 13.8, trim);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + rot;
                let kx = cx + a.cos() * 17.5;
                let ky = cy + a.sin() * 17.5;
                c.shaded_sphere(kx, ky, 2.8, RAMP_GOLD);
                c.disc(kx, ky, 1.3, WHITE_HOT);
            }
            // Levitating armored chrome-and-violet posthuman core silhouette
            c.shaded_ellipse(cx, cy, 11.2, 10.2, armor);
            c.shaded_ellipse(cx - 2.0, cy - 9.5, 4.8, 3.2, RAMP_CHROME);
            c.shaded_ellipse(cx - 2.0, cy + 9.5, 4.8, 3.2, RAMP_CHROME);
            // Pitch-black miniature event horizon core in chest ringed by golden light!
            c.shaded_ring(cx, cy, 7.6, 5.4, RAMP_GOLD);
            c.disc(cx, cy, 5.4, INK);
            // Blazing forward visor eyes
            c.px((cx + 8.5) as i32, (cy - 2.0) as i32, WHITE_HOT);
            c.px((cx + 8.5) as i32, (cy + 2.0) as i32, WHITE_HOT);
        }
    }

    c.add_selective_outline();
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
                assert_eq!(c0.w, 48);
                assert_eq!(c0.h, 48);
                assert!(c0.opaque_pixel_count() > 160);
                assert_ne!(c0.data, c1.data);
            }
        }
    }
}
