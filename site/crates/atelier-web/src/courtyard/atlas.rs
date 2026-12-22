//! UV atlas mapping for the packed `1024x512` Game Boy Advance 32-bit pixel-art
//! sprite sheet (`docs/assets/atelier-atlas.png`).

use super::world::NpcId;

pub const ATLAS_W: f32 = 1024.0;
pub const ATLAS_H: f32 = 512.0;

/// Normalized UV rectangle `(u0, v0, u1, v1)` inside the `1024x512` GBA atlas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvRect {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

impl UvRect {
    const fn px(x: usize, y: usize, w: usize, h: usize) -> Self {
        Self {
            u0: (x as f32 + 0.25) / ATLAS_W,
            v0: (y as f32 + 0.25) / ATLAS_H,
            u1: ((x + w) as f32 - 0.25) / ATLAS_W,
            v1: ((y + h) as f32 - 0.25) / ATLAS_H,
        }
    }
}

pub const UV_ANVIL: UvRect = UvRect::px(654, 358, 56, 56);
pub const UV_BAKER_BERRY_0: UvRect = UvRect::px(126, 424, 48, 48);
pub const UV_BAKER_BERRY_1: UvRect = UvRect::px(176, 424, 48, 48);
pub const UV_BAKER_BERRY_2: UvRect = UvRect::px(226, 424, 48, 48);
pub const UV_BAKER_MATCHA_0: UvRect = UvRect::px(276, 424, 48, 48);
pub const UV_BAKER_MATCHA_1: UvRect = UvRect::px(326, 424, 48, 48);
pub const UV_BAKER_MATCHA_2: UvRect = UvRect::px(376, 424, 48, 48);
pub const UV_BAKER_PUMPKIN_0: UvRect = UvRect::px(426, 424, 48, 48);
pub const UV_BAKER_PUMPKIN_1: UvRect = UvRect::px(476, 424, 48, 48);
pub const UV_BAKER_PUMPKIN_2: UvRect = UvRect::px(526, 424, 48, 48);
pub const UV_BAKER_ROYAL_0: UvRect = UvRect::px(576, 424, 48, 48);
pub const UV_BAKER_ROYAL_1: UvRect = UvRect::px(626, 424, 48, 48);
pub const UV_BAKER_ROYAL_2: UvRect = UvRect::px(676, 424, 48, 48);
pub const UV_BOOKSHELF: UvRect = UvRect::px(172, 244, 92, 112);
pub const UV_BREAD_BARREL: UvRect = UvRect::px(890, 244, 52, 68);
pub const UV_BUSH: UvRect = UvRect::px(2, 424, 64, 52);
pub const UV_CANDELABRA: UvRect = UvRect::px(836, 244, 52, 76);
pub const UV_CARPET: UvRect = UvRect::px(100, 358, 64, 64);
pub const UV_CAT_A: UvRect = UvRect::px(828, 424, 44, 34);
pub const UV_CAT_B: UvRect = UvRect::px(874, 424, 44, 34);
pub const UV_CHEST: UvRect = UvRect::px(68, 424, 56, 52);
pub const UV_COBBLE: UvRect = UvRect::px(166, 358, 64, 64);
pub const UV_COTTAGE: UvRect = UvRect::px(2, 2, 300, 240);
pub const UV_CRUMB_SIGIL: UvRect = UvRect::px(304, 2, 184, 184);
pub const UV_CRYSTAL: UvRect = UvRect::px(726, 424, 34, 48);
pub const UV_DESK: UvRect = UvRect::px(598, 244, 116, 86);
pub const UV_EASEL: UvRect = UvRect::px(944, 244, 52, 68);
pub const UV_EXCLAIM: UvRect = UvRect::px(52, 478, 24, 24);
pub const UV_EXCUSES_BOARD: UvRect = UvRect::px(336, 244, 92, 92);
pub const UV_EXIT_MAT: UvRect = UvRect::px(232, 358, 64, 64);
pub const UV_FENCE: UvRect = UvRect::px(762, 424, 64, 40);
pub const UV_FORGE_SLATE: UvRect = UvRect::px(298, 358, 64, 64);
pub const UV_GOAL_ARCH: UvRect = UvRect::px(2, 244, 168, 112);
pub const UV_GRASS: UvRect = UvRect::px(364, 358, 64, 64);
pub const UV_HEART: UvRect = UvRect::px(78, 478, 24, 24);
pub const UV_LANTERN: UvRect = UvRect::px(612, 358, 40, 64);
pub const UV_LEAF: UvRect = UvRect::px(182, 478, 16, 16);
pub const UV_MAPLE_A: UvRect = UvRect::px(490, 2, 124, 136);
pub const UV_MAPLE_B: UvRect = UvRect::px(616, 2, 124, 136);
pub const UV_MOD_PEDESTAL: UvRect = UvRect::px(716, 244, 64, 84);
pub const UV_NOTICE_BOARD: UvRect = UvRect::px(430, 244, 92, 92);
pub const UV_NPC_COG: UvRect = UvRect::px(712, 358, 56, 56);
pub const UV_NPC_KAREN: UvRect = UvRect::px(770, 358, 56, 56);
pub const UV_NPC_MASTER: UvRect = UvRect::px(828, 358, 56, 56);
pub const UV_NPC_PIP: UvRect = UvRect::px(886, 358, 56, 56);
pub const UV_NPC_SAGE: UvRect = UvRect::px(944, 358, 56, 56);
pub const UV_OVEN: UvRect = UvRect::px(742, 2, 128, 128);
pub const UV_PUDDLE: UvRect = UvRect::px(2, 358, 96, 64);
pub const UV_SCROLL_STAND: UvRect = UvRect::px(524, 244, 72, 88);
pub const UV_SHADOW: UvRect = UvRect::px(2, 478, 48, 28);
pub const UV_SIGNPOST: UvRect = UvRect::px(782, 244, 52, 78);
pub const UV_SMOKE: UvRect = UvRect::px(104, 478, 24, 24);
pub const UV_SPARK: UvRect = UvRect::px(200, 478, 16, 16);
pub const UV_STAINED_GLASS: UvRect = UvRect::px(266, 244, 68, 96);
pub const UV_STAR_STAMP: UvRect = UvRect::px(130, 478, 24, 24);
pub const UV_TALK: UvRect = UvRect::px(156, 478, 24, 24);
pub const UV_TIMBER_WALL: UvRect = UvRect::px(430, 358, 64, 64);
pub const UV_WOOD_FLOOR: UvRect = UvRect::px(496, 358, 64, 64);

