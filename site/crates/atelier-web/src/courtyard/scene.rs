//! Multi-zone 3D isometric HD-2D scene builder, follow camera, fade warps, particles,
//! dynamic colored point lights, and exact orthographic pick/project transforms —
//! pure Rust with zero browser calls so all geometry and camera invariants run natively on host.

use super::atlas::*;
use super::world::{
    District, FAMILY_COLORS, Interactable, MOD_COLORS, MapId, Spot, WARP_COURTYARD,
    WARP_DOOR_OUT, WARP_LIBRARY, WarpTarget, bounds_for, collides_on, mod_pos, nearest_spot,
    shelf_pos,
};

/// One textured quad vertex: `pos(3), uv(2), tint(3), flags(2)` = 10 floats.
/// - `flags.x`: emissive boost (`0.0` normal lit surface, `1.0` self-lit glowing surface).
/// - `flags.y`: puddle/sheen mask (`0.0` normal, `1.0` blends planar mirror reflection pass).
pub const FLOATS_PER_VERTEX: usize = 10;

pub const CAMERA_RIGHT: [f32; 3] = [0.707_106_77, 0.0, -0.707_106_77];
/// Classic SNES 2:1 dimetric pitch (~29.5 deg elevation, look from +X +Y +Z toward origin).
pub const CAMERA_SIN_P: f32 = 0.50;
pub const CAMERA_COS_P: f32 = 0.866_025_4;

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
    pub kind: u8, // 0 = maple leaf, 1 = smoke puff, 2 = lantern spark, 3 = warp burst star
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadePhase {
    None,
    Out,
    In,
}

pub struct WorldState {
    pub time: f32,
    pub map: MapId,
    pub district: District,
    pub baker_x: f32,
    pub baker_z: f32,
    pub cam_x: f32,
    pub cam_z: f32,
    pub facing_right: bool,
    pub walking: bool,
    pub walk_phase: f32,
    pub target: Option<(f32, f32)>,
    pub target_spot: Option<Spot>,
    pub heart_timer: f32,
    pub sigil_pulse: f32,
    pub oven_flare: f32,
    pub day_blend: f32,
    pub day_target: f32,
    pub fade: f32,
    pub fade_phase: FadePhase,
    pub pending_warp: Option<WarpTarget>,
    pub exit_cooldown: f32,
    pub particles: Vec<Particle>,
    pub burst_timer: f32,
    pub keys: [bool; 4], // W/Up, S/Down, A/Left, D/Right
    pub near_spot: Option<Spot>,
}

impl WorldState {
    pub fn new(start_day: bool) -> Self {
        let mut particles = Vec::with_capacity(96);
        // 44 drifting autumn maple leaves across the village
        for i in 0..44u32 {
            let fx = ((i * 73) % 100) as f32 / 100.0;
            let fy = ((i * 41) % 100) as f32 / 100.0;
            let fz = ((i * 29) % 100) as f32 / 100.0;
            particles.push(Particle {
                x: -13.0 + fx * 26.0,
                y: 0.4 + fy * 6.5,
                z: -6.0 + fz * 16.5,
                vx: 0.35 + (i % 3) as f32 * 0.12,
                vy: -0.42 - (i % 4) as f32 * 0.08,
                vz: 0.25 + (i % 5) as f32 * 0.07,
                phase: i as f32 * 0.71,
                size: 0.24 + (i % 2) as f32 * 0.07,
                kind: 0,
            });
        }
        // 10 brick-oven smoke puffs rising over Hearth Square
        for i in 0..10u32 {
            particles.push(Particle {
                x: -10.7,
                y: 2.8 + (i as f32) * 0.45,
                z: -0.7,
                vx: 0.18,
                vy: 0.56,
                vz: 0.08,
                phase: i as f32 * 1.13,
                size: 0.32 + (i as f32) * 0.032,
                kind: 1,
            });
        }
        // 28 warm golden lantern ember motes / library dust motes
        for i in 0..28u32 {
            let fx = ((i * 53) % 100) as f32 / 100.0;
            let fz = ((i * 37) % 100) as f32 / 100.0;
            particles.push(Particle {
                x: -11.0 + fx * 22.0,
                y: 0.3 + ((i * 19) % 100) as f32 / 30.0,
                z: -5.0 + fz * 14.0,
                vx: 0.0,
                vy: 0.18 + (i % 3) as f32 * 0.07,
                vz: 0.0,
                phase: i as f32 * 0.9,
                size: 0.19,
                kind: 2,
            });
        }
        let d = if start_day { 1.0 } else { 0.0 };
        let start = WARP_COURTYARD;
        Self {
            time: 0.0,
            map: start.map,
            district: District::Courtyard,
            baker_x: start.x,
            baker_z: start.z,
            cam_x: start.x,
            cam_z: start.z,
            facing_right: start.facing_right,
            walking: false,
            walk_phase: 0.0,
            target: None,
            target_spot: None,
            heart_timer: 0.0,
            sigil_pulse: 0.0,
            oven_flare: 0.0,
            day_blend: d,
            day_target: d,
            fade: 0.0,
            fade_phase: FadePhase::None,
            pending_warp: None,
            exit_cooldown: 0.0,
            particles,
            burst_timer: 0.0,
            keys: [false; 4],
            near_spot: nearest_spot(start.map, start.x, start.z),
        }
    }

    pub fn set_walk_target(&mut self, x: f32, z: f32) {
        let (min_x, max_x, min_z, max_z) = bounds_for(self.map);
        let cx = x.clamp(min_x, max_x);
        let cz = z.clamp(min_z, max_z);
        self.target = Some((cx, cz));
        self.target_spot = None;
    }

