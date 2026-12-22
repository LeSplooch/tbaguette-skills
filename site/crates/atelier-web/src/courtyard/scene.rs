//! Deterministic 3D isometric courtyard geometry, collision, landmarks, dynamic point lights,
//! particles, and orthographic screen-to-ground picking — pure Rust with zero browser calls so
//! unit tests run natively on the host.

use super::atlas::*;

/// One textured quad vertex: `pos(3), uv(2), tint(3), flags(2)` = 10 floats.
/// - `flags.x`: emissive boost (`0.0` normal lit surface, `1.0` self-lit glowing surface).
/// - `flags.y`: puddle mask (`0.0` normal, `1.0` blends planar mirror reflection pass).
pub const FLOATS_PER_VERTEX: usize = 10;

pub const CAMERA_RIGHT: [f32; 3] = [0.707_106_77, 0.0, -0.707_106_77];
/// Classic SNES 2:1 dimetric pitch (~29.5 deg elevation, look from +X +Y +Z toward origin).
pub const CAMERA_SIN_P: f32 = 0.50;
pub const CAMERA_COS_P: f32 = 0.866_025_4;

/// Half-bounds of the walkable courtyard flagstones.
pub const WALK_MIN_X: f32 = -4.2;
pub const WALK_MAX_X: f32 = 4.6;
pub const WALK_MIN_Z: f32 = -4.2;
pub const WALK_MAX_Z: f32 = 4.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landmark {
    Cat,
    Oven,
    Sigil,
    Bookshelf,
    Door,
}

#[derive(Clone, Copy, Debug)]
struct Obstacle {
    min_x: f32,
    max_x: f32,
    min_z: f32,
    max_z: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub phase: f32,
    pub size: f32,
    pub kind: u8, // 0 = maple leaf, 1 = smoke puff, 2 = lantern spark
}

pub struct WorldState {
    pub time: f32,
    pub baker_x: f32,
    pub baker_z: f32,
    pub facing_right: bool,
    pub walking: bool,
    pub walk_phase: f32,
    pub target: Option<(f32, f32)>,
    pub target_landmark: Option<Landmark>,
    pub heart_timer: f32,
    pub sigil_pulse: f32,
    pub oven_flare: f32,
    pub day_blend: f32,
    pub day_target: f32,
    pub particles: Vec<Particle>,
    pub keys: [bool; 4], // up, down, left, right
    pub near_landmark: Option<Landmark>,
}

const OBSTACLES: &[Obstacle] = &[
    // Cottage footprint
    Obstacle { min_x: -4.2, max_x: 5.8, min_z: -6.5, max_z: -3.95 },
    // Left wall + oven + bookshelves
    Obstacle { min_x: -6.5, max_x: -4.05, min_z: -5.5, max_z: 4.5 },
    // Bench outside cottage
    Obstacle { min_x: -1.8, max_x: 0.1, min_z: -4.0, max_z: -3.2 },
    // Bread barrel near oven
    Obstacle { min_x: -4.1, max_x: -3.0, min_z: 1.5, max_z: 2.6 },
];

pub const LANDMARK_POS: &[(Landmark, f32, f32, f32)] = &[
    (Landmark::Cat, 1.85, 0.55, 1.1),
    (Landmark::Oven, -3.5, -0.5, 1.6),
    (Landmark::Sigil, -0.35, -0.45, 1.65),
    (Landmark::Bookshelf, -3.5, -2.55, 1.5),
    (Landmark::Door, 0.75, -3.5, 1.45),
];

