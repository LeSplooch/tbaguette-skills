//! Procedural 256x256 RGBA8 pixel-art texture atlas for the Cozy Autumn Lantern Courtyard.
//! Every tile and sprite is baked deterministically in pure Rust with crisp 1px dark outlines,
//! mortar bevels, and subtle warm shading so WebGL2 can sample it with `GL_NEAREST` and zero
//! external asset downloads.

pub const ATLAS_SIZE: usize = 256;

/// Normalized UV rectangle `(u0, v0, u1, v1)` inside the 256x256 atlas.
#[derive(Clone, Copy, Debug)]
pub struct UvRect {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

impl UvRect {
    const fn px(x: usize, y: usize, w: usize, h: usize) -> Self {
        let s = ATLAS_SIZE as f32;
        // Inset by 0.2 px to avoid edge bleeding even under precision drift.
        Self {
            u0: (x as f32 + 0.2) / s,
            v0: (y as f32 + 0.2) / s,
            u1: ((x + w) as f32 - 0.2) / s,
            v1: ((y + h) as f32 - 0.2) / s,
        }
    }
}

pub const UV_COBBLE: UvRect = UvRect::px(0, 0, 16, 16);
pub const UV_COBBLE_LEAF: UvRect = UvRect::px(16, 0, 16, 16);
pub const UV_PUDDLE: UvRect = UvRect::px(32, 0, 16, 16);
pub const UV_STUCCO: UvRect = UvRect::px(48, 0, 16, 16);
pub const UV_STUCCO_BRACE: UvRect = UvRect::px(64, 0, 16, 16);
pub const UV_WINDOW: UvRect = UvRect::px(80, 0, 16, 16);
pub const UV_ROOF: UvRect = UvRect::px(96, 0, 16, 16);
pub const UV_DOOR: UvRect = UvRect::px(112, 0, 16, 16);
pub const UV_STONE_WALL: UvRect = UvRect::px(128, 0, 16, 16);
pub const UV_OVEN_STONE: UvRect = UvRect::px(144, 0, 16, 16);
pub const UV_BOOKSHELF: UvRect = UvRect::px(160, 0, 16, 16);
pub const UV_FENCE: UvRect = UvRect::px(176, 0, 16, 16);

pub const UV_WOOD_PLANK: UvRect = UvRect::px(0, 16, 16, 16);
pub const UV_STONE_CAP: UvRect = UvRect::px(16, 16, 16, 16);
pub const UV_GRASS: UvRect = UvRect::px(32, 16, 16, 16);
pub const UV_POTION_SHELF: UvRect = UvRect::px(48, 16, 16, 16);
pub const UV_EASEL: UvRect = UvRect::px(64, 16, 16, 16);
pub const UV_FLOUR_SACK: UvRect = UvRect::px(80, 16, 16, 16);
pub const UV_PUMPKIN: UvRect = UvRect::px(96, 16, 16, 16);
pub const UV_LANTERN: UvRect = UvRect::px(112, 16, 16, 16);
pub const UV_BREAD_BARREL: UvRect = UvRect::px(128, 16, 16, 16);
pub const UV_FLAME_A: UvRect = UvRect::px(144, 16, 16, 16);
pub const UV_FLAME_B: UvRect = UvRect::px(160, 16, 16, 16);
#[allow(dead_code)]
pub const UV_TRUNK: UvRect = UvRect::px(176, 16, 16, 16);

pub const UV_BAKER_IDLE: UvRect = UvRect::px(0, 32, 32, 32);
pub const UV_BAKER_WALK_A: UvRect = UvRect::px(32, 32, 32, 32);
pub const UV_BAKER_WALK_B: UvRect = UvRect::px(64, 32, 32, 32);
pub const UV_CAT_A: UvRect = UvRect::px(96, 32, 32, 32);
pub const UV_CAT_B: UvRect = UvRect::px(128, 32, 32, 32);
pub const UV_FRESH_SIGN: UvRect = UvRect::px(160, 32, 32, 16);
#[allow(dead_code)]
pub const UV_CHALK_BREAD: UvRect = UvRect::px(160, 48, 32, 16);

pub const UV_MAPLE_A: UvRect = UvRect::px(0, 64, 48, 48);
pub const UV_MAPLE_B: UvRect = UvRect::px(48, 64, 48, 48);
pub const UV_BUSH: UvRect = UvRect::px(96, 64, 32, 32);
pub const UV_LEAF: UvRect = UvRect::px(128, 64, 16, 16);
pub const UV_SMOKE: UvRect = UvRect::px(144, 64, 16, 16);
pub const UV_SPARK: UvRect = UvRect::px(160, 64, 16, 16);
pub const UV_HEART: UvRect = UvRect::px(176, 64, 16, 16);
pub const UV_WINDOW_DORMER: UvRect = UvRect::px(128, 80, 16, 16);
pub const UV_CRATE: UvRect = UvRect::px(144, 80, 16, 16);
pub const UV_LOAF_TRAY: UvRect = UvRect::px(160, 80, 16, 16);

pub const UV_CRUMB_SIGIL: UvRect = UvRect::px(192, 0, 64, 64);

struct Canvas {
    pixels: Vec<u8>,
}

impl Canvas {
    fn new() -> Self {
        Self {
            pixels: vec![0; ATLAS_SIZE * ATLAS_SIZE * 4],
        }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= ATLAS_SIZE as i32 || y >= ATLAS_SIZE as i32 {
            return;
        }
        let i = ((y as usize) * ATLAS_SIZE + (x as usize)) * 4;
        self.pixels[i] = c[0];
        self.pixels[i + 1] = c[1];
        self.pixels[i + 2] = c[2];
        self.pixels[i + 3] = c[3];
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                self.put(x + dx, y + dy, c);
            }
        }
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, ox: i32, oy: i32, w: i32, h: i32, c: [u8; 4]) {
        let r2 = r * r;
        for y in 0..h {
            for x in 0..w {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.put(ox + x, oy + y, c);
                }
            }
        }
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [u8; 4]) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.put(
                (x0 + (x1 - x0) * t).round() as i32,
                (y0 + (y1 - y0) * t).round() as i32,
                c,
            );
        }
    }

    /// Crisp 1px dark outline around non-transparent pixels within a sprite cell.
    fn outline_cell(&mut self, ox: usize, oy: usize, w: usize, h: usize, c: [u8; 4]) {
        let mut to_paint = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let i = ((oy + y) * ATLAS_SIZE + (ox + x)) * 4;
                if self.pixels[i + 3] > 0 {
                    continue;
                }
                let mut touches = false;
                for (nx, ny) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                    let px = x as i32 + nx;
                    let py = y as i32 + ny;
                    if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                        let ni = ((oy + py as usize) * ATLAS_SIZE + (ox + px as usize)) * 4;
                        if self.pixels[ni + 3] > 180 {
                            touches = true;
                            break;
                        }
                    }
                }
                if touches {
                    to_paint.push((ox + x, oy + y));
                }
            }
        }
        for (px, py) in to_paint {
            self.put(px as i32, py as i32, c);
        }
    }
}