    pub fn walk_to_spot(&mut self, spot: Spot) {
        let dist = ((self.baker_x - spot.x).powi(2) + (self.baker_z - spot.z).powi(2)).sqrt();
        if dist <= spot.radius * 0.92 {
            self.target = None;
            self.target_spot = Some(spot);
        } else {
            self.target = Some((spot.approach_x, spot.approach_z));
            self.target_spot = Some(spot);
        }
    }

    pub fn start_warp(&mut self, warp: WarpTarget, reduced: bool) {
        self.keys = [false; 4];
        self.target = None;
        self.target_spot = None;
        if reduced {
            self.apply_warp(warp);
            self.fade = 0.0;
            self.fade_phase = FadePhase::None;
            self.pending_warp = None;
        } else {
            self.pending_warp = Some(warp);
            self.fade_phase = FadePhase::Out;
        }
    }

    pub fn apply_warp(&mut self, warp: WarpTarget) {
        self.map = warp.map;
        self.baker_x = warp.x;
        self.baker_z = warp.z;
        self.cam_x = warp.x;
        self.cam_z = warp.z;
        self.facing_right = warp.facing_right;
        self.walking = false;
        self.target = None;
        self.target_spot = None;
        self.exit_cooldown = 1.0;
        self.district = District::from_pos(self.map, self.baker_x, self.baker_z);
        self.near_spot = nearest_spot(self.map, self.baker_x, self.baker_z);
        self.burst_timer = 0.9;
    }

    pub fn trigger_sparkle(&mut self) {
        self.burst_timer = 0.95;
    }

    /// Steps physics, follow camera, warp fade, and particles.
    /// Returns `(arrived_interactable, entered_new_district, warp_completed)`.
    pub fn step(&mut self, dt: f32) -> (Option<Interactable>, Option<District>, bool) {
        let dt = dt.clamp(0.0, 0.08);
        self.time += dt;
        self.heart_timer = (self.heart_timer - dt).max(0.0);
        self.sigil_pulse = (self.sigil_pulse - dt * 1.4).max(0.0);
        self.oven_flare = (self.oven_flare - dt * 1.8).max(0.0);
        self.burst_timer = (self.burst_timer - dt).max(0.0);
        self.exit_cooldown = (self.exit_cooldown - dt).max(0.0);
        self.day_blend += (self.day_target - self.day_blend) * (dt * 4.5).min(1.0);

        let mut warp_done = false;
        match self.fade_phase {
            FadePhase::Out => {
                self.fade = (self.fade + dt * 4.8).min(1.0);
                if self.fade >= 1.0 {
                    if let Some(w) = self.pending_warp.take() {
                        self.apply_warp(w);
                        warp_done = true;
                    }
                    self.fade_phase = FadePhase::In;
                }
                return (None, None, warp_done);
            }
            FadePhase::In => {
                self.fade = (self.fade - dt * 4.2).max(0.0);
                if self.fade <= 0.0 {
                    self.fade_phase = FadePhase::None;
                }
            }
            FadePhase::None => {}
        }

        let mut arrived: Option<Interactable> = None;

        // Immediate interaction when clicking a spot we already stand beside.
        if self.target.is_none()
            && let Some(spot) = self.target_spot.take()
        {
            arrived = Some(spot.id);
        }

        // Isometric WASD/Arrow direction mapped back to world X/Z.
        let mut kx = 0.0_f32;
        let mut kz = 0.0_f32;
        if self.keys[0] { kx -= 1.0; kz -= 1.0; }
        if self.keys[1] { kx += 1.0; kz += 1.0; }
        if self.keys[2] { kx -= 1.0; kz += 1.0; }
        if self.keys[3] { kx += 1.0; kz -= 1.0; }

        let speed = 3.9;
        if kx != 0.0 || kz != 0.0 {
            self.target = None;
            self.target_spot = None;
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
            if dist < 0.28 {
                self.target = None;
                self.walking = false;
                if let Some(spot) = self.target_spot.take() {
                    arrived = Some(spot.id);
                }
            } else {
                let step = (speed * dt).min(dist);
                let prev = (self.baker_x, self.baker_z);
                self.move_baker(rx / dist * step, rz / dist * step);
                let moved = ((self.baker_x - prev.0).powi(2) + (self.baker_z - prev.1).powi(2)).sqrt();
                if moved < 0.004 * dt * 60.0 && dist < 1.9 {
                    self.target = None;
                    self.walking = false;
                    if let Some(spot) = self.target_spot.take() {
                        arrived = Some(spot.id);
                    }
                } else {
                    self.facing_right = (rx - rz) > 0.0;
                    self.walking = true;
                }
            }
        } else {
            self.walking = false;
        }

        if self.walking {
            self.walk_phase += dt * 8.4;
        }

        // Smooth camera follow clamped softly inside the active map.
        let lerp_t = (dt * 6.5).min(1.0);
        let (target_cx, target_cz) = match self.map {
            MapId::Village => (
                self.baker_x.clamp(-6.8, 7.2),
                self.baker_z.clamp(-2.2, 6.2),
            ),
            MapId::Library => (
                self.baker_x.clamp(-4.2, 4.2),
                self.baker_z.clamp(-1.8, 2.8),
            ),
        };
        self.cam_x += (target_cx - self.cam_x) * lerp_t;
        self.cam_z += (target_cz - self.cam_z) * lerp_t;

        let new_district = District::from_pos(self.map, self.baker_x, self.baker_z);
        let district_changed = if new_district != self.district {
            self.district = new_district;
            Some(new_district)
        } else {
            None
        };

        // Walking onto the cottage doorway or library exit mat triggers automatic transition!
        if self.exit_cooldown <= 0.0 && self.fade_phase == FadePhase::None && arrived.is_none() {
            match self.map {
                MapId::Village => {
                    if self.baker_x > 0.1 && self.baker_x < 1.4 && self.baker_z < -3.45 {
                        self.start_warp(WARP_LIBRARY, false);
                    }
                }
                MapId::Library => {
                    if self.baker_x.abs() < 1.0 && self.baker_z > 6.55 {
                        self.start_warp(WARP_DOOR_OUT, false);
                    }
                }
            }
        }

        self.near_spot = nearest_spot(self.map, self.baker_x, self.baker_z);

        // Animate drifting leaves, oven smoke puffs, and golden embers/dust.
        for p in &mut self.particles {
            match p.kind {
                0 => {
                    p.x += (p.vx + (self.time * 1.4 + p.phase).sin() * 0.25) * dt;
                    p.z += (p.vz + (self.time * 1.1 + p.phase).cos() * 0.22) * dt;
                    p.y += p.vy * dt;
                    if p.y < 0.12 {
                        p.y = 6.2;
                        p.x = -12.5 + ((p.phase * 17.3).sin() * 0.5 + 0.5) * 25.0;
                        p.z = -5.5 + ((p.phase * 9.7).cos() * 0.5 + 0.5) * 15.5;
                    }
                }
                1 => {
                    p.y += p.vy * dt;
                    p.x += (p.vx + (self.time * 1.3 + p.phase).sin() * 0.12) * dt;
                    p.z += p.vz * dt;
                    p.size = 0.22 + (p.y - 2.6).max(0.0) * 0.07;
                    if p.y > 7.2 {
                        p.y = 2.7;
                        p.x = -10.7;
                        p.z = -0.7;
                        p.size = 0.22;
                    }
                }
                _ => {
                    p.y += p.vy * dt;
                    p.x += (self.time * 0.9 + p.phase).sin() * 0.12 * dt;
                    p.z += (self.time * 0.8 + p.phase).cos() * 0.12 * dt;
                    if p.y > 3.8 {
                        p.y = 0.28;
                    }
                }
            }
        }

        if let Some(id) = arrived {
            self.trigger_fx(id);
        }

        (arrived, district_changed, warp_done)
    }

