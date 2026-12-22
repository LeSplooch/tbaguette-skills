//! Multi-zone 3D isometric Game Boy Advance HD-2D scene builder, follow camera, fade warps,
//! particles, dynamic colored point lights, and exact orthographic pick/project transforms.

use super::atlas::*;
use super::world::{
    District, FAMILY_COLORS, Interactable, MOD_COLORS, MapId, NpcId, Spot, WARP_COURTYARD,
    WARP_DOOR_OUT, WARP_LIBRARY, WarpTarget, bounds_for, collides_on, mod_pos, nearest_spot,
    shelf_pos,
};

/// One textured quad vertex: `pos(3), uv(2), tint(3), flags(2)` = 10 floats.
/// - `flags.x`: emissive boost (`0.0` normal lit surface, `1.0` self-lit glowing surface).
/// - `flags.y`: puddle mask (`0.0` normal, `1.0` blends planar mirror reflection pass).
pub const FLOATS_PER_VERTEX: usize = 10;

pub const CAMERA_RIGHT: [f32; 3] = [0.707_106_77, 0.0, -0.707_106_77];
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
    pub kind: u8, // 0 = maple leaf, 1 = smoke puff, 2 = lantern spark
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
    pub outfit: Outfit,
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
    pub joy: (f32, f32), // Continuous screen-space analog vector (-1..1, +y down)
    pub near_spot: Option<Spot>,
}