#[inline]
const fn rgb(r: u8, g: u8, b: u8) -> [u8; 4] {
    [r, g, b, 255]
}

#[inline]
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    [r, g, b, a]
}

#[inline]
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut n = x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

const OUTLINE: [u8; 4] = rgb(24, 15, 19);

pub fn build_atlas() -> Vec<u8> {
    let mut cv = Canvas::new();

    paint_cobble(&mut cv, 0, 0, false);
    paint_cobble(&mut cv, 16, 0, true);
    paint_puddle(&mut cv, 32, 0);
    paint_stucco(&mut cv, 48, 0, false);
    paint_stucco(&mut cv, 64, 0, true);
    paint_window(&mut cv, 80, 0, false);
    paint_roof(&mut cv, 96, 0);
    paint_door(&mut cv, 112, 0);
    paint_stone_wall(&mut cv, 128, 0);
    paint_oven(&mut cv, 144, 0);
    paint_bookshelf(&mut cv, 160, 0, false);
    paint_fence(&mut cv, 176, 0);

    paint_wood_plank(&mut cv, 0, 16);
    paint_stone_cap(&mut cv, 16, 16);
    paint_grass(&mut cv, 32, 16);
    paint_bookshelf(&mut cv, 48, 16, true);
    paint_easel(&mut cv, 64, 16);
    paint_flour_sack(&mut cv, 80, 16);
    paint_pumpkin(&mut cv, 96, 16);
    paint_lantern(&mut cv, 112, 16);
    paint_bread_barrel(&mut cv, 128, 16);
    paint_flame(&mut cv, 144, 16, false);
    paint_flame(&mut cv, 160, 16, true);
    paint_trunk(&mut cv, 176, 16);

    paint_baker(&mut cv, 0, 32, 0);
    paint_baker(&mut cv, 32, 32, 1);
    paint_baker(&mut cv, 64, 32, 2);
    paint_cat(&mut cv, 96, 32, false);
    paint_cat(&mut cv, 128, 32, true);
    paint_fresh_sign(&mut cv, 160, 32);
    paint_chalk_bread(&mut cv, 160, 48);

    paint_maple(&mut cv, 0, 64, false);
    paint_maple(&mut cv, 48, 64, true);
    paint_bush(&mut cv, 96, 64);
    paint_leaf(&mut cv, 128, 64);
    paint_smoke(&mut cv, 144, 64);
    paint_spark(&mut cv, 160, 64);
    paint_heart(&mut cv, 176, 64);
    paint_window(&mut cv, 128, 80, true);
    paint_crate(&mut cv, 144, 80);
    paint_loaf_tray(&mut cv, 160, 80);

    paint_crumb_sigil(&mut cv, 192, 0);

    cv.pixels
}

fn paint_cobble(cv: &mut Canvas, ox: i32, oy: i32, with_leaves: bool) {
    let mortar = rgb(38, 32, 46);
    let tones = [
        rgb(78, 76, 98),
        rgb(92, 88, 112),
        rgb(68, 66, 86),
        rgb(102, 95, 114),
    ];
    cv.rect(ox, oy, 16, 16, mortar);
    // 4 staggered stone rows
    let rows: [(i32, i32, i32); 9] = [
        (0, 0, 7),
        (8, 0, 8),
        (0, 4, 4),
        (5, 4, 7),
        (13, 4, 3),
        (0, 8, 8),
        (9, 8, 7),
        (0, 12, 5),
        (6, 12, 10),
    ];
    for (idx, (sx, sy, sw)) in rows.iter().enumerate() {
        let base = tones[(hash(idx as u32, ox as u32, 7) as usize) % tones.len()];
        let hi = rgb(
            base[0].saturating_add(16),
            base[1].saturating_add(15),
            base[2].saturating_add(14),
        );
        let lo = rgb(
            base[0].saturating_sub(12),
            base[1].saturating_sub(12),
            base[2].saturating_sub(10),
        );
        let w = (*sw - 1).max(2);
        cv.rect(ox + sx, oy + sy, w, 3, base);
        cv.rect(ox + sx, oy + sy, w, 1, hi);
        cv.rect(ox + sx, oy + sy + 2, w, 1, lo);
    }
    if with_leaves {
        // Scattered crisp autumn maple leaves & tiny moss specks
        cv.rect(ox + 3, oy + 5, 2, 1, rgb(214, 104, 42));
        cv.put(ox + 4, oy + 6, rgb(238, 152, 54));
        cv.rect(ox + 11, oy + 10, 2, 2, rgb(186, 74, 36));
        cv.put(ox + 12, oy + 10, rgb(242, 168, 66));
        cv.put(ox + 7, oy + 2, rgb(88, 104, 62));
    }
}