    pub fn trigger_fx(&mut self, id: Interactable) {
        match id {
            Interactable::Cat => self.heart_timer = 2.8,
            Interactable::HearthBoard => self.oven_flare = 1.8,
            Interactable::CrumbSigil => self.sigil_pulse = 1.8,
            _ => {}
        }
    }

    fn move_baker(&mut self, dx: f32, dz: f32) {
        let (min_x, max_x, min_z, max_z) = bounds_for(self.map);
        let nx = (self.baker_x + dx).clamp(min_x, max_x);
        if !collides_on(self.map, nx, self.baker_z) {
            self.baker_x = nx;
        }
        let nz = (self.baker_z + dz).clamp(min_z, max_z);
        if !collides_on(self.map, self.baker_x, nz) {
            self.baker_z = nz;
        }
    }

    /// 8 dynamic colored point lights: positions `[x, y, z, intensity]` + RGB colors `[r, g, b]`.
    pub fn lights(&self) -> ([[f32; 4]; 8], [[f32; 3]; 8]) {
        let flick = 1.0 + (self.time * 9.5).sin() * 0.06 + (self.time * 15.1).cos() * 0.03;
        let warm = [1.0, 0.68, 0.30];
        let gold = [1.0, 0.82, 0.38];
        match self.map {
            MapId::Village => {
                let pos = [
                    // 0: Baker-mage handheld lantern
                    [self.baker_x - 0.18, 0.85, self.baker_z + 0.18, 0.85 * flick],
                    // 1: Center Crumb magic floor sigil
                    [-0.35, 0.55, -0.45, 0.85 + self.sigil_pulse * 0.65],
                    // 2: Cottage doorway porch light
                    [0.75, 2.05, -3.45, 0.72 * (1.0 + (self.time * 6.0).sin() * 0.03)],
                    // 3: Hearth brick oven fire
                    [-9.65, 1.05, -0.75, (1.25 + self.oven_flare * 0.65) * flick],
                    // 4: Install scroll lectern glow
                    [-8.6, 1.35, 3.6, 0.75 * flick],
                    // 5: Mod Forge climb crown crystal
                    [10.1, 1.85, -3.5, 0.95 + (self.time * 3.1).sin() * 0.14],
                    // 6: Mod Forge front pedestals
                    [10.35, 1.45, 0.95, 0.85],
                    // 7: Excuses Garden lantern
                    [0.2, 2.0, 7.6, 0.85 * flick],
                ];
                let cols = [
                    warm,
                    gold,
                    warm,
                    [1.0, 0.56, 0.24],
                    gold,
                    MOD_COLORS[6],
                    MOD_COLORS[1],
                    [1.0, 0.62, 0.34],
                ];
                (pos, cols)
            }
            MapId::Library => {
                let pos = [
                    [self.baker_x - 0.18, 0.85, self.baker_z + 0.18, 0.82 * flick],
                    [-4.6, 2.2, -3.2, 0.82],
                    [4.6, 2.2, -3.2, 0.82],
                    [-4.6, 2.2, 2.4, 0.82],
                    [4.6, 2.2, 2.4, 0.82],
                    [0.0, 2.1, -3.8, 0.95 * flick],
                    [0.0, 1.2, 6.4, 0.80],
                    [0.0, 3.4, -5.2, 0.72],
                ];
                let cols = [
                    warm,
                    FAMILY_COLORS[1],
                    FAMILY_COLORS[7],
                    FAMILY_COLORS[4],
                    FAMILY_COLORS[9],
                    gold,
                    warm,
                    [0.98, 0.84, 0.58],
                ];
                (pos, cols)
            }
        }
    }
}