/// Pixel-space portrait rects `(x, y, w, h)` for crisp 2D dialogue portrait blitting.
pub const PORTRAIT_MASTER: (f64, f64, f64, f64) = (828.0, 358.0, 56.0, 56.0);
pub const PORTRAIT_PIP: (f64, f64, f64, f64) = (886.0, 358.0, 56.0, 56.0);
pub const PORTRAIT_COG: (f64, f64, f64, f64) = (712.0, 358.0, 56.0, 56.0);
pub const PORTRAIT_KAREN: (f64, f64, f64, f64) = (770.0, 358.0, 56.0, 56.0);
pub const PORTRAIT_SAGE: (f64, f64, f64, f64) = (944.0, 358.0, 56.0, 56.0);
pub const PORTRAIT_CAT: (f64, f64, f64, f64) = (828.0, 424.0, 44.0, 34.0);

/// Swappable Baker-Mage outfits (pre-baked into `atelier-atlas.png`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Outfit {
    Pumpkin = 0,
    Matcha = 1,
    Berry = 2,
    Royal = 3,
}

impl Outfit {
    pub const ALL: [Outfit; 4] = [Outfit::Pumpkin, Outfit::Matcha, Outfit::Berry, Outfit::Royal];

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Matcha,
            2 => Self::Berry,
            3 => Self::Royal,
            _ => Self::Pumpkin,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pumpkin => "Autumn Pumpkin",
            Self::Matcha => "Matcha Sage",
            Self::Berry => "Midnight Berry",
            Self::Royal => "Royal Gold",
        }
    }

    pub fn swatch_hex(self) -> &'static str {
        match self {
            Self::Pumpkin => "#e8742c",
            Self::Matcha => "#4e9a52",
            Self::Berry => "#7a4ea8",
            Self::Royal => "#d9a430",
        }
    }
}