impl WorldState {
    pub fn new(start_day: bool) -> Self {
        let mut particles = Vec::with_capacity(64);
        // 34 drifting autumn maple leaves
        for i in 0..34u32 {
            let fx = ((i * 73) % 100) as f32 / 100.0;
            let fy = ((i * 41) % 100) as f32 / 100.0;
            let fz = ((i * 29) % 100) as f32 / 100.0;
            particles.push(Particle {
                x: -6.5 + fx * 13.5,
                y: 0.5 + fy * 6.5,
                z: -6.0 + fz * 12.5,
                vx: 0.35 + (i % 3) as f32 * 0.12,
                vy: -0.42 - (i % 4) as f32 * 0.08,
                vz: 0.28 + (i % 5) as f32 * 0.07,
                phase: i as f32 * 0.71,
                size: 0.24 + (i % 2) as f32 * 0.08,
                kind: 0,
            });
        }
        // 10 chimney / oven smoke puffs
        for i in 0..10u32 {
            particles.push(Particle {
                x: -4.4,
                y: 2.8 + (i as f32) * 0.45,
                z: -0.6,
                vx: 0.18,
                vy: 0.55,
                vz: 0.08,
                phase: i as f32 * 1.13,
                size: 0.34 + (i as f32) * 0.035,
                kind: 1,
            });
        }
        // 18 warm golden lantern ember motes
        for i in 0..18u32 {
            let fx = ((i * 53) % 100) as f32 / 100.0;
            let fz = ((i * 37) % 100) as f32 / 100.0;
            particles.push(Particle {
                x: -3.2 + fx * 6.4,
                y: 0.3 + ((i * 19) % 100) as f32 / 35.0,
                z: -3.4 + fz * 6.2,
                vx: 0.0,
                vy: 0.2 + (i % 3) as f32 * 0.08,
                vz: 0.0,
                phase: i as f32 * 0.9,
                size: 0.19,
                kind: 2,
            });
        }
        let d = if start_day { 1.0 } else { 0.0 };
        Self {
            time: 0.0,
            baker_x: 0.95,
            baker_z: 0.35,
            facing_right: false,
            walking: false,
            walk_phase: 0.0,
            target: None,
            target_landmark: None,
            heart_timer: 0.0,
            sigil_pulse: 0.0,
            oven_flare: 0.0,
            day_blend: d,
            day_target: d,
            particles,
            keys: [false; 4],
            near_landmark: nearest_landmark(0.95, 0.35),
        }
    }

    pub fn set_walk_target(&mut self, x: f32, z: f32) {
        let cx = x.clamp(WALK_MIN_X, WALK_MAX_X);
        let cz = z.clamp(WALK_MIN_Z, WALK_MAX_Z);
        let lm = nearest_landmark(x, z);
        self.target = Some((cx, cz));
        self.target_landmark = lm;
    }

    /// Returns a triggered landmark when arriving at a click target.
    pub fn step(&mut self, dt: f32) -> Option<Landmark> {
        let dt = dt.clamp(0.0, 0.08);
        self.time += dt;
        self.heart_timer = (self.heart_timer - dt).max(0.0);
        self.sigil_pulse = (self.sigil_pulse - dt * 1.4).max(0.0);
        self.oven_flare = (self.oven_flare - dt * 1.8).max(0.0);
        self.day_blend += (self.day_target - self.day_blend) * (dt * 4.5).min(1.0);

        let mut arrived = None;

        // Keyboard direction in isometric screen space mapped back to world X/Z.
        let mut kx = 0.0_f32;
        let mut kz = 0.0_f32;
        if self.keys[0] { kx -= 1.0; kz -= 1.0; } // W / Up -> screen up (-x, -z)
        if self.keys[1] { kx += 1.0; kz += 1.0; } // S / Down -> screen down (+x, +z)
        if self.keys[2] { kx -= 1.0; kz += 1.0; } // A / Left -> screen left (-x, +z)
        if self.keys[3] { kx += 1.0; kz -= 1.0; } // D / Right -> screen right (+x, -z)

        let speed = 2.65;
        if kx != 0.0 || kz != 0.0 {
            self.target = None;
            self.target_landmark = None;
            let len = (kx * kx + kz * kz).sqrt();
            let dx = kx / len * speed * dt;
            let dz = kz / len * speed * dt;
            self.move_baker(dx, dz);
            self.facing_right = (dx - dz) > 0.0;
            self.walking = true;
        } else if let Some((tx, tz)) = self.target {
            let rx = tx - self.baker_x;
            let rz = tz - self.baker_z;
            let dist = (rx * rx + rz * rz).sqrt();
            if dist < 0.22 {
                self.target = None;
                self.walking = false;
                arrived = self.target_landmark.take();
            } else {
                let step = (speed * dt).min(dist);
                let prev = (self.baker_x, self.baker_z);
                self.move_baker(rx / dist * step, rz / dist * step);
                let moved = ((self.baker_x - prev.0).powi(2) + (self.baker_z - prev.1).powi(2)).sqrt();
                if moved < 0.004 * dt * 60.0 && dist < 1.8 {
                    self.target = None;
                    self.walking = false;
                    arrived = self.target_landmark.take();
                } else {
                    self.facing_right = (rx - rz) > 0.0;
                    self.walking = true;
                }
            }
        } else {
            self.walking = false;
        }

        if self.walking {
            self.walk_phase += dt * 7.5;
        }
        self.near_landmark = nearest_landmark(self.baker_x, self.baker_z);

        // Animate drifting leaves, smoke puffs, and golden firefly embers.
        for p in &mut self.particles {
            match p.kind {
                0 => {
                    p.x += (p.vx + (self.time * 1.4 + p.phase).sin() * 0.25) * dt;
                    p.z += (p.vz + (self.time * 1.1 + p.phase).cos() * 0.22) * dt;
                    p.y += p.vy * dt;
                    if p.y < 0.12 {
                        p.y = 6.2;
                        p.x = -6.0 + ((p.phase * 17.3).sin() * 0.5 + 0.5) * 11.5;
                        p.z = -5.5 + ((p.phase * 9.7).cos() * 0.5 + 0.5) * 10.5;
                    }
                }
                1 => {
                    p.y += p.vy * dt;
                    p.x += (p.vx + (self.time * 1.3 + p.phase).sin() * 0.12) * dt;
                    p.z += p.vz * dt;
                    p.size = 0.24 + (p.y - 2.6).max(0.0) * 0.075;
                    if p.y > 7.2 {
                        p.y = 2.7;
                        p.x = -4.45;
                        p.z = -0.6;
                        p.size = 0.22;
                    }
                }
                _ => {
                    p.y += p.vy * dt;
                    p.x += (self.time * 0.9 + p.phase).sin() * 0.12 * dt;
                    p.z += (self.time * 0.8 + p.phase).cos() * 0.12 * dt;
                    if p.y > 3.6 {
                        p.y = 0.25;
                    }
                }
            }
        }

        if let Some(lm) = arrived {
            self.trigger_landmark(lm);
        }
        arrived
    }