/// Converts normalized viewport coordinates `nx, ny` in `[-1, 1]` (`ny` up) to ground `(x, z)`.
pub fn pick_ground(nx: f32, ny: f32, half_w: f32, half_h: f32, focus: [f32; 3]) -> (f32, f32) {
    let sx = nx * half_w;
    let sy = ny * half_h;
    let s = 0.707_106_77_f32;
    let diff = sx / s;
    let sum = -(sy + focus[1] * CAMERA_COS_P) / (s * CAMERA_SIN_P);
    let x = focus[0] + 0.5 * (sum + diff);
    let z = focus[2] + 0.5 * (sum - diff);
    (x, z)
}

/// Exact forward projection from world `(wx, wy, wz)` to NDC `(nx, ny)` in `[-1, 1]`.
pub fn project_world_to_ndc(
    wx: f32,
    wy: f32,
    wz: f32,
    focus: [f32; 3],
    half_w: f32,
    half_h: f32,
) -> (f32, f32) {
    let dx = wx - focus[0];
    let dy = wy - focus[1];
    let dz = wz - focus[2];
    let s = 0.707_106_77_f32;
    let sx = (dx - dz) * s;
    let sy = -dx * s * CAMERA_SIN_P + dy * CAMERA_COS_P - dz * s * CAMERA_SIN_P;
    (sx / half_w, sy / half_h)
}

/// Camera focus smoothly tracks `state.cam_x / cam_z` so the whole village or library
/// stays richly framed at full-viewport size with crisp SNES pixel scale.
pub fn camera_focus_for(state: &WorldState, aspect: f32) -> ([f32; 3], f32, f32) {
    let half_h = if aspect < 0.9 { 5.4 } else { 5.55 };
    let half_w = half_h * aspect.max(0.55);
    let shift_y = match state.map {
        MapId::Village => 0.85,
        MapId::Library => 1.05,
    };
    ([state.cam_x, shift_y, state.cam_z], half_w, half_h)
}

/// Builds the full active-map vertex buffer.
pub fn build_geometry(state: &WorldState, mirror_pass: bool, out: &mut Vec<f32>) {
    out.clear();
    let y_sign = if mirror_pass { -1.0 } else { 1.0 };
    match state.map {
        MapId::Village => build_village(state, y_sign, mirror_pass, out),
        MapId::Library => build_library(state, y_sign, mirror_pass, out),
    }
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
    quad(out, [x0, yb, z1], [x1, yb, z1], [x1, yb, z0], [x0, yb, z0], uv_top, [1.06, 1.03, 1.0], emissive * 0.4, 0.0);
    quad(out, [x0, ya, z1], [x1, ya, z1], [x1, yb, z1], [x0, yb, z1], uv_front, [0.95, 0.91, 0.89], emissive, 0.0);
    quad(out, [x1, ya, z1], [x1, ya, z0], [x1, yb, z0], [x1, yb, z1], uv_side, [0.78, 0.75, 0.78], emissive, 0.0);
}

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
    push_vert(out, [cx - rx, y0, cz - rz], u0, uv.v1, tint, emissive, 0.0);
    push_vert(out, [cx + rx, y0, cz + rz], u1, uv.v1, tint, emissive, 0.0);
    push_vert(out, [cx + rx, y1, cz + rz], u1, uv.v0, tint, emissive, 0.0);
    push_vert(out, [cx - rx, y0, cz - rz], u0, uv.v1, tint, emissive, 0.0);
    push_vert(out, [cx + rx, y1, cz + rz], u1, uv.v0, tint, emissive, 0.0);
    push_vert(out, [cx - rx, y1, cz - rz], u0, uv.v0, tint, emissive, 0.0);
}

fn is_puddle_tile(x: i32, z: i32) -> bool {
    matches!(
        (x, z),
        (1, -2) | (2, -2) | (3, -1) | (2, 1) | (1, 2) | (-2, 2) | (-1, 3) | (-7, -1) | (-6, 2) | (1, 6) | (-1, 7) | (2, 6)
    )
}

fn emit_baker(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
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
        state.walk_phase.sin().abs() * 0.11
    } else {
        (state.time * 2.8).sin() * 0.025
    };
    billboard(out, state.baker_x, hop, state.baker_z, 1.55, 1.55, baker_uv, state.facing_right, y_sign, [1.04, 0.99, 0.94], 0.16);

    // Golden sparkle burst on teleport/stamp unlock!
    if !mirror_pass && state.burst_timer > 0.0 {
        let p = 1.0 - state.burst_timer;
        for i in 0..8u32 {
            let a = i as f32 * std::f32::consts::TAU / 8.0 + p * 3.0;
            let r = 0.45 + p * 1.1;
            let sx = state.baker_x + a.cos() * r;
            let sz = state.baker_z + a.sin() * r;
            let sy = 0.4 + p * 1.35 + (i % 2) as f32 * 0.25;
            let sz_s = 0.34 * state.burst_timer.min(1.0);
            billboard(out, sx, sy, sz, sz_s, sz_s, UV_STAR_STAMP, false, 1.0, [1.3, 1.15, 0.85], 1.0);
        }
    }
}