fn paint_puddle(cv: &mut Canvas, ox: i32, oy: i32) {
    paint_cobble(cv, ox, oy, false);
    // Crisp dark puddle basin with bright rim highlight; alpha = 210 signals reflection mask in shader
    let rim = rgb(118, 126, 154);
    let deep = rgba(26, 28, 48, 255);
    cv.disc(8.0, 8.0, 7.2, ox, oy, 16, 16, rim);
    cv.disc(8.0, 8.0, 6.2, ox, oy, 16, 16, deep);
    cv.rect(ox + 4, oy + 4, 3, 1, rgb(100, 114, 146));
    cv.rect(ox + 9, oy + 11, 3, 1, rgb(86, 98, 128));
}

fn paint_stucco(cv: &mut Canvas, ox: i32, oy: i32, braced: bool) {
    let cream = rgb(218, 198, 166);
    let shade = rgb(196, 173, 138);
    let beam = rgb(78, 48, 32);
    let beam_hi = rgb(104, 66, 44);
    cv.rect(ox, oy, 16, 16, cream);
    for y in 0..16 {
        for x in 0..16 {
            if hash(x as u32, y as u32, 31) & 7 == 0 {
                cv.put(ox + x, oy + y, shade);
            }
        }
    }
    cv.rect(ox, oy, 16, 2, beam);
    cv.rect(ox, oy + 14, 16, 2, beam);
    cv.rect(ox, oy, 2, 16, beam);
    cv.rect(ox + 14, oy, 2, 16, beam);
    cv.rect(ox + 1, oy + 1, 14, 1, beam_hi);
    if braced {
        cv.line(
            (ox + 2) as f32,
            (oy + 2) as f32,
            (ox + 13) as f32,
            (oy + 13) as f32,
            beam,
        );
        cv.line(
            (ox + 13) as f32,
            (oy + 2) as f32,
            (ox + 2) as f32,
            (oy + 13) as f32,
            beam,
        );
    }
}

fn paint_window(cv: &mut Canvas, ox: i32, oy: i32, dormer: bool) {
    paint_stucco(cv, ox, oy, false);
    let frame = rgb(64, 38, 24);
    let sill = rgb(120, 82, 52);
    let glow_core = rgb(255, 240, 174);
    let glow_mid = rgb(246, 180, 74);
    let glow_edge = rgb(212, 118, 40);
    // Arch / window opening
    cv.rect(ox + 3, oy + 2, 10, 12, frame);
    cv.rect(ox + 4, oy + 1, 8, 1, frame);
    cv.rect(ox + 4, oy + 3, 8, 9, glow_edge);
    cv.rect(ox + 5, oy + 3, 6, 8, glow_mid);
    cv.rect(ox + 6, oy + 4, 4, 5, glow_core);
    // Leaded mullion crossbars
    cv.rect(ox + 7, oy + 3, 2, 9, frame);
    cv.rect(ox + 4, oy + 7, 8, 1, frame);
    // Window sill / autumn flowerbox
    cv.rect(ox + 2, oy + 12, 12, 2, sill);
    if dormer {
        cv.rect(ox + 3, oy + 11, 2, 2, rgb(84, 120, 56));
        cv.rect(ox + 5, oy + 11, 2, 1, rgb(228, 96, 48));
        cv.rect(ox + 9, oy + 11, 2, 2, rgb(84, 120, 56));
        cv.rect(ox + 11, oy + 11, 2, 1, rgb(245, 184, 62));
    }
}

fn paint_roof(cv: &mut Canvas, ox: i32, oy: i32) {
    let base = rgb(52, 58, 82);
    let hi = rgb(78, 86, 114);
    let lo = rgb(34, 36, 54);
    cv.rect(ox, oy, 16, 16, lo);
    for row in 0..4 {
        let y = oy + row * 4;
        let off = (row % 2) * 2;
        for col in -1..4 {
            let x = ox + col * 4 + off;
            for dx in 0..3 {
                let px = x + dx;
                if px >= ox && px < ox + 16 {
                    cv.put(px, y, hi);
                    cv.put(px, y + 1, base);
                    cv.put(px, y + 2, base);
                }
            }
        }
    }
    // Fallen autumn maple leaf specks on roof
    cv.rect(ox + 4, oy + 3, 2, 1, rgb(226, 112, 42));
    cv.put(ox + 12, oy + 9, rgb(242, 158, 56));
    cv.put(ox + 2, oy + 12, rgb(196, 78, 40));
}