    pub fn trigger_landmark(&mut self, lm: Landmark) {
        match lm {
            Landmark::Cat => self.heart_timer = 2.6,
            Landmark::Oven => self.oven_flare = 1.6,
            Landmark::Sigil => self.sigil_pulse = 1.5,
            Landmark::Bookshelf | Landmark::Door => {}
        }
    }

    fn move_baker(&mut self, dx: f32, dz: f32) {
        let nx = (self.baker_x + dx).clamp(WALK_MIN_X, WALK_MAX_X);
        if !collides(nx, self.baker_z) {
            self.baker_x = nx;
        }
        let nz = (self.baker_z + dz).clamp(WALK_MIN_Z, WALK_MAX_Z);
        if !collides(self.baker_x, nz) {
            self.baker_z = nz;
        }
    }

    /// 5 warm dynamic point lights `[x, y, z, intensity]` for the HD-2D shader.
    pub fn lights(&self) -> [[f32; 4]; 5] {
        let flick = 1.0 + (self.time * 9.5).sin() * 0.06 + (self.time * 15.1).cos() * 0.03;
        [
            // 0: Outdoor stone hearth oven (blazes warmer on interaction)
            [-3.85, 1.05, -0.55, (0.95 + self.oven_flare * 0.55) * flick],
            // 1: Baker-mage handheld lantern
            [self.baker_x - 0.18, 0.82, self.baker_z + 0.18, 0.72 * flick],
            // 2: Left cottage hanging lantern
            [-1.35, 1.95, -3.45, 0.55 * (1.0 + (self.time * 6.2).sin() * 0.03)],
            // 3: Right cottage hanging lantern
            [2.65, 1.95, -3.45, 0.55 * (1.0 + (self.time * 5.7 + 1.1).sin() * 0.03)],
            // 4: Center Crumb amber magic floor sigil
            [-0.35, 0.45, -0.45, 0.78 + self.sigil_pulse * 0.65],
        ]
    }
}

pub fn collides(x: f32, z: f32) -> bool {
    let r = 0.25;
    OBSTACLES.iter().any(|o| {
        x + r > o.min_x && x - r < o.max_x && z + r > o.min_z && z - r < o.max_z
    })
}