fn emit_npc(
    out: &mut Vec<f32>,
    time: f32,
    cx: f32,
    cz: f32,
    uv: UvRect,
    flip_x: bool,
    marker_uv: UvRect,
    y_sign: f32,
    mirror_pass: bool,
) {
    let breathe = (time * 2.2 + cx * 0.7).sin() * 0.02;
    billboard(out, cx, breathe, cz, 1.52, 1.52, uv, flip_x, y_sign, [1.02, 0.98, 0.95], 0.10);
    if !mirror_pass {
        let bob = (time * 3.4 + cz).sin() * 0.07;
        billboard(out, cx, 1.62 + bob, cz, 0.56, 0.56, marker_uv, false, 1.0, [1.18, 1.12, 0.96], 0.85);
    }
}

fn build_village(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    if !mirror_pass {
        for z in -9..=12 {
            for x in -15..=15 {
                let fx = x as f32;
                let fz = z as f32;
                let in_plaza = (-4..=4).contains(&x) && (-4..=4).contains(&z);
                let in_hearth = (-13..=-4).contains(&x) && (-4..=5).contains(&z);
                let in_forge = (5..=13).contains(&x) && (-5..=4).contains(&z);
                let in_garden = (-6..=6).contains(&x) && (5..=10).contains(&z);
                let paved = in_plaza || in_hearth || in_forge || in_garden;
                let puddle = paved && is_puddle_tile(x, z);
                let uv = if !paved {
                    UV_GRASS
                } else if in_forge && x >= 7 && z <= 2 {
                    UV_STONE_CAP
                } else if puddle {
                    UV_PUDDLE
                } else if ((x * 7 + z * 13) & 3) == 0 {
                    UV_COBBLE_LEAF
                } else {
                    UV_COBBLE
                };
                let tint = if !paved {
                    [0.82, 0.86, 0.74]
                } else if in_forge && x >= 7 && z <= 2 {
                    [0.86, 0.82, 0.94]
                } else {
                    [0.95, 0.92, 0.96]
                };
                quad(out, [fx, 0.0, fz + 1.0], [fx + 1.0, 0.0, fz + 1.0], [fx + 1.0, 0.0, fz], [fx, 0.0, fz], uv, tint, 0.0, if puddle { 1.0 } else { 0.0 });
            }
        }

        // Central Illuminated "The Crumb" floor sigil
        let pulse = 0.85 + (state.time * 2.4).sin() * 0.12 + state.sigil_pulse * 0.9;
        let (sx, sz, r) = (-0.35, -0.45, 2.0);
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

    // --- 1. Central Atelier Cottage (door enters Grand Grimoire Library!) ---
    box_faces(out, -4.0, 0.0, -7.2, 5.1, 2.75, -4.0, y_sign, UV_STONE_CAP, UV_STUCCO, UV_STUCCO_BRACE, 0.0);
    box_faces(out, -4.05, 0.0, -7.25, 5.15, 0.42, -3.95, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);
    box_faces(out, -4.1, 2.65, -7.25, 5.2, 3.85, -3.92, y_sign, UV_ROOF, UV_STUCCO_BRACE, UV_STUCCO_BRACE, 0.0);

    // Arched door with warm portal shimmer inviting the player inside!
    quad(out, [0.15, 0.0, -3.91], [1.4, 0.0, -3.91], [1.4, 1.98 * y_sign, -3.91], [0.15, 1.98 * y_sign, -3.91], UV_DOOR, [1.0, 0.96, 0.92], 0.0, 0.0);
    if !mirror_pass {
        let shimmer = 0.68 + (state.time * 3.0).sin() * 0.16;
        billboard(out, 0.77, 0.15, -3.72, 1.25, 1.85, UV_ARCH_GLOW, false, 1.0, [1.1 * shimmer, 0.98 * shimmer, 0.75], 0.92);
    }

    let win_glow = 0.88 + (state.time * 1.9).sin() * 0.05;
    for wx in [-3.1, -1.65, 2.1, 3.65] {
        quad(out, [wx, 0.85 * y_sign, -3.90], [wx + 1.05, 0.85 * y_sign, -3.90], [wx + 1.05, 2.15 * y_sign, -3.90], [wx, 2.15 * y_sign, -3.90], UV_WINDOW, [1.15 * win_glow, 1.02 * win_glow, 0.85], 0.92, 0.0);
    }
    quad(out, [0.45, 3.35 * y_sign, -3.86], [1.5, 3.35 * y_sign, -3.86], [1.5, 4.45 * y_sign, -3.86], [0.45, 4.45 * y_sign, -3.86], UV_WINDOW_DORMER, [1.12 * win_glow, 1.0 * win_glow, 0.84], 0.88, 0.0);

    // Pitched slate-shingle roof + chimney
    box_faces(out, -4.35, 3.65, -7.45, 5.45, 4.25, -3.65, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -4.25, 4.2, -7.25, 5.35, 4.78, -4.05, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -4.15, 4.72, -7.0, 5.25, 5.25, -4.5, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -4.05, 5.2, -6.7, 5.15, 5.65, -4.95, y_sign, UV_ROOF, UV_ROOF, UV_ROOF, 0.0);
    box_faces(out, -3.45, 4.8, -6.65, -2.55, 6.45, -5.75, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);

    // Bench & bakery tray outside cottage
    box_faces(out, -1.75, 0.0, -3.82, -0.2, 0.42, -3.32, y_sign, UV_WOOD_PLANK, UV_WOOD_PLANK, UV_WOOD_PLANK, 0.0);
    box_faces(out, 2.75, 0.0, -3.65, 4.45, 0.72, -2.95, y_sign, UV_LOAF_TRAY, UV_WOOD_PLANK, UV_WOOD_PLANK, 0.0);

    // --- 2. West: Hearth & Oven Square + Guild Install Desk ---
    let fire_glow = 0.92 + state.oven_flare * 0.55 + (state.time * 10.2).sin() * 0.08;
    box_faces(out, -11.9, 0.0, -1.9, -9.55, 2.05, 0.35, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_OVEN_STONE, 0.0);
    quad(out, [-9.53, 0.0, 0.35], [-9.53, 0.0, -1.9], [-9.53, 2.02 * y_sign, -1.9], [-9.53, 2.02 * y_sign, 0.35], UV_OVEN_STONE, [1.18 * fire_glow, 1.0 * fire_glow, 0.88], 0.55, 0.0);
    box_faces(out, -11.35, 2.02, -1.35, -10.15, 3.35, -0.15, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);

    // Low stone border along far-west edge
    box_faces(out, -13.6, 0.0, -4.8, -12.95, 1.25, 5.2, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);
    // Hearth Bulletin Board (Fresh + Update Notes)
    billboard(out, -10.2, 0.0, -3.2, 2.1, 2.1, UV_NOTICE_BOARD, false, y_sign, [1.04, 0.98, 0.92], 0.14);
    // Guild Install Counter & Glowing Scroll Stand
    box_faces(out, -9.6, 0.0, 3.7, -7.6, 0.88, 4.45, y_sign, UV_WOOD_PLANK, UV_CRATE, UV_WOOD_PLANK, 0.0);
    billboard(out, -8.6, 0.65, 3.95, 1.45, 1.45, UV_SCROLL_STAND, false, y_sign, [1.18, 1.12, 0.96], 0.45);
    // Bread barrel & crates
    billboard(out, -8.8, 0.0, 1.25, 1.2, 1.2, UV_BREAD_BARREL, false, y_sign, [1.0, 0.96, 0.9], 0.0);
    billboard(out, -11.2, 0.0, 2.6, 1.0, 1.0, UV_EASEL, false, y_sign, [1.0, 0.96, 0.92], 0.0);

    let flame_uv = if ((state.time * 6.0) as u32) % 2 == 0 { UV_FLAME_A } else { UV_FLAME_B };
    let f_scale = 0.88 + state.oven_flare * 0.42;
    billboard(out, -9.35, 0.35, -0.78, 0.84 * f_scale, 0.84 * f_scale, flame_uv, false, y_sign, [1.3, 1.1, 0.85], 1.0);
    if !mirror_pass {
        let bob = (state.time * 2.2).sin() * 0.04;
        billboard(out, -10.2, 2.28 + bob, -0.78, 1.55, 0.78, UV_FRESH_SIGN, false, y_sign, [1.12, 1.06, 0.96], 0.48);
    }

    // --- 3. East: Clockwork Mod Forge & 7 Climb Pedestals ---
    // Decorative raised rear stone shelf + Golden Goal Arch crowning "moves"
    box_faces(out, 7.6, 0.0, -5.1, 12.8, 0.45, -3.9, y_sign, UV_STONE_CAP, UV_STONE_WALL, UV_STONE_WALL, 0.0);
    billboard(out, 10.1, 0.25, -4.4, 3.3, 2.15, UV_GOAL_ARCH, false, y_sign, [1.14, 1.08, 0.96], 0.48);
    billboard(out, 6.2, 0.0, -2.5, 1.0, 1.0, UV_ANVIL, false, y_sign, [1.02, 1.0, 1.04], 0.05);

    for (i, c) in MOD_COLORS.iter().enumerate() {
        let (mx, mz, _, _) = mod_pos(i);
        let h = if i == 6 { 1.15 } else { 0.72 + (i % 3) as f32 * 0.14 };
        box_faces(out, mx - 0.45, 0.0, mz - 0.45, mx + 0.45, h, mz + 0.45, y_sign, UV_MOD_PEDESTAL, UV_MOD_PEDESTAL, UV_MOD_PEDESTAL, 0.16);
        let bob = (state.time * 2.8 + i as f32 * 0.9).sin() * 0.09;
        billboard(out, mx, h + 0.12 + bob, mz, 0.85, 0.95, UV_CRYSTAL, false, y_sign, [c[0] * 1.25, c[1] * 1.25, c[2] * 1.25], 0.96);
    }

    // --- 4. South: Excuses Garden & Wardrobe Chest ---
    billboard(out, 0.2, 0.0, 8.75, 2.25, 2.25, UV_NOTICE_BOARD, false, y_sign, [1.16, 0.86, 0.82], 0.16);
    billboard(out, -3.9, 0.0, 7.65, 1.15, 1.15, UV_CHEST, false, y_sign, [1.08, 1.0, 0.92], 0.12);
    // Low picket fence framing the south garden edge
    for fx in [-5.8, -4.0, -2.2, 2.2, 4.0, 5.8] {
        quad(out, [fx - 0.85, 0.0, 10.6], [fx + 0.85, 0.0, 10.6], [fx + 0.85, 0.95 * y_sign, 10.6], [fx - 0.85, 0.95 * y_sign, 10.6], UV_FENCE, [1.0, 0.95, 0.9], 0.0, 0.0);
    }

    // --- 5. Crossroads Signpost, Props, Lanterns & Autumn Maple Canopy ---
    billboard(out, 3.7, 0.0, 3.6, 1.05, 1.9, UV_SIGNPOST, false, y_sign, [1.05, 1.0, 0.92], 0.1);
    billboard(out, 2.25, 0.0, -3.55, 0.78, 0.78, UV_PUMPKIN, false, y_sign, [1.05, 0.98, 0.9], 0.08);
    billboard(out, 2.75, 0.0, -3.28, 0.56, 0.56, UV_PUMPKIN, true, y_sign, [1.05, 0.98, 0.9], 0.08);
    billboard(out, 1.72, 0.0, -3.45, 0.8, 0.8, UV_FLOUR_SACK, false, y_sign, [1.0, 0.96, 0.92], 0.0);

    let l_sway = (state.time * 2.1).sin() * 0.03;
    for (lx, ly, lz) in [
        (-1.25, 1.85, -3.58),
        (2.55, 1.85, -3.58),
        (-5.2, 1.75, 3.4),
        (5.4, 1.75, 3.4),
        (-2.2, 1.75, 7.6),
        (4.4, 1.75, 7.6),
    ] {
        billboard(out, lx + l_sway, ly, lz, 0.64, 0.68, UV_LANTERN, false, y_sign, [1.2, 1.08, 0.9], 1.0);
    }

    let trees = [
        (-6.2, -5.6, 4.4, 4.4, UV_MAPLE_A),
        (-12.6, -4.6, 4.2, 4.2, UV_MAPLE_B),
        (-13.4, 4.2, 4.0, 4.0, UV_MAPLE_A),
        (6.4, -5.8, 4.6, 4.6, UV_MAPLE_B),
        (13.8, -3.8, 4.2, 4.2, UV_MAPLE_A),
        (14.2, 4.6, 3.8, 3.8, UV_MAPLE_B),
        (-7.4, 9.8, 3.8, 3.8, UV_MAPLE_B),
        (7.6, 10.6, 3.9, 3.9, UV_MAPLE_A),
    ];
    for (tx, tz, w, h, uv) in trees {
        billboard(out, tx, 0.0, tz, w, h, uv, false, y_sign, [0.98, 0.94, 0.90], 0.0);
    }
    billboard(out, -5.1, 0.0, 6.2, 1.3, 1.3, UV_BUSH, false, y_sign, [1.0, 0.95, 0.92], 0.0);
    billboard(out, 5.1, 0.0, 6.2, 1.3, 1.3, UV_BUSH, true, y_sign, [1.0, 0.95, 0.92], 0.0);

    // --- 6. Mochi the Sleeping Cat + 4 Village NPCs ---
    let cat_uv = if ((state.time * 1.4) as u32) % 2 == 0 { UV_CAT_A } else { UV_CAT_B };
    billboard(out, 2.25, 0.0, 0.95, 1.08, 1.08, cat_uv, false, y_sign, [1.02, 0.97, 0.92], 0.0);
    if !mirror_pass && state.heart_timer > 0.0 {
        let hy = 0.95 + (2.8 - state.heart_timer) * 0.25;
        billboard(out, 2.25, hy, 0.95, 0.64, 0.64, UV_HEART, false, 1.0, [1.2, 1.05, 1.1], 0.88);
    }

    emit_npc(out, state.time, -2.1, -2.4, UV_NPC_MASTER, true, UV_EXCLAIM, y_sign, mirror_pass);
    emit_npc(out, state.time, -7.5, -0.2, UV_NPC_PIP, true, UV_TALK, y_sign, mirror_pass);
    emit_npc(out, state.time, 6.3, 1.6, UV_NPC_COG, false, UV_EXCLAIM, y_sign, mirror_pass);
    emit_npc(out, state.time, 2.8, 7.5, UV_NPC_SAGE, false, UV_TALK, y_sign, mirror_pass);

    // --- 7. Player Baker-Mage ---
    emit_baker(state, y_sign, mirror_pass, out);

    // --- 8. Ambient Particles ---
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

fn build_library(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    if !mirror_pass {
        for z in -6..=7 {
            for x in -10..=9 {
                let fx = x as f32;
                let fz = z as f32;
                let carpet = (-1..=0).contains(&x) && (-2..=6).contains(&z)
                    || (-4..=3).contains(&x) && (-1..=0).contains(&z);
                let uv = if carpet { UV_CARPET } else { UV_WOOD_FLOOR };
                let tint = if carpet { [1.06, 0.96, 0.92] } else { [0.94, 0.90, 0.86] };
                quad(out, [fx, 0.0, fz + 1.0], [fx + 1.0, 0.0, fz + 1.0], [fx + 1.0, 0.0, fz], [fx, 0.0, fz], uv, tint, 0.0, if !carpet && z == 5 { 0.4 } else { 0.0 });
            }
        }

        // Glowing Exit Welcome Mat leading back out to the courtyard!
        quad(out, [-0.85, 0.02, 7.5], [0.85, 0.02, 7.5], [0.85, 0.02, 6.25], [-0.85, 0.02, 6.25], UV_EXIT_MAT, [1.14, 1.08, 0.96], 0.55, 0.0);
    }

    // Back paneled timber wall + tall glowing stained glass windows
    box_faces(out, -10.2, 0.0, -6.5, 10.2, 4.1, -5.65, y_sign, UV_WOOD_PLANK, UV_TIMBER_WALL, UV_TIMBER_WALL, 0.0);
    box_faces(out, -10.4, 0.0, -6.5, -9.55, 3.8, 7.8, y_sign, UV_WOOD_PLANK, UV_TIMBER_WALL, UV_TIMBER_WALL, 0.0);

    let win_glow = 0.92 + (state.time * 1.4).sin() * 0.05;
    for wx in [-7.2, -3.9, -0.7, 2.5, 5.8] {
        quad(out, [wx, 1.15 * y_sign, -5.62], [wx + 1.4, 1.15 * y_sign, -5.62], [wx + 1.4, 3.45 * y_sign, -5.62], [wx, 3.45 * y_sign, -5.62], UV_STAINED_GLASS, [1.12 * win_glow, 1.06 * win_glow, 0.96], 0.95, 0.0);
    }

    // Archivist Oak Reading Desk + Archivist Sage NPC
    box_faces(out, -1.45, 0.0, -3.55, 1.45, 0.92, -2.55, y_sign, UV_DESK, UV_WOOD_PLANK, UV_WOOD_PLANK, 0.05);
    emit_npc(out, state.time, 0.0, -4.0, UV_NPC_SAGE, false, UV_TALK, y_sign, mirror_pass);

    // All 12 Skill Family Bookshelves with glowing family-colored crystals!
    for (i, c) in FAMILY_COLORS.iter().enumerate() {
        let (sx, sz, _, _) = shelf_pos(i);
        box_faces(out, sx - 1.1, 0.0, sz - 0.48, sx + 1.1, 2.15, sz + 0.48, y_sign, UV_WOOD_PLANK, UV_BOOKSHELF, if i % 3 == 0 { UV_POTION_SHELF } else { UV_BOOKSHELF }, 0.16);
        let bob = (state.time * 2.5 + i as f32 * 0.65).sin() * 0.08;
        billboard(out, sx, 2.28 + bob, sz, 0.72, 0.78, UV_CRYSTAL, false, y_sign, [c[0] * 1.25, c[1] * 1.25, c[2] * 1.25], 0.95);
    }

    // Warm brass candelabra around the hall
    for (cx, cz) in [(-2.6, -4.6), (2.6, -4.6), (-2.6, 3.2), (2.6, 3.2)] {
        billboard(out, cx, 0.0, cz, 1.05, 1.55, UV_CANDELABRA, false, y_sign, [1.18, 1.08, 0.92], 0.92);
    }

    // Player Baker-Mage
    emit_baker(state, y_sign, mirror_pass, out);

    // Gentle drifting golden library dust motes
    if !mirror_pass {
        for p in state.particles.iter().filter(|p| p.kind == 2) {
            let tw = 0.65 + (state.time * 3.8 + p.phase).sin() * 0.35;
            billboard(out, p.x * 0.8, p.y, p.z * 0.7, p.size * tw, p.size * tw, UV_SPARK, false, 1.0, [1.28, 1.16, 0.88], 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_and_project_round_trip_at_arbitrary_focus() {
        let mut s = WorldState::new(false);
        s.cam_x = -3.4;
        s.cam_z = 2.1;
        let (focus, hw, hh) = camera_focus_for(&s, 1.6);
        for (wx, wz) in [(-3.4, 2.1), (-1.2, 0.5), (-7.0, 4.0)] {
            let (nx, ny) = project_world_to_ndc(wx, 0.0, wz, focus, hw, hh);
            let (rx, rz) = pick_ground(nx, ny, hw, hh, focus);
            assert!((rx - wx).abs() < 0.01 && (rz - wz).abs() < 0.01, "({wx},{wz}) -> ({rx},{rz})");
        }
    }

    #[test]
    fn baker_respects_bounds_and_obstacles_on_both_maps() {
        let mut s = WorldState::new(false);
        for map in [MapId::Village, MapId::Library] {
            s.map = map;
            let (min_x, max_x, min_z, max_z) = bounds_for(map);
            s.baker_x = 0.0;
            s.baker_z = 2.0;
            s.keys = [true, false, false, false];
            for _ in 0..160 {
                s.step(0.05);
                assert!(!collides_on(map, s.baker_x, s.baker_z));
                assert!(s.baker_x >= min_x && s.baker_x <= max_x);
                assert!(s.baker_z >= min_z && s.baker_z <= max_z);
            }
        }
    }

    #[test]
    fn fade_warp_switches_village_and_library() {
        let mut s = WorldState::new(false);
        s.start_warp(WARP_LIBRARY, false);
        let mut switched = false;
        for _ in 0..40 {
            let (_, _, done) = s.step(0.05);
            if done {
                switched = true;
            }
        }
        assert!(switched);
        assert_eq!(s.map, MapId::Library);
        assert_eq!(s.district, District::GrandLibrary);
    }

    #[test]
    fn clicking_cat_triggers_heart_timer() {
        let mut s = WorldState::new(false);
        let cat = super::super::world::village_spots()
            .into_iter()
            .find(|sp| sp.id == Interactable::Cat)
            .unwrap();
        s.walk_to_spot(cat);
        let mut hit = None;
        for _ in 0..100 {
            let (h, _, _) = s.step(0.05);
            if h.is_some() {
                hit = h;
                break;
            }
        }
        assert_eq!(hit, Some(Interactable::Cat));
        assert!(s.heart_timer > 0.0);
    }
}