pub fn uv_baker(outfit: Outfit, frame: u8) -> UvRect {
    match (outfit, frame % 3) {
        (Outfit::Pumpkin, 0) => UV_BAKER_PUMPKIN_0,
        (Outfit::Pumpkin, 1) => UV_BAKER_PUMPKIN_1,
        (Outfit::Pumpkin, _) => UV_BAKER_PUMPKIN_2,
        (Outfit::Matcha, 0) => UV_BAKER_MATCHA_0,
        (Outfit::Matcha, 1) => UV_BAKER_MATCHA_1,
        (Outfit::Matcha, _) => UV_BAKER_MATCHA_2,
        (Outfit::Berry, 0) => UV_BAKER_BERRY_0,
        (Outfit::Berry, 1) => UV_BAKER_BERRY_1,
        (Outfit::Berry, _) => UV_BAKER_BERRY_2,
        (Outfit::Royal, 0) => UV_BAKER_ROYAL_0,
        (Outfit::Royal, 1) => UV_BAKER_ROYAL_1,
        (Outfit::Royal, _) => UV_BAKER_ROYAL_2,
    }
}

pub fn uv_npc(npc: NpcId) -> UvRect {
    match npc {
        NpcId::Master => UV_NPC_MASTER,
        NpcId::Pip => UV_NPC_PIP,
        NpcId::Cog => UV_NPC_COG,
        NpcId::Karen => UV_NPC_KAREN,
        NpcId::Sage => UV_NPC_SAGE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_atlas_uvs_are_valid_and_in_bounds() {
        let all = [
            UV_COTTAGE, UV_CRUMB_SIGIL, UV_MAPLE_A, UV_MAPLE_B, UV_OVEN,
            UV_GOAL_ARCH, UV_BOOKSHELF, UV_STAINED_GLASS, UV_EXCUSES_BOARD,
            UV_NOTICE_BOARD, UV_SCROLL_STAND, UV_DESK, UV_MOD_PEDESTAL,
            UV_SIGNPOST, UV_CANDELABRA, UV_BREAD_BARREL, UV_EASEL,
            UV_PUDDLE, UV_CARPET, UV_COBBLE, UV_EXIT_MAT, UV_FORGE_SLATE,
            UV_GRASS, UV_TIMBER_WALL, UV_WOOD_FLOOR, UV_LANTERN,
            UV_ANVIL, UV_NPC_COG, UV_NPC_KAREN, UV_NPC_MASTER, UV_NPC_PIP,
            UV_NPC_SAGE, UV_BUSH, UV_CHEST, UV_CRYSTAL, UV_FENCE,
            UV_CAT_A, UV_CAT_B, UV_SHADOW,
            UV_EXCLAIM, UV_HEART, UV_SMOKE, UV_STAR_STAMP, UV_TALK, UV_LEAF, UV_SPARK,
        ];
        for r in all {
            assert!(r.u0 >= 0.0 && r.u0 < r.u1 && r.u1 <= 1.0, "{r:?}");
            assert!(r.v0 >= 0.0 && r.v0 < r.v1 && r.v1 <= 1.0, "{r:?}");
        }
    }

    #[test]
    fn outfits_map_to_distinct_uv_cells() {
        let p = uv_baker(Outfit::Pumpkin, 0);
        let m = uv_baker(Outfit::Matcha, 0);
        let b = uv_baker(Outfit::Berry, 0);
        let r = uv_baker(Outfit::Royal, 0);
        assert_ne!(p, m);
        assert_ne!(m, b);
        assert_ne!(b, r);
        assert_ne!(r, p);
    }
}