fn paint_door(cv: &mut Canvas, ox: i32, oy: i32) {
    paint_stucco(cv, ox, oy, false);
    let stone = rgb(120, 114, 128);
    let stone_lo = rgb(78, 72, 86);
    let wood = rgb(98, 56, 32);
    let wood_lo = rgb(62, 34, 20);
    let wood_hi = rgb(134, 80, 44);
    cv.rect(ox + 2, oy + 2, 12, 14, stone);
    cv.rect(ox + 3, oy + 1, 10, 2, stone);
    cv.rect(ox + 2, oy + 14, 12, 2, stone_lo);
    cv.rect(ox + 4, oy + 3, 8, 13, wood);
    cv.rect(ox + 5, oy + 2, 6, 2, wood);
    for px in [5, 7, 9, 11] {
        cv.rect(ox + px, oy + 3, 1, 13, wood_lo);
    }
    cv.rect(ox + 4, oy + 4, 8, 1, wood_hi);
    // Iron hinges & glowing brass ring handle
    cv.rect(ox + 4, oy + 6, 3, 1, rgb(42, 38, 46));
    cv.rect(ox + 4, oy + 11, 3, 1, rgb(42, 38, 46));
    cv.rect(ox + 9, oy + 9, 2, 2, rgb(238, 184, 72));
}

fn paint_stone_wall(cv: &mut Canvas, ox: i32, oy: i32) {
    let mortar = rgb(40, 34, 44);
    cv.rect(ox, oy, 16, 16, mortar);
    let stones = [
        (0, 0, 7, 4),
        (8, 0, 8, 4),
        (0, 5, 4, 5),
        (5, 5, 6, 5),
        (12, 5, 4, 5),
        (0, 11, 9, 5),
        (10, 11, 6, 5),
    ];
    for (i, (sx, sy, sw, sh)) in stones.iter().enumerate() {
        let base = if i % 2 == 0 {
            rgb(104, 96, 112)
        } else {
            rgb(88, 82, 98)
        };
        cv.rect(ox + sx, oy + sy, sw - 1, sh - 1, base);
        cv.rect(ox + sx, oy + sy, sw - 1, 1, rgb(132, 122, 138));
    }
    // Warm moss patches
    cv.rect(ox + 1, oy + 11, 3, 1, rgb(92, 112, 62));
    cv.rect(ox + 11, oy + 6, 2, 1, rgb(92, 112, 62));
}

fn paint_oven(cv: &mut Canvas, ox: i32, oy: i32) {
    paint_stone_wall(cv, ox, oy);
    // Warm brick arch surrounding blazing fire opening
    let brick = rgb(164, 86, 56);
    let brick_hi = rgb(198, 118, 72);
    let dark = rgb(36, 18, 16);
    cv.rect(ox + 2, oy + 4, 12, 12, brick);
    cv.rect(ox + 3, oy + 3, 10, 2, brick_hi);
    cv.rect(ox + 4, oy + 6, 8, 8, dark);
    cv.rect(ox + 5, oy + 5, 6, 2, dark);
    // Glowing hearth floor embers
    cv.rect(ox + 5, oy + 10, 6, 3, rgb(228, 102, 34));
    cv.rect(ox + 6, oy + 9, 4, 3, rgb(252, 182, 64));
    cv.rect(ox + 7, oy + 10, 2, 2, rgb(255, 240, 178));
    cv.rect(ox + 1, oy + 13, 14, 3, rgb(118, 108, 122));
}

fn paint_bookshelf(cv: &mut Canvas, ox: i32, oy: i32, potions: bool) {
    let wood = rgb(88, 52, 32);
    let back = rgb(38, 22, 16);
    let shelf_hi = rgb(124, 78, 46);
    cv.rect(ox, oy, 16, 16, wood);
    cv.rect(ox + 1, oy + 1, 14, 14, back);
    let book_colors = [
        rgb(198, 76, 68),
        rgb(76, 168, 152),
        rgb(232, 178, 66),
        rgb(138, 108, 198),
        rgb(104, 164, 88),
        rgb(74, 134, 212),
        rgb(224, 122, 64),
    ];
    for row in 0..3 {
        let sy = oy + 1 + row * 5;
        cv.rect(ox + 1, sy + 4, 14, 1, shelf_hi);
        if potions && row == 0 {
            // Glowing alchemy flasks on top shelf
            let flasks = [
                (2, rgb(92, 224, 176)),
                (6, rgb(238, 102, 176)),
                (10, rgb(112, 196, 250)),
            ];
            for (fx, fc) in flasks {
                cv.rect(ox + fx + 1, sy, 1, 1, rgb(220, 232, 240));
                cv.rect(ox + fx, sy + 1, 3, 3, fc);
                cv.put(ox + fx, sy + 1, rgb(255, 255, 240));
            }
        } else {
            let mut bx = 1;
            let mut idx = row as usize * 3;
            while bx < 14 {
                let bw = if idx % 3 == 0 { 2 } else { 2 };
                let bh = if idx % 2 == 0 { 4 } else { 3 };
                let c = book_colors[(idx + hash(bx as u32, row as u32, 11) as usize) % book_colors.len()];
                cv.rect(ox + bx, sy + (4 - bh), bw, bh, c);
                cv.put(ox + bx, sy + (4 - bh) + 1, rgb(250, 228, 168));
                bx += bw + 1;
                idx += 1;
            }
        }
    }
}