impl WorldState {
    pub fn new(start_day: bool, outfit: Outfit) -> Self {
        let mut particles = Vec::with_capacity(84);
        for i in 0..38u32 {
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
                size: 0.26 + (i % 2) as f32 * 0.06,
                kind: 0,
            });
        }
        for i in 0..10u32 {
            particles.push(Particle {
                x: -10.8,
                y: 3.1 + (i as f32) * 0.45,
                z: -0.8,
                vx: 0.16,
                vy: 0.56,
                vz: 0.08,
                phase: i as f32 * 1.13,
                size: 0.36 + (i as f32) * 0.04,
                kind: 1,
            });
        }
        for i in 0..24u32 {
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
                size: 0.22,
                kind: 2,
            });
        }
        let d = if start_day { 1.0 } else { 0.0 };
        let start = WARP_COURTYARD;
        Self {
            time: 0.0,
            map: start.map,
            district: District::Courtyard,
            outfit,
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
            joy: (0.0, 0.0),
            near_spot: nearest_spot(start.map, start.x, start.z),
        }
    }

    pub fn set_walk_target(&mut self, x: f32, z: f32) {
        let (min_x, max_x, min_z, max_z) = bounds_for(self.map);
        self.target = Some((x.clamp(min_x, max_x), z.clamp(min_z, max_z)));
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

        if self.target.is_none()
            && let Some(spot) = self.target_spot.take()
        {
            arrived = Some(spot.id);
        }

        let (jx, jy) = self.joy;
        let j_mag_sq = jx * jx + jy * jy;
        let speed = 3.9;
        let mut walk_speed_factor = 1.0_f32;
        if j_mag_sq > 0.0001 {
            self.target = None;
            self.target_spot = None;
            let raw_mag = j_mag_sq.sqrt();
            let mag = raw_mag.min(1.0);
            // Clamp vector length to 1.0 while preserving exact 360° screen angle.
            let (cx, cy) = if raw_mag > 1.0 {
                (jx / raw_mag, jy / raw_mag)
            } else {
                (jx, jy)
            };
            // Exact isometric screen->world transform: (wx, wz) = (cx + cy, cy - cx) / sqrt(2).
            let scale = std::f32::consts::FRAC_1_SQRT_2 * speed * dt;
            let dx = (cx + cy) * scale;
            let dz = (cy - cx) * scale;
            self.move_baker(dx, dz);
            if cx.abs() > 0.08 {
                self.facing_right = cx > 0.0;
            }
            self.walking = true;
            walk_speed_factor = 0.45 + 0.55 * mag;
        } else {
            let mut kx = 0.0_f32;
            let mut kz = 0.0_f32;
            if self.keys[0] { kx -= 1.0; kz -= 1.0; }
            if self.keys[1] { kx += 1.0; kz += 1.0; }
            if self.keys[2] { kx -= 1.0; kz += 1.0; }
            if self.keys[3] { kx += 1.0; kz -= 1.0; }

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
        }

        if self.walking {
            self.walk_phase += dt * 8.4 * walk_speed_factor;
        }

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
                    p.size = 0.24 + (p.y - 3.0).max(0.0) * 0.08;
                    if p.y > 7.4 {
                        p.y = 3.0;
                        p.x = -10.8;
                        p.z = -0.8;
                        p.size = 0.24;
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

    pub fn lights(&self) -> ([[f32; 4]; 8], [[f32; 3]; 8]) {
        let flick = 1.0 + (self.time * 9.5).sin() * 0.05 + (self.time * 15.1).cos() * 0.03;
        let warm = [1.0, 0.72, 0.34];
        let gold = [1.0, 0.84, 0.42];
        match self.map {
            MapId::Village => (
                [
                    [self.baker_x - 0.18, 0.85, self.baker_z + 0.18, 0.90 * flick],
                    [-0.35, 0.55, -0.45, 0.92 + self.sigil_pulse * 0.65],
                    [0.75, 2.05, -3.45, 0.78 * (1.0 + (self.time * 6.0).sin() * 0.03)],
                    [-9.65, 1.15, -0.75, (1.28 + self.oven_flare * 0.65) * flick],
                    [-8.6, 1.45, 3.6, 0.76 * flick],
                    [10.1, 1.95, -3.5, 0.98 + (self.time * 3.1).sin() * 0.14],
                    [10.35, 1.45, 0.95, 0.85],
                    [0.2, 2.0, 7.6, 0.85 * flick],
                ],
                [
                    warm,
                    gold,
                    warm,
                    [1.0, 0.58, 0.26],
                    gold,
                    MOD_COLORS[6],
                    MOD_COLORS[1],
                    [1.0, 0.64, 0.36],
                ],
            ),
            MapId::Library => (
                [
                    [self.baker_x - 0.18, 0.85, self.baker_z + 0.18, 0.86 * flick],
                    [-4.6, 2.2, -3.2, 0.82],
                    [4.6, 2.2, -3.2, 0.82],
                    [-4.6, 2.2, 2.4, 0.82],
                    [4.6, 2.2, 2.4, 0.82],
                    [0.0, 2.1, -3.8, 0.98 * flick],
                    [0.0, 1.2, 6.4, 0.80],
                    [0.0, 3.4, -5.2, 0.75],
                ],
                [
                    warm,
                    FAMILY_COLORS[1],
                    FAMILY_COLORS[7],
                    FAMILY_COLORS[4],
                    FAMILY_COLORS[9],
                    gold,
                    warm,
                    [0.98, 0.86, 0.60],
                ],
            ),
        }
    }
}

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

pub fn camera_focus_for(state: &WorldState, aspect: f32) -> ([f32; 3], f32, f32) {
    let half_h = if aspect < 0.9 { 5.45 } else { 5.65 };
    let half_w = half_h * aspect.max(0.55);
    let shift_y = match state.map {
        MapId::Village => 0.95,
        MapId::Library => 1.15,
    };
    ([state.cam_x, shift_y, state.cam_z], half_w, half_h)
}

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
fn ground_decal(
    out: &mut Vec<f32>,
    cx: f32,
    y: f32,
    cz: f32,
    rx: f32,
    rz: f32,
    uv: UvRect,
    tint: [f32; 3],
    emissive: f32,
    puddle: f32,
) {
    quad(
        out,
        [cx - rx, y, cz + rz],
        [cx + rx, y, cz + rz],
        [cx + rx, y, cz - rz],
        [cx - rx, y, cz - rz],
        uv,
        tint,
        emissive,
        puddle,
    );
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

fn shadow(out: &mut Vec<f32>, cx: f32, cz: f32, rx: f32, rz: f32, mirror_pass: bool) {
    if !mirror_pass {
        ground_decal(out, cx, 0.014, cz, rx, rz, UV_SHADOW, [1.0, 1.0, 1.0], 0.0, 0.0);
    }
}

fn emit_baker(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    shadow(out, state.baker_x, state.baker_z, 0.65, 0.42, mirror_pass);
    let frame = if state.walking {
        1 + ((state.walk_phase as u8) % 2)
    } else {
        0
    };
    let uv = uv_baker(state.outfit, frame);
    let hop = if state.walking {
        state.walk_phase.sin().abs() * 0.11
    } else {
        (state.time * 2.6).sin() * 0.02
    };
    // Generated Baker-Mage faces 3/4 front-left by default; flip horizontally when walking right.
    billboard(
        out,
        state.baker_x,
        0.025 + hop,
        state.baker_z,
        1.78,
        1.78,
        uv,
        state.facing_right,
        y_sign,
        [1.03, 1.0, 0.97],
        0.10,
    );

    if !mirror_pass && state.burst_timer > 0.0 {
        let p = 1.0 - state.burst_timer;
        for i in 0..8u32 {
            let a = i as f32 * std::f32::consts::TAU / 8.0 + p * 3.0;
            let r = 0.45 + p * 1.1;
            let sx = state.baker_x + a.cos() * r;
            let sz = state.baker_z + a.sin() * r;
            let sy = 0.4 + p * 1.35 + (i % 2) as f32 * 0.25;
            let sz_s = 0.36 * state.burst_timer.min(1.0);
            billboard(out, sx, sy, sz, sz_s, sz_s, UV_STAR_STAMP, false, 1.0, [1.25, 1.15, 0.85], 1.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_npc(
    out: &mut Vec<f32>,
    time: f32,
    cx: f32,
    cz: f32,
    npc: NpcId,
    flip_x: bool,
    marker_uv: UvRect,
    y_sign: f32,
    mirror_pass: bool,
) {
    shadow(out, cx, cz, 0.65, 0.42, mirror_pass);
    let breathe = (time * 2.2 + cx * 0.7).sin() * 0.02;
    billboard(
        out,
        cx,
        0.025 + breathe,
        cz,
        1.82,
        1.82,
        uv_npc(npc),
        flip_x,
        y_sign,
        [1.02, 1.0, 0.98],
        0.08,
    );
    if !mirror_pass {
        let bob = (time * 3.2 + cz).sin() * 0.06;
        billboard(out, cx, 1.88 + bob, cz, 0.56, 0.56, marker_uv, false, 1.0, [1.14, 1.1, 0.98], 0.82);
    }
}

fn build_village(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    if !mirror_pass {
        // 2x2 world-unit seamless GBA tiles for calm, low-repetition stone paving!
        for tz in -5..=6 {
            for tx in -8..=7 {
                let x0 = tx as f32 * 2.0;
                let z0 = tz as f32 * 2.0;
                let cx = x0 + 1.0;
                let cz = z0 + 1.0;
                let in_plaza = (-4.8..=4.8).contains(&cx) && (-4.8..=4.8).contains(&cz);
                let in_hearth = (-13.2..=-4.6).contains(&cx) && (-4.6..=5.4).contains(&cz);
                let in_forge = (4.6..=13.4).contains(&cx) && (-5.4..=4.6).contains(&cz);
                let in_garden = (-6.2..=6.4).contains(&cx) && (4.6..=10.8).contains(&cz);
                let paved = in_plaza || in_hearth || in_forge || in_garden;
                let uv = if !paved {
                    UV_GRASS
                } else if in_forge && cx >= 7.0 && cz <= 2.4 {
                    UV_FORGE_SLATE
                } else {
                    UV_COBBLE
                };
                let tint = if !paved {
                    [0.92, 0.94, 0.88]
                } else {
                    [0.98, 0.96, 1.0]
                };
                quad(out, [x0, 0.0, z0 + 2.0], [x0 + 2.0, 0.0, z0 + 2.0], [x0 + 2.0, 0.0, z0], [x0, 0.0, z0], uv, tint, 0.0, 0.0);
            }
        }

        // Hand-placed organic wet puddles with planar mirror reflection pass!
        for (px, pz, rx, rz) in [
            (2.4, -2.0, 1.15, 0.78),
            (2.8, 2.3, 1.05, 0.72),
            (-2.6, 2.8, 1.1, 0.75),
            (-7.2, -1.8, 1.0, 0.68),
            (1.6, 6.4, 1.1, 0.72),
        ] {
            ground_decal(out, px, 0.011, pz, rx, rz, UV_PUDDLE, [1.0, 1.0, 1.0], 0.0, 1.0);
        }

        // Luminous Golden "The Crumb" floor sigil
        let pulse = 0.92 + (state.time * 2.2).sin() * 0.10 + state.sigil_pulse * 0.65;
        ground_decal(
            out,
            -0.35,
            0.02,
            -0.45,
            2.25,
            2.25,
            UV_CRUMB_SIGIL,
            [1.08 * pulse.min(1.45), 0.98 * pulse.min(1.38), 0.82],
            0.96,
            0.0,
        );
    }

    // --- 1. Central Hero Atelier Bakery Cottage (flipped so door & windows face down-left!) ---
    shadow(out, 0.75, -4.6, 4.7, 1.8, mirror_pass);
    billboard(out, 0.75, 0.0, -5.25, 9.8, 7.84, UV_COTTAGE, true, y_sign, [1.02, 0.99, 0.96], 0.16);

    // --- 2. West: Hearth & Oven Square + Guild Install Desk ---
    shadow(out, -10.7, -0.7, 2.1, 1.3, mirror_pass);
    billboard(out, -10.7, 0.0, -0.75, 4.2, 4.2, UV_OVEN, false, y_sign, [1.03, 0.98, 0.94], 0.24);

    shadow(out, -10.2, -3.2, 1.4, 0.7, mirror_pass);
    billboard(out, -10.2, 0.0, -3.2, 2.7, 2.7, UV_NOTICE_BOARD, false, y_sign, [1.02, 0.99, 0.96], 0.08);

    shadow(out, -8.6, 3.85, 1.1, 0.7, mirror_pass);
    billboard(out, -8.6, 0.0, 3.85, 2.15, 2.62, UV_SCROLL_STAND, false, y_sign, [1.06, 1.02, 0.96], 0.28);

    shadow(out, -8.8, 1.25, 0.72, 0.45, mirror_pass);
    billboard(out, -8.8, 0.0, 1.25, 1.45, 1.9, UV_BREAD_BARREL, false, y_sign, [1.0, 0.98, 0.95], 0.05);

    shadow(out, -11.3, 2.55, 0.7, 0.45, mirror_pass);
    billboard(out, -11.3, 0.0, 2.55, 1.35, 1.76, UV_EASEL, false, y_sign, [1.0, 0.98, 0.95], 0.05);

    // --- 3. East: Clockwork Mod Forge & 7 Glowing Rune Pedestals ---
    shadow(out, 10.1, -4.4, 2.2, 0.8, mirror_pass);
    billboard(out, 10.1, 0.0, -4.4, 4.4, 2.94, UV_GOAL_ARCH, false, y_sign, [1.06, 1.02, 0.96], 0.36);

    shadow(out, 6.2, -2.5, 0.7, 0.45, mirror_pass);
    billboard(out, 6.2, 0.0, -2.5, 1.45, 1.45, UV_ANVIL, false, y_sign, [1.0, 1.0, 1.02], 0.06);

    for (i, c) in MOD_COLORS.iter().enumerate() {
        let (mx, mz, _, _) = mod_pos(i);
        let ph = if i == 6 { 1.85 } else { 1.48 };
        let pw = ph * (64.0 / 84.0);
        shadow(out, mx, mz, 0.75, 0.52, mirror_pass);
        billboard(out, mx, 0.02, mz, pw, ph, UV_MOD_PEDESTAL, false, y_sign, [1.0, 1.0, 1.02], 0.14);
        let bob = (state.time * 2.8 + i as f32 * 0.9).sin() * 0.08;
        billboard(
            out,
            mx,
            ph * 0.88 + bob,
            mz,
            0.78,
            1.1,
            UV_CRYSTAL,
            false,
            y_sign,
            [c[0] * 1.25, c[1] * 1.25, c[2] * 1.25],
            0.94,
        );
    }

    // --- 4. South: Excuses Garden & Wardrobe Chest ---
    shadow(out, 0.2, 8.75, 1.45, 0.7, mirror_pass);
    billboard(out, 0.2, 0.0, 8.75, 2.85, 2.85, UV_EXCUSES_BOARD, false, y_sign, [1.05, 0.98, 0.95], 0.10);

    shadow(out, -3.9, 7.65, 0.85, 0.55, mirror_pass);
    billboard(out, -3.9, 0.0, 7.65, 1.65, 1.54, UV_CHEST, false, y_sign, [1.02, 1.0, 0.96], 0.08);

    for fx in [-5.6, -3.8, -2.0, 2.4, 4.2, 6.0] {
        shadow(out, fx, 10.65, 1.0, 0.28, mirror_pass);
        quad(out, [fx - 0.9, 0.0, 10.6], [fx + 0.9, 0.0, 10.6], [fx + 0.9, 1.08 * y_sign, 10.6], [fx - 0.9, 1.08 * y_sign, 10.6], UV_FENCE, [1.0, 0.96, 0.92], 0.0, 0.0);
    }

    // --- 5. Crossroads Signpost, Hanging Lanterns, Bushes & Autumn Maples ---
    shadow(out, 3.7, 3.6, 0.65, 0.42, mirror_pass);
    billboard(out, 3.7, 0.0, 3.6, 1.42, 2.13, UV_SIGNPOST, false, y_sign, [1.02, 0.99, 0.96], 0.06);

    let l_sway = (state.time * 2.0).sin() * 0.025;
    for (lx, ly, lz) in [
        (-5.2, 1.45, 3.4),
        (5.4, 1.45, 3.4),
        (-2.2, 1.45, 7.6),
        (4.4, 1.45, 7.6),
    ] {
        billboard(out, lx + l_sway, ly, lz, 0.92, 1.46, UV_LANTERN, false, y_sign, [1.14, 1.08, 0.96], 0.85);
    }

    let trees = [
        (-6.8, -5.8, 4.7, 5.15, UV_MAPLE_A),
        (-13.0, -4.6, 4.4, 4.82, UV_MAPLE_B),
        (-13.5, 4.6, 4.2, 4.60, UV_MAPLE_A),
        (6.8, -5.8, 4.9, 5.38, UV_MAPLE_B),
        (13.8, -3.6, 4.4, 4.82, UV_MAPLE_A),
        (14.3, 4.8, 4.0, 4.38, UV_MAPLE_B),
        (-7.6, 10.0, 4.1, 4.50, UV_MAPLE_B),
        (7.8, 10.8, 4.2, 4.60, UV_MAPLE_A),
    ];
    for (tx, tz, w, h, uv) in trees {
        shadow(out, tx, tz, w * 0.34, w * 0.22, mirror_pass);
        billboard(out, tx, 0.0, tz, w, h, uv, false, y_sign, [0.99, 0.97, 0.95], 0.0);
    }
    shadow(out, -5.1, 6.2, 0.85, 0.55, mirror_pass);
    billboard(out, -5.1, 0.0, 6.2, 1.85, 1.5, UV_BUSH, false, y_sign, [1.0, 0.98, 0.95], 0.0);
    shadow(out, 5.1, 6.2, 0.85, 0.55, mirror_pass);
    billboard(out, 5.1, 0.0, 6.2, 1.85, 1.5, UV_BUSH, true, y_sign, [1.0, 0.98, 0.95], 0.0);

    // --- 6. Mochi the Cat + All 5 Unique GBA NPCs ---
    shadow(out, 2.25, 0.95, 0.62, 0.38, mirror_pass);
    let cat_uv = if ((state.time * 1.4) as u32) % 2 == 0 { UV_CAT_A } else { UV_CAT_B };
    billboard(out, 2.25, 0.02, 0.95, 1.24, 0.96, cat_uv, false, y_sign, [1.02, 1.0, 0.96], 0.05);
    if !mirror_pass && state.heart_timer > 0.0 {
        let hy = 0.95 + (2.8 - state.heart_timer) * 0.25;
        billboard(out, 2.25, hy, 0.95, 0.68, 0.68, UV_HEART, false, 1.0, [1.2, 1.06, 1.1], 0.88);
    }

    emit_npc(out, state.time, -2.1, -2.4, NpcId::Master, true, UV_EXCLAIM, y_sign, mirror_pass);
    emit_npc(out, state.time, -7.5, -0.2, NpcId::Pip, true, UV_TALK, y_sign, mirror_pass);
    emit_npc(out, state.time, 6.3, 1.6, NpcId::Cog, false, UV_EXCLAIM, y_sign, mirror_pass);
    emit_npc(out, state.time, 2.8, 7.5, NpcId::Karen, false, UV_TALK, y_sign, mirror_pass);

    // --- 7. Player Baker-Mage ---
    emit_baker(state, y_sign, mirror_pass, out);

    // --- 8. Ambient Particles ---
    if !mirror_pass {
        for p in &state.particles {
            match p.kind {
                0 => billboard(out, p.x, p.y, p.z, p.size, p.size, UV_LEAF, p.phase.sin() > 0.0, 1.0, [1.0, 0.94, 0.88], 0.08),
                1 => billboard(out, p.x, p.y, p.z, p.size, p.size, UV_SMOKE, false, 1.0, [0.95, 0.92, 0.96], 0.05),
                _ => {
                    let tw = 0.7 + (state.time * 4.2 + p.phase).sin() * 0.3;
                    billboard(out, p.x, p.y, p.z, p.size * tw, p.size * tw, UV_SPARK, false, 1.0, [1.25, 1.15, 0.88], 1.0);
                }
            }
        }
    }
}

fn build_library(state: &WorldState, y_sign: f32, mirror_pass: bool, out: &mut Vec<f32>) {
    if !mirror_pass {
        // 2x2 world-unit warm herringbone oak parquet + symmetric burgundy filigree runner!
        for tz in -3..=3 {
            for tx in -5..=4 {
                let x0 = tx as f32 * 2.0;
                let z0 = tz as f32 * 2.0;
                let is_runner = (-1..=0).contains(&tx) && (-1..=3).contains(&tz);
                let is_cross = (-2..=1).contains(&tx) && tz == -1;
                let uv = if is_runner || is_cross {
                    UV_CARPET
                } else {
                    UV_WOOD_FLOOR
                };
                quad(out, [x0, 0.0, z0 + 2.0], [x0 + 2.0, 0.0, z0 + 2.0], [x0 + 2.0, 0.0, z0], [x0, 0.0, z0], uv, [0.98, 0.96, 0.94], 0.0, 0.0);
            }
        }
        // Glowing Exit Welcome Mat leading back out to the courtyard!
        ground_decal(out, 0.0, 0.018, 6.85, 0.95, 0.75, UV_EXIT_MAT, [1.08, 1.04, 0.96], 0.45, 0.0);
    }

    // Paneled dark oak north & west interior walls
    for wx in [-8.0, -4.0, 0.0, 4.0, 8.0] {
        quad(out, [wx - 2.0, 0.0, -5.65], [wx + 2.0, 0.0, -5.65], [wx + 2.0, 4.2 * y_sign, -5.65], [wx - 2.0, 4.2 * y_sign, -5.65], UV_TIMBER_WALL, [0.96, 0.92, 0.90], 0.0, 0.0);
    }
    for wz in [-4.0, 0.0, 4.0] {
        quad(out, [-9.55, 0.0, wz + 2.0], [-9.55, 0.0, wz - 2.0], [-9.55, 4.2 * y_sign, wz - 2.0], [-9.55, 4.2 * y_sign, wz + 2.0], UV_TIMBER_WALL, [0.85, 0.80, 0.80], 0.0, 0.0);
    }

    // Glowing gothic arched stained-glass windows along north wall
    let win_glow = 0.94 + (state.time * 1.4).sin() * 0.05;
    for wx in [-6.8, -3.4, 0.0, 3.4, 6.8] {
        billboard(out, wx, 0.95, -5.35, 1.85, 2.6, UV_STAINED_GLASS, false, y_sign, [1.08 * win_glow, 1.04 * win_glow, 0.98], 0.82);
    }

    // Central Archivist Oak Reading Desk + Archivist Sage (clean sightline to Sage's face!)
    shadow(out, 0.0, -2.6, 1.45, 0.65, mirror_pass);
    billboard(out, 0.0, 0.0, -2.6, 2.55, 1.89, UV_DESK, false, y_sign, [1.02, 0.99, 0.96], 0.14);
    emit_npc(out, state.time, -0.1, -4.35, NpcId::Sage, false, UV_TALK, y_sign, mirror_pass);

    // All 12 Family Arcane Bookshelves crowned with glowing family-colored crystals!
    for (i, c) in FAMILY_COLORS.iter().enumerate() {
        let (sx, sz, _, _) = shelf_pos(i);
        let flip = i < 6; // West wing faces right into the aisle; East wing faces left!
        shadow(out, sx, sz, 1.2, 0.65, mirror_pass);
        billboard(out, sx, 0.0, sz, 2.38, 2.90, UV_BOOKSHELF, flip, y_sign, [1.0, 0.98, 0.96], 0.12);
        let bob = (state.time * 2.5 + i as f32 * 0.65).sin() * 0.08;
        billboard(
            out,
            sx,
            2.76 + bob,
            sz,
            0.66,
            0.94,
            UV_CRYSTAL,
            false,
            y_sign,
            [c[0] * 1.25, c[1] * 1.25, c[2] * 1.25],
            0.96,
        );
    }

    // Ornate sculpted brass floor candelabra
    for (cx, cz) in [(-2.8, -4.5), (2.8, -4.5), (-2.8, 3.2), (2.8, 3.2)] {
        shadow(out, cx, cz, 0.55, 0.35, mirror_pass);
        billboard(out, cx, 0.0, cz, 1.26, 1.84, UV_CANDELABRA, false, y_sign, [1.14, 1.08, 0.96], 0.72);
    }

    // Player Baker-Mage
    emit_baker(state, y_sign, mirror_pass, out);

    // Gentle drifting golden library dust motes
    if !mirror_pass {
        for p in state.particles.iter().filter(|p| p.kind == 2) {
            let tw = 0.65 + (state.time * 3.8 + p.phase).sin() * 0.35;
            billboard(out, p.x * 0.8, p.y, p.z * 0.7, p.size * tw, p.size * tw, UV_SPARK, false, 1.0, [1.24, 1.16, 0.88], 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_and_project_round_trip_at_arbitrary_focus() {
        let mut s = WorldState::new(false, Outfit::Pumpkin);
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
        let mut s = WorldState::new(false, Outfit::Pumpkin);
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
        let mut s = WorldState::new(false, Outfit::Pumpkin);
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
        let mut s = WorldState::new(false, Outfit::Pumpkin);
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

#[cfg(test)]
mod joy_tests {
    use super::*;

    fn step_dist(joy: (f32, f32), dt: f32) -> (f32, f32, f32, bool) {
        let mut s = WorldState::new(false, Outfit::Pumpkin);
        // Place in open plaza away from obstacles.
        s.baker_x = -2.0;
        s.baker_z = 2.0;
        let (x0, z0) = (s.baker_x, s.baker_z);
        s.joy = joy;
        s.step(dt);
        let dx = s.baker_x - x0;
        let dz = s.baker_z - z0;
        (dx, dz, (dx * dx + dz * dz).sqrt(), s.facing_right)
    }

    #[test]
    fn full_stick_angles_move_isotropically() {
        let dt = 0.05;
        let expected = 3.9 * dt;
        let (dx_r, dz_r, dist_r, fr_r) = step_dist((1.0, 0.0), dt);
        assert!((dist_r - expected).abs() < 1e-3, "right dist={dist_r}");
        assert!(dx_r > 0.0 && dz_r < 0.0 && fr_r);

        let inv = std::f32::consts::FRAC_1_SQRT_2;
        let (dx_d, dz_d, dist_d, _) = step_dist((inv, -inv), dt);
        assert!((dist_d - expected).abs() < 1e-3, "diag dist={dist_d}");
        assert!(dx_d.abs() < 1e-3 && dz_d < 0.0);

        let (dx_a, dz_a, dist_a, _) = step_dist((0.9063, -0.4226), dt);
        assert!((dist_a - expected).abs() < 1e-3, "25deg dist={dist_a}");
        assert!(dx_a > 0.0 && dz_a < -dx_a.abs(), "dx={dx_a} dz={dz_a}");
    }

    #[test]
    fn half_stick_moves_half_distance_and_up_preserves_facing() {
        let dt = 0.05;
        let (_, _, full, _) = step_dist((1.0, 0.0), dt);
        let (_, _, half, _) = step_dist((0.5, 0.0), dt);
        assert!((half - full * 0.5).abs() < 1e-3, "half={half} full={full}");

        let mut s_right = WorldState::new(false, Outfit::Pumpkin);
        s_right.baker_x = -2.0;
        s_right.baker_z = 2.0;
        s_right.facing_right = true;
        s_right.joy = (0.0, -1.0);
        s_right.step(dt);
        assert!(s_right.facing_right);

        let mut s_left = WorldState::new(false, Outfit::Pumpkin);
        s_left.baker_x = -2.0;
        s_left.baker_z = 2.0;
        s_left.facing_right = false;
        s_left.joy = (0.0, -1.0);
        s_left.step(dt);
        assert!(!s_left.facing_right);
    }
}