pub fn nearest_landmark(x: f32, z: f32) -> Option<Landmark> {
    LANDMARK_POS
        .iter()
        .filter_map(|(lm, lx, lz, radius)| {
            let d = ((x - lx).powi(2) + (z - lz).powi(2)).sqrt();
            (d <= *radius).then_some((*lm, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(lm, _)| lm)
}

/// Converts normalized viewport coordinates `nx, ny` in `[-1, 1]` (`ny` up) to ground `(x, z)`.
pub fn pick_ground(nx: f32, ny: f32, half_w: f32, half_h: f32, focus: [f32; 3]) -> (f32, f32) {
    let sx = nx * half_w;
    let sy = ny * half_h;
    // Camera axes: R = (s, 0, -s), U = (-sin_p * s, cos_p, -sin_p * s), with s = 1/sqrt(2)
    // On plane y = 0:
    //   sx = (dx - dz) * s
    //   sy = -(dx + dz) * s * sin_p - focus_y * cos_p
    let s = 0.707_106_77_f32;
    let diff = sx / s;
    let sum = -(sy + focus[1] * CAMERA_COS_P) / (s * CAMERA_SIN_P);
    let x = focus[0] + 0.5 * (sum + diff);
    let z = focus[2] + 0.5 * (sum - diff);
    (x, z)
}

/// Camera focus point shifts the courtyard UP and slightly right so the cottage, hearth oven,
/// Crumb sigil, baker-mage, and sleeping cat stand completely clear above the bottom command bar
/// and left of the Grimoire panel on desktop 16:9.
pub fn camera_focus(aspect: f32) -> ([f32; 3], f32, f32) {
    let half_h = 6.05_f32;
    let half_w = half_h * aspect.max(0.75);
    let shift_y = if aspect > 1.25 { 0.45 } else { 1.15 };
    let shift_x = if aspect > 1.25 { 1.05 } else { 0.0 };
    ([0.15 + shift_x, shift_y, -0.55 - shift_x], half_w, half_h)
}

/// Builds the full scene vertex buffer (`opaque` geometry first, then translucent/billboards).
/// When `mirror_pass` is true, geometry is reflected vertically across `y = 0` and ground is skipped.
pub fn build_geometry(state: &WorldState, mirror_pass: bool, out: &mut Vec<f32>) {
    out.clear();
    let y_sign = if mirror_pass { -1.0 } else { 1.0 };

    if !mirror_pass {
        emit_ground(state, out);
    }

    // Back-right half-timbered Atelier Cottage (z in -6.5..-4.0, x in -2.6..5.2)
    emit_cottage(state, y_sign, out);

    // Back-left mossy stone courtyard wall, Brick Hearth Oven, Bookshelves & Picket Fence
    emit_courtyard_wall(state, y_sign, out);

    // Trees, bushes, props, characters, flames & dynamic particles (camera-facing billboards)
    emit_billboards(state, y_sign, mirror_pass, out);
}

#[allow(clippy::too_many_arguments)]
fn push_vert(
    out: &mut Vec<f32>,
    p: [f32; 3],
    u: f32,
    v: f32,
    tint: [f32; 3],
    emissive: f32,
    puddle: f32,
) {
    out.extend_from_slice(&[p[0], p[1], p[2], u, v, tint[0], tint[1], tint[2], emissive, puddle]);
}

#[allow(clippy::too_many_arguments)]
fn quad(
    out: &mut Vec<f32>,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    p3: [f32; 3],
    uv: UvRect,
    tint: [f32; 3],
    emissive: f32,
    puddle: f32,
) {
    push_vert(out, p0, uv.u0, uv.v1, tint, emissive, puddle);
    push_vert(out, p1, uv.u1, uv.v1, tint, emissive, puddle);
    push_vert(out, p2, uv.u1, uv.v0, tint, emissive, puddle);
    push_vert(out, p0, uv.u0, uv.v1, tint, emissive, puddle);
    push_vert(out, p2, uv.u1, uv.v0, tint, emissive, puddle);
    push_vert(out, p3, uv.u0, uv.v0, tint, emissive, puddle);
}

#[allow(clippy::too_many_arguments)]
fn box_faces(
    out: &mut Vec<f32>,
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    y_sign: f32,
    uv_top: UvRect,
    uv_front: UvRect,
    uv_side: UvRect,
    emissive: f32,
) {
    let ya = y0 * y_sign;
    let yb = y1 * y_sign;
    // Top face (brightest)
    quad(
        out,
        [x0, yb, z1],
        [x1, yb, z1],
        [x1, yb, z0],
        [x0, yb, z0],
        uv_top,
        [1.06, 1.03, 1.0],
        emissive * 0.4,
        0.0,
    );
    // Front (+Z) face facing courtyard
    quad(
        out,
        [x0, ya, z1],
        [x1, ya, z1],
        [x1, yb, z1],
        [x0, yb, z1],
        uv_front,
        [0.95, 0.91, 0.89],
        emissive,
        0.0,
    );
    // Right (+X) face facing camera right
    quad(
        out,
        [x1, ya, z1],
        [x1, ya, z0],
        [x1, yb, z0],
        [x1, yb, z1],
        uv_side,
        [0.78, 0.75, 0.78],
        emissive,
        0.0,
    );
}

/// Camera-facing upright billboard anchored at bottom-center `(cx, base_y, cz)`.
#[allow(clippy::too_many_arguments)]
fn billboard(
    out: &mut Vec<f32>,
    cx: f32,
    base_y: f32,
    cz: f32,
    w: f32,
    h: f32,
    uv: UvRect,
    flip_x: bool,
    y_sign: f32,
    tint: [f32; 3],
    emissive: f32,
) {
    let hw = w * 0.5;
    let rx = CAMERA_RIGHT[0] * hw;
    let rz = CAMERA_RIGHT[2] * hw;
    let (u0, u1) = if flip_x { (uv.u1, uv.u0) } else { (uv.u0, uv.u1) };
    let y0 = base_y * y_sign;
    let y1 = (base_y + h) * y_sign;
    let p0 = [cx - rx, y0, cz - rz];
    let p1 = [cx + rx, y0, cz + rz];
    let p2 = [cx + rx, y1, cz + rz];
    let p3 = [cx - rx, y1, cz - rz];
    push_vert(out, p0, u0, uv.v1, tint, emissive, 0.0);
    push_vert(out, p1, u1, uv.v1, tint, emissive, 0.0);
    push_vert(out, p2, u1, uv.v0, tint, emissive, 0.0);
    push_vert(out, p0, u0, uv.v1, tint, emissive, 0.0);
    push_vert(out, p2, u1, uv.v0, tint, emissive, 0.0);
    push_vert(out, p3, u0, uv.v0, tint, emissive, 0.0);
}

fn is_puddle_tile(x: i32, z: i32) -> bool {
    matches!(
        (x, z),
        (1, -3) | (2, -3) | (2, -2) | (3, -2) | (3, -1) | (2, 1) | (1, 2) | (2, 2) | (-2, 2) | (-1, 3) | (0, 3) | (-3, 0)
    )
}

fn emit_ground(state: &WorldState, out: &mut Vec<f32>) {
    for z in -8..=8 {
        for x in -8..=8 {
            let fx = x as f32;
            let fz = z as f32;
            let grass = x <= -6 || z <= -7 || x >= 7 || z >= 7;
            let puddle = !grass && is_puddle_tile(x, z);
            let uv = if grass {
                UV_GRASS
            } else if puddle {
                UV_PUDDLE
            } else if ((x * 7 + z * 13) & 3) == 0 {
                UV_COBBLE_LEAF
            } else {
                UV_COBBLE
            };
            let tint = if grass {
                [0.85, 0.88, 0.78]
            } else {
                [0.95, 0.92, 0.96]
            };
            quad(
                out,
                [fx, 0.0, fz + 1.0],
                [fx + 1.0, 0.0, fz + 1.0],
                [fx + 1.0, 0.0, fz],
                [fx, 0.0, fz],
                uv,
                tint,
                0.0,
                if puddle { 1.0 } else { 0.0 },
            );
        }
    }

    // Center Illuminated Amber Floor Sigil ("The Crumb")
    let pulse = 0.85 + (state.time * 2.4).sin() * 0.12 + state.sigil_pulse * 0.9;
    let sx = -0.35;
    let sz = -0.45;
    let r = 2.05;
    quad(
        out,
        [sx - r, 0.02, sz + r],
        [sx + r, 0.02, sz + r],
        [sx + r, 0.02, sz - r],
        [sx - r, 0.02, sz - r],
        UV_CRUMB_SIGIL,
        [1.0 * pulse.min(1.5), 0.9 * pulse.min(1.4), 0.65],
        0.95,
        0.0,
    );
}

fn emit_cottage(state: &WorldState, y_sign: f32, out: &mut Vec<f32>) {
    // Main stucco ground-floor body
    box_faces(out, -2.5, 0.0, -6.4, 5.2, 2.75, -4.0, y_sign, UV_STONE_CAP, UV_STUCCO, UV_STUCCO_BRACE, 0.0);
    // Stone plinth foundation trim
    box_faces(out, -2.55, 0.0, -6.45, 5.25, 0.42, -3.95, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);
    // Upper half-timber overhang gable
    box_faces(out, -2.6, 2.65, -6.45, 5.3, 3.85, -3.92, y_sign, UV_ROOF, UV_STUCCO_BRACE, UV_STUCCO_BRACE, 0.0);

    // Arched mahogany front door at x=0.3..1.4
    quad(
        out,
        [0.2, 0.0, -3.92],
        [1.45, 0.0, -3.92],
        [1.45, 1.95 * y_sign, -3.92],
        [0.2, 1.95 * y_sign, -3.92],
        UV_DOOR,
        [1.0, 0.96, 0.92],
        0.0,
        0.0,
    );

    // 3 glowing leaded-glass amber windows on front facade (+Z)
    let win_glow = 0.88 + (state.time * 1.9).sin() * 0.05;
    for wx in [-1.85, 2.1, 3.65] {
        quad(
            out,
            [wx, 0.85 * y_sign, -3.91],
            [wx + 1.05, 0.85 * y_sign, -3.91],
            [wx + 1.05, 2.15 * y_sign, -3.91],
            [wx, 2.15 * y_sign, -3.91],
            UV_WINDOW,
            [1.15 * win_glow, 1.02 * win_glow, 0.85],
            0.92,
            0.0,
        );
    }

    // Upper glowing dormer window peeking out of the slate roof
    quad(
        out,
        [0.5, 3.35 * y_sign, -3.86],
        [1.55, 3.35 * y_sign, -3.86],
        [1.55, 4.45 * y_sign, -3.86],
        [0.5, 4.45 * y_sign, -3.86],
        UV_WINDOW_DORMER,
        [1.12 * win_glow, 1.0 * win_glow, 0.84],
        0.88,
        0.0,
    );

    // Stepped pitched slate-shingle roof (gives unmistakable isometric pixel silhouette)
    box_faces(out, -2.85, 3.65, -6.65, 5.55, 4.25, -3.65, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -2.75, 4.2, -6.45, 5.45, 4.78, -4.05, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -2.65, 4.72, -6.2, 5.35, 5.25, -4.5, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -2.55, 5.2, -5.9, 5.25, 5.65, -4.95, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);

    // Stone chimney on upper-left roof ridge
    box_faces(out, -2.15, 4.8, -5.85, -1.25, 6.45, -4.95, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);

    // Cozy timber bench outside left cottage wall + wooden stool on right
    box_faces(out, -1.65, 0.0, -3.82, -0.25, 0.42, -3.32, y_sign, UV_WOOD_PLANK, UV_WOOD_PLANK, UV_WOOD_PLANK, 0.0);
    box_faces(out, 2.75, 0.0, -3.65, 4.45, 0.72, -2.95, y_sign, UV_LOAF_TRAY, UV_WOOD_PLANK, UV_WOOD_PLANK, 0.0);
}

fn emit_courtyard_wall(state: &WorldState, y_sign: f32, out: &mut Vec<f32>) {
    // Low mossy stone wall running along back-left edge (x = -5.5..-4.7)
    box_faces(out, -5.55, 0.0, -5.5, -4.7, 2.15, 3.6, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);

    // Tall outdoor Stone Brick Hearth Oven ("Fresh from the oven") at z = -1.1..0.2
    let fire_glow = 0.92 + state.oven_flare * 0.55 + (state.time * 10.2).sin() * 0.08;
    box_faces(out, -5.3, 0.0, -1.35, -4.05, 1.95, 0.15, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_OVEN_STONE, 0.0);
    // Glowing hearth face on +X side
    quad(
        out,
        [-4.03, 0.0, 0.15],
        [-4.03, 0.0, -1.35],
        [-4.03, 1.92 * y_sign, -1.35],
        [-4.03, 1.92 * y_sign, 0.15],
        UV_OVEN_STONE,
        [1.15 * fire_glow, 1.0 * fire_glow, 0.88],
        0.55,
        0.0,
    );
    // Tapered brick oven chimney
    box_faces(out, -5.05, 1.92, -1.0, -4.35, 3.15, -0.25, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);

    // Two tall outdoor Grimoire Bookshelves (Skill tomes + glowing potion rack!)
    box_faces(out, -4.85, 0.0, -3.55, -4.12, 2.25, -2.0, y_sign, UV_WOOD_PLANK, UV_BOOKSHELF, UV_POTION_SHELF, 0.18);
    box_faces(out, -4.85, 0.0, 0.75, -4.12, 2.05, 2.05, y_sign, UV_WOOD_PLANK, UV_BOOKSHELF, UV_BOOKSHELF, 0.12);

    // Rustic wooden bread crate & baguette storage
    box_faces(out, -4.0, 0.0, -3.9, -3.2, 0.75, -3.15, y_sign, UV_LOAF_TRAY, UV_CRATE, UV_CRATE, 0.0);

    // Rustic wooden picket fence extending toward bottom-left
    quad(
        out,
        [-4.55, 0.0, 3.55],
        [-4.55, 0.0, 5.1],
        [-4.55, 1.05 * y_sign, 5.1],
        [-4.55, 1.05 * y_sign, 3.55],
        UV_FENCE,
        [1.0, 0.95, 0.9],
        0.0,
        0.0,
    );
}

fn emit_billboards(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    // 1. Lush autumn maple trees framing the courtyard edges cleanly (leaving plaza unobstructed)
    let trees = [
        (-5.6, -4.2, 4.4, 4.4, UV_MAPLE_A),
        (-3.6, -7.2, 4.6, 4.6, UV_MAPLE_B),
        (6.0, -5.2, 4.5, 4.5, UV_MAPLE_A),
        (-6.3, 1.8, 3.6, 3.6, UV_MAPLE_B),
        (6.0, -2.4, 3.8, 3.8, UV_MAPLE_A),
    ];
    for (tx, tz, w, h, uv) in trees {
        billboard(out, tx, 0.0, tz, w, h, uv, false, y_sign, [0.98, 0.94, 0.90], 0.0);
    }

    // 2. Cozy autumn bushes, pumpkins, flour sacks, baguette barrel & chalkboard easel
    billboard(out, -4.4, 0.0, 3.3, 1.2, 1.2, UV_BUSH, false, y_sign, [1.0, 0.95, 0.92], 0.0);
    billboard(out, 5.1, 0.0, -2.5, 1.35, 1.35, UV_BUSH, true, y_sign, [1.0, 0.95, 0.92], 0.0);
    billboard(out, 2.25, 0.0, -3.55, 0.78, 0.78, UV_PUMPKIN, false, y_sign, [1.05, 0.98, 0.9], 0.08);
    billboard(out, 2.75, 0.0, -3.28, 0.56, 0.56, UV_PUMPKIN, true, y_sign, [1.05, 0.98, 0.9], 0.08);
    billboard(out, 1.72, 0.0, -3.45, 0.8, 0.8, UV_FLOUR_SACK, false, y_sign, [1.0, 0.96, 0.92], 0.0);
    billboard(out, -3.45, 0.0, 2.05, 1.15, 1.15, UV_BREAD_BARREL, false, y_sign, [1.0, 0.95, 0.9], 0.0);
    billboard(out, -3.65, 0.0, 0.8, 1.0, 1.0, UV_EASEL, false, y_sign, [1.0, 0.96, 0.92], 0.0);

    // 3. Hanging wrought-iron lanterns outside cottage
    let l_sway = (state.time * 2.1).sin() * 0.03;
    for lx in [-1.25, 2.55] {
        billboard(out, lx + l_sway, 1.85, -3.58, 0.68, 0.72, UV_LANTERN, false, y_sign, [1.2, 1.08, 0.9], 1.0);
    }

    // 4. Flickering oven flame + floating "Fresh from the oven" wooden plaque
    let flame_uv = if ((state.time * 6.0) as u32) % 2 == 0 {
        UV_FLAME_A
    } else {
        UV_FLAME_B
    };
    let f_scale = 0.85 + state.oven_flare * 0.45;
    billboard(out, -3.9, 0.35, -0.58, 0.78 * f_scale, 0.78 * f_scale, flame_uv, false, y_sign, [1.3, 1.1, 0.85], 1.0);
    if !mirror_pass {
        let bob = (state.time * 2.2).sin() * 0.04;
        billboard(out, -3.9, 2.05 + bob, -0.55, 1.48, 0.74, UV_FRESH_SIGN, false, y_sign, [1.1, 1.04, 0.95], 0.42);
    }

    // 5. Sleeping ginger tabby cat (gently breathing!)
    let cat_uv = if ((state.time * 1.4) as u32) % 2 == 0 {
        UV_CAT_A
    } else {
        UV_CAT_B
    };
    billboard(out, 1.85, 0.0, 0.55, 1.05, 1.05, cat_uv, false, y_sign, [1.02, 0.97, 0.92], 0.0);
    if !mirror_pass && state.heart_timer > 0.0 {
        let hy = 0.9 + (2.6 - state.heart_timer) * 0.25;
        billboard(out, 1.85, hy, 0.55, 0.62, 0.62, UV_HEART, false, y_sign, [1.2, 1.05, 1.1], 0.85);
    }

    // 6. Walkable kawaii chibi baker-mage carrying glowing lantern
    let baker_uv = if state.walking {
        if ((state.walk_phase) as u32) % 2 == 0 {
            UV_BAKER_WALK_A
        } else {
            UV_BAKER_WALK_B
        }
    } else {
        UV_BAKER_IDLE
    };
    let hop = if state.walking {
        state.walk_phase.sin().abs() * 0.1
    } else {
        (state.time * 2.8).sin() * 0.025
    };
    billboard(
        out,
        state.baker_x,
        hop,
        state.baker_z,
        1.55,
        1.55,
        baker_uv,
        state.facing_right,
        y_sign,
        [1.04, 0.99, 0.94],
        0.14,
    );

    // 7. Ambient particles (leaves, smoke, warm lantern sparkles)
    if !mirror_pass {
        for p in &state.particles {
            match p.kind {
                0 => billboard(out, p.x, p.y, p.z, p.size, p.size, UV_LEAF, p.phase.sin() > 0.0, 1.0, [1.0, 0.92, 0.84], 0.08),
                1 => billboard(out, p.x, p.y, p.z, p.size, p.size, UV_SMOKE, false, 1.0, [0.92, 0.88, 0.94], 0.05),
                _ => {
                    let tw = 0.7 + (state.time * 4.2 + p.phase).sin() * 0.3;
                    billboard(out, p.x, p.y, p.z, p.size * tw, p.size * tw, UV_SPARK, false, 1.0, [1.3, 1.15, 0.85], 1.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_picking_round_trips_center_and_offsets() {
        let (focus, hw, hh) = camera_focus(1.6);
        let (wx, wz) = pick_ground(0.0, 0.0, hw, hh, focus);
        // Screen center lies in front of focus on y = 0.
        assert!(wx.is_finite() && wz.is_finite());
        let (lx, lz) = pick_ground(-0.5, 0.0, hw, hh, focus);
        let (rx, rz) = pick_ground(0.5, 0.0, hw, hh, focus);
        assert!(lx < rx && lz > rz, "left screen shifts -x/+z");
    }

    #[test]
    fn baker_cannot_walk_into_cottage_or_wall() {
        let mut s = WorldState::new(false);
        assert!(!collides(s.baker_x, s.baker_z));
        s.keys = [true, false, false, false];
        for _ in 0..200 {
            s.step(0.05);
            assert!(!collides(s.baker_x, s.baker_z));
            assert!(s.baker_x >= WALK_MIN_X && s.baker_x <= WALK_MAX_X);
            assert!(s.baker_z >= WALK_MIN_Z && s.baker_z <= WALK_MAX_Z);
        }
    }

    #[test]
    fn clicking_cat_triggers_heart_timer() {
        let mut s = WorldState::new(false);
        s.set_walk_target(1.85, 0.55);
        assert_eq!(s.target_landmark, Some(Landmark::Cat));
        let mut hit = None;
        for _ in 0..100 {
            if let Some(lm) = s.step(0.05) {
                hit = Some(lm);
                break;
            }
        }
        assert_eq!(hit, Some(Landmark::Cat));
        assert!(s.heart_timer > 0.0);
    }
}