fn paint_fence(cv: &mut Canvas, ox: i32, oy: i32) {
    let wood = rgb(112, 72, 42);
    let hi = rgb(146, 98, 58);
    cv.rect(ox, oy + 6, 16, 2, wood);
    cv.rect(ox, oy + 11, 16, 2, wood);
    for px in [1, 5, 9, 13] {
        cv.rect(ox + px, oy + 3, 2, 13, wood);
        cv.rect(ox + px, oy + 3, 2, 1, hi);
    }
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_wood_plank(cv: &mut Canvas, ox: i32, oy: i32) {
    let base = rgb(126, 82, 48);
    let hi = rgb(156, 106, 62);
    let lo = rgb(86, 52, 30);
    cv.rect(ox, oy, 16, 16, base);
    for y in [0, 4, 8, 12] {
        cv.rect(ox, oy + y, 16, 1, hi);
        cv.rect(ox, oy + y + 3, 16, 1, lo);
    }
    cv.rect(ox + 6, oy, 1, 4, lo);
    cv.rect(ox + 12, oy + 4, 1, 4, lo);
    cv.rect(ox + 4, oy + 8, 1, 4, lo);
}

fn paint_stone_cap(cv: &mut Canvas, ox: i32, oy: i32) {
    let base = rgb(134, 126, 140);
    let hi = rgb(164, 156, 168);
    let lo = rgb(94, 86, 102);
    cv.rect(ox, oy, 16, 16, base);
    cv.rect(ox, oy, 16, 2, hi);
    cv.rect(ox, oy + 14, 16, 2, lo);
    cv.rect(ox + 7, oy, 1, 16, lo);
}

fn paint_grass(cv: &mut Canvas, ox: i32, oy: i32) {
    let base = rgb(62, 74, 48);
    let hi = rgb(84, 96, 60);
    let lo = rgb(44, 52, 36);
    cv.rect(ox, oy, 16, 16, base);
    for y in 0..16 {
        for x in 0..16 {
            let h = hash(x as u32, y as u32, 99) & 7;
            if h == 0 {
                cv.put(ox + x, oy + y, hi);
            } else if h == 1 {
                cv.put(ox + x, oy + y, lo);
            }
        }
    }
    cv.rect(ox + 4, oy + 5, 2, 1, rgb(212, 98, 42));
    cv.rect(ox + 10, oy + 11, 2, 1, rgb(236, 158, 56));
}

fn paint_easel(cv: &mut Canvas, ox: i32, oy: i32) {
    let wood = rgb(120, 74, 42);
    let board = rgb(38, 30, 34);
    cv.rect(ox + 2, oy + 12, 2, 4, wood);
    cv.rect(ox + 12, oy + 12, 2, 4, wood);
    cv.rect(ox + 2, oy + 2, 12, 11, wood);
    cv.rect(ox + 3, oy + 3, 10, 9, board);
    // Cute drawn golden loaf on chalkboard
    cv.rect(ox + 5, oy + 6, 6, 4, rgb(238, 174, 72));
    cv.rect(ox + 6, oy + 5, 4, 1, rgb(252, 212, 116));
    cv.put(ox + 6, oy + 7, rgb(186, 110, 42));
    cv.put(ox + 9, oy + 7, rgb(186, 110, 42));
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_flour_sack(cv: &mut Canvas, ox: i32, oy: i32) {
    let cream = rgb(236, 224, 196);
    let shade = rgb(196, 178, 148);
    let tie = rgb(148, 102, 58);
    cv.disc(8.0, 10.5, 5.2, ox, oy, 16, 16, cream);
    cv.disc(8.5, 11.5, 4.2, ox, oy, 16, 16, shade);
    cv.disc(7.2, 9.8, 3.6, ox, oy, 16, 16, cream);
    cv.rect(ox + 6, oy + 4, 4, 2, tie);
    cv.rect(ox + 5, oy + 2, 6, 2, cream);
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_pumpkin(cv: &mut Canvas, ox: i32, oy: i32) {
    let orange = rgb(236, 122, 34);
    let hi = rgb(252, 168, 68);
    let lo = rgb(176, 74, 24);
    cv.rect(ox + 7, oy + 3, 2, 3, rgb(92, 134, 58));
    cv.disc(5.5, 10.0, 3.8, ox, oy, 16, 16, lo);
    cv.disc(10.5, 10.0, 3.8, ox, oy, 16, 16, lo);
    cv.disc(8.0, 10.0, 4.2, ox, oy, 16, 16, orange);
    cv.rect(ox + 6, oy + 7, 2, 4, hi);
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_lantern(cv: &mut Canvas, ox: i32, oy: i32) {
    let iron = rgb(44, 38, 48);
    cv.rect(ox + 7, oy + 1, 2, 3, iron);
    cv.rect(ox + 5, oy + 4, 6, 1, iron);
    cv.rect(ox + 4, oy + 5, 8, 7, rgb(228, 138, 38));
    cv.rect(ox + 5, oy + 6, 6, 5, rgb(255, 204, 88));
    cv.rect(ox + 6, oy + 7, 4, 3, rgb(255, 246, 198));
    cv.rect(ox + 4, oy + 5, 1, 7, iron);
    cv.rect(ox + 11, oy + 5, 1, 7, iron);
    cv.rect(ox + 4, oy + 12, 8, 1, iron);
    cv.rect(ox + 6, oy + 13, 4, 1, iron);
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_bread_barrel(cv: &mut Canvas, ox: i32, oy: i32) {
    let wood = rgb(134, 86, 48);
    let band = rgb(54, 48, 56);
    let bread = rgb(232, 168, 72);
    let hi = rgb(252, 208, 114);
    // Golden baguettes poking up
    for (bx, by) in [(4, 2), (7, 1), (10, 3)] {
        cv.rect(ox + bx, oy + by, 2, 6, bread);
        cv.put(ox + bx, oy + by, hi);
        cv.put(ox + bx + 1, oy + by + 2, rgb(186, 116, 42));
    }
    cv.rect(ox + 3, oy + 6, 10, 9, wood);
    cv.rect(ox + 2, oy + 8, 12, 1, band);
    cv.rect(ox + 2, oy + 13, 12, 1, band);
    cv.rect(ox + 5, oy + 7, 1, 7, rgb(92, 54, 30));
    cv.rect(ox + 10, oy + 7, 1, 7, rgb(92, 54, 30));
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_flame(cv: &mut Canvas, ox: i32, oy: i32, alt: bool) {
    let shift = if alt { 1 } else { -1 };
    cv.disc(8.0, 11.0, 4.5, ox, oy, 16, 16, rgb(232, 92, 32));
    cv.disc(8.0 + shift as f32 * 0.5, 9.0, 3.0, ox, oy, 16, 16, rgb(252, 168, 48));
    cv.disc(8.0, 10.5, 2.2, ox, oy, 16, 16, rgb(255, 242, 178));
    cv.put(ox + 7 + shift, oy + 4, rgb(255, 198, 72));
}

fn paint_trunk(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.rect(ox, oy, 16, 16, rgb(74, 46, 36));
    cv.rect(ox + 3, oy, 2, 16, rgb(96, 62, 48));
    cv.rect(ox + 11, oy, 2, 16, rgb(52, 32, 26));
}

fn paint_baker(cv: &mut Canvas, ox: i32, oy: i32, frame: u8) {
    // Kawaii chibi autumn baker-mage (32x32) with pumpkin-orange toque, brown bob, cloak & lantern
    let bob = if frame == 0 { 0 } else { -1 };
    let foot_l = if frame == 1 { -1 } else { 0 };
    let foot_r = if frame == 2 { -1 } else { 0 };
    let lantern_dy = if frame == 1 { -1 } else { 0 };

    let hat = rgb(232, 116, 44);
    let hat_hi = rgb(250, 166, 78);
    let hat_lo = rgb(174, 68, 28);
    let hair = rgb(94, 58, 38);
    let skin = rgb(252, 218, 186);
    let blush = rgb(242, 148, 132);
    let cloak = rgb(214, 92, 38);
    let apron = rgb(248, 234, 204);
    let boot = rgb(72, 44, 30);

    // Puffy autumn beret/toque
    cv.disc(16.0, 9.0 + bob as f32, 6.8, ox, oy, 32, 32, hat);
    cv.disc(14.5, 7.5 + bob as f32, 4.0, ox, oy, 32, 32, hat_hi);
    cv.rect(ox + 10, oy + 12 + bob, 12, 2, hat_lo);
    cv.rect(ox + 15, oy + 2 + bob, 2, 2, hat_lo);

    // Hair & face
    cv.rect(ox + 10, oy + 14 + bob, 12, 7, hair);
    cv.rect(ox + 11, oy + 14 + bob, 10, 6, skin);
    // Cute bangs
    cv.rect(ox + 11, oy + 13 + bob, 10, 2, hair);
    cv.rect(ox + 10, oy + 15 + bob, 1, 5, hair);
    cv.rect(ox + 21, oy + 15 + bob, 1, 5, hair);
    // Eyes & rosy cheeks
    cv.rect(ox + 13, oy + 16 + bob, 2, 2, OUTLINE);
    cv.rect(ox + 17, oy + 16 + bob, 2, 2, OUTLINE);
    cv.put(ox + 13, oy + 16 + bob, rgb(255, 255, 255));
    cv.put(ox + 17, oy + 16 + bob, rgb(255, 255, 255));
    cv.rect(ox + 11, oy + 18 + bob, 2, 1, blush);
    cv.rect(ox + 19, oy + 18 + bob, 2, 1, blush);

    // Cozy cloak & cream baker apron
    cv.rect(ox + 10, oy + 20 + bob, 12, 7, cloak);
    cv.rect(ox + 13, oy + 21 + bob, 6, 6, apron);
    cv.rect(ox + 12, oy + 20 + bob, 8, 2, rgb(246, 178, 72)); // warm scarf

    // Little boots
    cv.rect(ox + 12, oy + 27 + foot_l, 3, 3, boot);
    cv.rect(ox + 17, oy + 27 + foot_r, 3, 3, boot);

    // Handheld glowing brass lantern on left side
    let lx = ox + 5;
    let ly = oy + 18 + bob + lantern_dy;
    cv.rect(lx + 1, ly - 1, 3, 1, rgb(84, 58, 40));
    cv.rect(lx + 2, ly, 1, 2, rgb(60, 48, 52));
    cv.rect(lx, ly + 2, 5, 5, rgb(244, 166, 48));
    cv.rect(lx + 1, ly + 3, 3, 3, rgb(255, 242, 178));
    // Arm holding lantern
    cv.rect(ox + 8, oy + 20 + bob, 3, 2, cloak);

    cv.outline_cell(ox as usize, oy as usize, 32, 32, OUTLINE);
}

fn paint_cat(cv: &mut Canvas, ox: i32, oy: i32, breathe: bool) {
    // Sleeping curled ginger tabby cat (32x32)
    let fur = rgb(232, 134, 56);
    let stripe = rgb(180, 82, 34);
    let cream = rgb(250, 232, 202);
    let dy = if breathe { -1 } else { 0 };
    cv.disc(16.0, 23.0, 7.2, ox, oy, 32, 32, fur);
    cv.disc(16.0, 22.0 + dy as f32, 6.2, ox, oy, 32, 32, fur);
    // Tail curled around
    cv.rect(ox + 21, oy + 25, 5, 2, fur);
    cv.put(ox + 25, oy + 25, cream);
    // Tabby stripes
    cv.rect(ox + 15, oy + 17 + dy, 2, 3, stripe);
    cv.rect(ox + 19, oy + 19 + dy, 2, 3, stripe);
    // Head + ears + sleepy closed eyes
    cv.disc(11.0, 22.0 + dy as f32, 4.2, ox, oy, 32, 32, fur);
    cv.rect(ox + 8, oy + 16 + dy, 2, 3, fur);
    cv.rect(ox + 12, oy + 16 + dy, 2, 3, fur);
    cv.put(ox + 9, oy + 17 + dy, rgb(244, 168, 162));
    cv.put(ox + 13, oy + 17 + dy, rgb(244, 168, 162));
    cv.rect(ox + 8, oy + 22 + dy, 2, 1, OUTLINE);
    cv.rect(ox + 11, oy + 22 + dy, 2, 1, OUTLINE);
    cv.rect(ox + 10, oy + 25, 4, 2, cream);
    cv.outline_cell(ox as usize, oy as usize, 32, 32, OUTLINE);
}

fn paint_fresh_sign(cv: &mut Canvas, ox: i32, oy: i32) {
    // Wooden hanging plaque with glowing loaf icon (32x16)
    cv.rect(ox + 2, oy + 2, 28, 12, rgb(76, 46, 28));
    cv.rect(ox + 3, oy + 3, 26, 10, rgb(172, 124, 68));
    cv.rect(ox + 4, oy + 4, 24, 8, rgb(52, 32, 22));
    // Glowing tiny oven loaf icon + warm dots suggesting fresh text lines
    cv.rect(ox + 6, oy + 6, 6, 4, rgb(242, 168, 66));
    cv.rect(ox + 7, oy + 5, 4, 1, rgb(255, 220, 122));
    cv.rect(ox + 14, oy + 6, 11, 2, rgb(246, 224, 180));
    cv.rect(ox + 14, oy + 9, 8, 2, rgb(212, 178, 122));
    cv.outline_cell(ox as usize, oy as usize, 32, 16, OUTLINE);
}

fn paint_chalk_bread(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.rect(ox + 2, oy + 2, 28, 12, rgb(64, 38, 24));
    cv.rect(ox + 4, oy + 4, 24, 8, rgb(32, 36, 44));
    cv.rect(ox + 8, oy + 6, 16, 4, rgb(240, 178, 76));
    cv.outline_cell(ox as usize, oy as usize, 32, 16, OUTLINE);
}

fn paint_maple(cv: &mut Canvas, ox: i32, oy: i32, golden: bool) {
    let trunk = rgb(72, 44, 34);
    let trunk_hi = rgb(98, 62, 46);
    cv.rect(ox + 20, oy + 28, 8, 18, trunk);
    cv.rect(ox + 21, oy + 28, 2, 17, trunk_hi);
    cv.rect(ox + 17, oy + 43, 14, 3, trunk);

    let (dark, mid, bright, spec) = if golden {
        (
            rgb(128, 54, 26),
            rgb(198, 102, 34),
            rgb(238, 162, 52),
            rgb(254, 212, 104),
        )
    } else {
        (
            rgb(98, 30, 32),
            rgb(168, 54, 34),
            rgb(224, 98, 38),
            rgb(248, 166, 62),
        )
    };
    let blobs = [
        (24.0, 18.0, 13.0, dark),
        (14.0, 22.0, 10.0, dark),
        (34.0, 22.0, 10.0, dark),
        (24.0, 15.0, 11.5, mid),
        (15.0, 19.0, 8.5, mid),
        (33.0, 19.0, 8.5, mid),
        (21.0, 12.0, 8.5, bright),
        (29.0, 14.0, 7.5, bright),
        (13.0, 17.0, 5.5, bright),
        (19.0, 9.0, 4.5, spec),
        (28.0, 11.0, 3.8, spec),
    ];
    for (cx, cy, r, c) in blobs {
        cv.disc(cx, cy, r, ox, oy, 48, 48, c);
    }
    // Crisp autumn pixel dither leaves
    for y in 4..32 {
        for x in 4..44 {
            let idx = ((oy + y) as usize * ATLAS_SIZE + (ox + x) as usize) * 4;
            if cv.pixels[idx + 3] > 0 && hash(x as u32, y as u32, ox as u32 + 5) & 7 == 0 {
                cv.put(ox + x, oy + y, if y < 18 { spec } else { dark });
            }
        }
    }
    cv.outline_cell(ox as usize, oy as usize, 48, 48, OUTLINE);
}

fn paint_bush(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.disc(16.0, 20.0, 10.5, ox, oy, 32, 32, rgb(48, 66, 40));
    cv.disc(11.0, 22.0, 7.5, ox, oy, 32, 32, rgb(64, 86, 48));
    cv.disc(21.0, 22.0, 7.5, ox, oy, 32, 32, rgb(48, 66, 40));
    cv.disc(15.0, 17.0, 7.2, ox, oy, 32, 32, rgb(88, 112, 58));
    cv.rect(ox + 10, oy + 16, 2, 2, rgb(224, 104, 42));
    cv.rect(ox + 19, oy + 18, 2, 2, rgb(246, 176, 62));
    cv.rect(ox + 14, oy + 22, 2, 1, rgb(188, 64, 38));
    cv.outline_cell(ox as usize, oy as usize, 32, 32, OUTLINE);
}

fn paint_leaf(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.rect(ox + 6, oy + 5, 4, 5, rgb(232, 112, 42));
    cv.rect(ox + 5, oy + 6, 6, 3, rgb(248, 166, 60));
    cv.put(ox + 7, oy + 10, rgb(142, 62, 30));
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_smoke(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.disc(8.0, 8.0, 5.0, ox, oy, 16, 16, rgba(224, 214, 206, 200));
    cv.disc(6.5, 6.5, 3.0, ox, oy, 16, 16, rgba(250, 244, 238, 225));
}

fn paint_spark(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.rect(ox + 7, oy + 3, 2, 10, rgb(255, 218, 112));
    cv.rect(ox + 3, oy + 7, 10, 2, rgb(255, 218, 112));
    cv.rect(ox + 6, oy + 6, 4, 4, rgb(255, 250, 224));
}

fn paint_heart(cv: &mut Canvas, ox: i32, oy: i32) {
    // Crisp white pixel speech bubble with pink heart inside!
    cv.rect(ox + 2, oy + 2, 12, 10, rgb(252, 244, 230));
    cv.rect(ox + 6, oy + 12, 3, 2, rgb(252, 244, 230));
    let pink = rgb(238, 86, 122);
    cv.rect(ox + 5, oy + 4, 2, 2, pink);
    cv.rect(ox + 9, oy + 4, 2, 2, pink);
    cv.rect(ox + 4, oy + 5, 8, 3, pink);
    cv.rect(ox + 5, oy + 8, 6, 1, pink);
    cv.rect(ox + 7, oy + 9, 2, 1, pink);
    cv.outline_cell(ox as usize, oy as usize, 16, 16, OUTLINE);
}

fn paint_crate(cv: &mut Canvas, ox: i32, oy: i32) {
    let wood = rgb(138, 88, 48);
    let hi = rgb(172, 118, 66);
    let lo = rgb(86, 52, 28);
    cv.rect(ox, oy, 16, 16, wood);
    cv.rect(ox, oy, 16, 2, hi);
    cv.rect(ox, oy + 14, 16, 2, lo);
    cv.rect(ox, oy, 2, 16, hi);
    cv.rect(ox + 14, oy, 2, 16, lo);
    cv.line(
        (ox + 2) as f32,
        (oy + 2) as f32,
        (ox + 13) as f32,
        (oy + 13) as f32,
        lo,
    );
}

fn paint_loaf_tray(cv: &mut Canvas, ox: i32, oy: i32) {
    cv.rect(ox, oy, 16, 16, rgb(126, 82, 48));
    for (lx, ly) in [(2, 3), (9, 3), (2, 9), (9, 9)] {
        cv.rect(ox + lx, oy + ly, 5, 4, rgb(228, 158, 64));
        cv.rect(ox + lx + 1, oy + ly, 3, 1, rgb(252, 214, 122));
    }
}

fn paint_crumb_sigil(cv: &mut Canvas, ox: i32, oy: i32) {
    // 64x64 luminous golden arcane constellation circle ("The Crumb")
    let cx = 32.0_f32;
    let cy = 32.0_f32;
    let gold_soft = rgba(232, 168, 66, 125);
    let gold = rgba(255, 206, 98, 220);
    let core = rgba(255, 248, 212, 255);

    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if (d - 29.0).abs() < 1.1 || (d - 23.0).abs() < 0.85 || (d - 12.5).abs() < 0.85 {
                cv.put(ox + x, oy + y, gold);
            } else if (d - 26.0).abs() < 1.4 && ((((dx.atan2(dy) + std::f32::consts::PI) * 12.0 / std::f32::consts::TAU) as i32) % 2 == 0) {
                cv.put(ox + x, oy + y, gold_soft);
            } else if d < 28.0 && (d - 18.0).abs() < 1.0 {
                cv.put(ox + x, oy + y, gold_soft);
            }
        }
    }
    // 8-pointed celestial star connecting the 12 skill families
    let pts: Vec<(f32, f32)> = (0..8)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            (cx + a.cos() * 23.0, cy + a.sin() * 23.0)
        })
        .collect();
    for i in 0..8 {
        let (x0, y0) = pts[i];
        let (x1, y1) = pts[(i + 3) % 8];
        cv.line(ox as f32 + x0, oy as f32 + y0, ox as f32 + x1, oy as f32 + y1, gold);
    }
    // 12 family nodes on the outer ring
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let nx = cx + a.cos() * 26.0;
        let ny = cy + a.sin() * 26.0;
        cv.disc(nx, ny, 2.0, ox, oy, 64, 64, core);
    }
    // Center bright star spark
    cv.rect(ox + 30, oy + 26, 4, 12, gold);
    cv.rect(ox + 26, oy + 30, 12, 4, gold);
    cv.disc(cx, cy, 3.2, ox, oy, 64, 64, core);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_has_expected_size_and_opaque_tiles() {
        let px = build_atlas();
        assert_eq!(px.len(), ATLAS_SIZE * ATLAS_SIZE * 4);
        // Cobble tile (0,0) must be opaque
        assert_eq!(px[3], 255);
        // Crumb sigil center (192+32, 32) must be bright core
        let i = (32 * ATLAS_SIZE + 224) * 4;
        assert!(px[i] > 230 && px[i + 3] == 255);
    }
}
