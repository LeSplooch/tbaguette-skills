//! Multi-pass WebGL2 HD-2D pixel renderer for the Cozy Autumn Lantern Courtyard:
//! - Pass 1: Planar reflection FBO (`y`-mirrored cottage windows, lanterns, fire, baker & trees).
//! - Pass 2: Pixel-snapped main isometric FBO (`GL_NEAREST`, 5 dynamic point lights, emissive
//!   glow, 4x4 Bayer ordered pixel dithering, puddle reflection lookup with 1px animated ripple).
//! - Pass 3: Sharp `GL_NEAREST` composite onto the viewport canvas + subtle warm amber bloom
//!   around emissive lanterns/windows/sigil + gentle autumn edge vignette.

use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as GL, WebGlBuffer, WebGlFramebuffer, WebGlProgram,
    WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::atlas::{ATLAS_SIZE, build_atlas};
use super::scene::{
    CAMERA_COS_P, CAMERA_RIGHT, CAMERA_SIN_P, FLOATS_PER_VERTEX, WorldState, build_geometry,
    camera_focus,
};

const SCENE_VS: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec3 a_tint;
layout(location = 3) in vec2 a_flags;

uniform vec3 u_focus;
uniform vec2 u_half;

out vec2 v_uv;
out vec3 v_tint;
out vec3 v_world;
out vec2 v_flags;

void main() {
    vec3 d = a_pos - u_focus;
    float s = 0.70710677;
    float sin_p = 0.50;
    float cos_p = 0.8660254;
    vec3 r = vec3(s, 0.0, -s);
    vec3 u = vec3(-s * sin_p, cos_p, -s * sin_p);
    vec3 l = vec3(-s * cos_p, -sin_p, -s * cos_p);

    float sx = dot(d, r) / u_half.x;
    float sy = dot(d, u) / u_half.y;
    // Nearer fragments (+X, +Y, +Z) map to smaller clip Z.
    float sz = dot(d, l) / 28.0;

    gl_Position = vec4(sx, sy, sz, 1.0);
    v_uv = a_uv;
    v_tint = a_tint;
    v_world = a_pos;
    v_flags = a_flags;
}
"#;

const SCENE_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
in vec3 v_tint;
in vec3 v_world;
in vec2 v_flags;

uniform sampler2D u_atlas;
uniform sampler2D u_mirror;
uniform vec2 u_scene_res;
uniform float u_time;
uniform float u_day;
uniform float u_mirror_pass;
uniform vec4 u_lights[5];

out vec4 out_color;

float bayer4(vec2 p) {
    int x = int(mod(floor(p.x), 4.0));
    int y = int(mod(floor(p.y), 4.0));
    int idx = y * 4 + x;
    int m[16] = int[16](
         0,  8,  2, 10,
        12,  4, 14,  6,
         3, 11,  1,  9,
        15,  7, 13,  5
    );
    return (float(m[idx]) / 16.0) - 0.5;
}

void main() {
    vec4 tex = texture(u_atlas, v_uv);
    if (tex.a < 0.25) discard;
    // Clip mirror pass below ground plane.
    if (u_mirror_pass > 0.5 && v_world.y > 0.02) discard;

    vec3 base = tex.rgb * v_tint;

    // Ambient shifts smoothly between moody autumn twilight and sunlit golden morning.
    vec3 amb_night = vec3(0.42, 0.38, 0.56);
    vec3 amb_day   = vec3(0.96, 0.90, 0.80);
    vec3 ambient = mix(amb_night, amb_day, u_day);

    // 5 dynamic warm point lights (hearth, baker lantern, 2 cottage lanterns, Crumb sigil).
    vec3 light_acc = vec3(0.0);
    for (int i = 0; i < 5; i++) {
        vec3 lp = u_lights[i].xyz;
        float li = u_lights[i].w;
        float dist = length(v_world - lp);
        float atten = li / (1.0 + dist * dist * 0.24);
        vec3 lcol = (i == 4) ? vec3(1.0, 0.78, 0.36) : vec3(1.0, 0.68, 0.30);
        light_acc += lcol * atten;
    }
    light_acc *= mix(1.0, 0.35, u_day);

    // Subtle 4x4 Bayer ordered pixel dithering across the twilight falloff.
    float dith = bayer4(gl_FragCoord.xy) * 0.048;
    float lum = clamp(max(max(light_acc.r, light_acc.g), light_acc.b) + dith, 0.0, 1.2);
    vec3 lit = base * (ambient + light_acc * 0.58 + vec3(0.04, 0.025, 0.01) * lum);
    lit = clamp(lit, 0.0, 1.08);

    // Blend live planar mirror reflection into wet cobblestone puddle tiles.
    if (u_mirror_pass < 0.5 && v_flags.y > 0.5) {
        vec2 suv = gl_FragCoord.xy / u_scene_res;
        float wave = floor(sin(gl_FragCoord.y * 0.65 + u_time * 3.8) * 1.4) / u_scene_res.x;
        vec4 refl = texture(u_mirror, vec2(clamp(suv.x + wave, 0.0, 1.0), suv.y));
        float dark_basin = 1.0 - smoothstep(0.18, 0.42, dot(tex.rgb, vec3(0.33)));
        if (refl.a > 0.5 && dark_basin > 0.35) {
            lit = mix(lit, refl.rgb * 0.92 + vec3(0.08, 0.06, 0.04), dark_basin * 0.72);
        } else {
            lit *= 0.88;
        }
    }

    // Emissive surfaces (windows, lanterns, hearth flame, Crumb sigil, potions) stay luminous.
    vec3 col = mix(lit, base * 1.24, clamp(v_flags.x, 0.0, 1.0));

    // Gentle twilight depth mist toward the back corner.
    float back = clamp((-v_world.x - v_world.z - 5.5) * 0.045, 0.0, 0.36);
    vec3 fog = mix(vec3(0.13, 0.10, 0.18), vec3(0.90, 0.80, 0.65), u_day);
    col = mix(col, fog, back);

    out_color = vec4(col, tex.a);
}
"#;

const COMP_VS: &str = r#"#version 300 es
precision highp float;
const vec2 POS[3] = vec2[3](vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
out vec2 v_uv;
void main() {
    vec2 p = POS[gl_VertexID];
    v_uv = p * 0.5 + 0.5;
    gl_Position = vec4(p, 0.0, 1.0);
}
"#;

const COMP_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
uniform sampler2D u_scene;
uniform vec2 u_scene_res;
uniform float u_day;
out vec4 out_color;

void main() {
    // Crisp nearest-neighbor scene sample.
    vec3 base = texture(u_scene, v_uv).rgb;

    // Subtle warm lantern bloom from bright emissive pixels (windows, lanterns, oven, sigil).
    vec2 tx = 1.0 / u_scene_res;
    vec3 bloom = vec3(0.0);
    for (int y = -2; y <= 2; y++) {
        for (int x = -2; x <= 2; x++) {
            vec3 s = texture(u_scene, clamp(v_uv + vec2(float(x), float(y)) * tx * 1.8, 0.0, 1.0)).rgb;
            float br = max(max(s.r, s.g), s.b);
            if (br > 0.82) {
                float w = 1.0 / (1.0 + float(x * x + y * y) * 0.45);
                bloom += s * (br - 0.80) * w;
            }
        }
    }
    vec3 col = base + bloom * mix(0.14, 0.05, u_day);

    // Subtle edge vignette so docked RPG frames sit cleanly over the world.
    vec2 d = v_uv - 0.5;
    float vig = 1.0 - dot(d, d) * mix(0.45, 0.16, u_day);
    col *= clamp(vig, 0.62, 1.0);

    out_color = vec4(col, 1.0);
}
"#;

pub struct Renderer {
    gl: GL,
    scene_prog: WebGlProgram,
    comp_prog: WebGlProgram,
    vao: WebGlVertexArrayObject,
    vbo: WebGlBuffer,
    empty_vao: WebGlVertexArrayObject,
    atlas_tex: WebGlTexture,
    mirror_fbo: WebGlFramebuffer,
    mirror_tex: WebGlTexture,
    scene_fbo: WebGlFramebuffer,
    scene_tex: WebGlTexture,
    scene_w: i32,
    scene_h: i32,
    u_focus: WebGlUniformLocation,
    u_half: WebGlUniformLocation,
    u_scene_res: WebGlUniformLocation,
    u_time: WebGlUniformLocation,
    u_day: WebGlUniformLocation,
    u_mirror_pass: WebGlUniformLocation,
    u_lights: [WebGlUniformLocation; 5],
    u_atlas: WebGlUniformLocation,
    u_mirror: WebGlUniformLocation,
    uc_scene: WebGlUniformLocation,
    uc_scene_res: WebGlUniformLocation,
    uc_day: WebGlUniformLocation,
    verts: Vec<f32>,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement) -> Option<Self> {
        let gl: GL = canvas
            .get_context("webgl2")
            .ok()??
            .dyn_into::<GL>()
            .ok()?;

        let scene_prog = link(&gl, SCENE_VS, SCENE_FS)?;
        let comp_prog = link(&gl, COMP_VS, COMP_FS)?;

        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(&vao));
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vbo));
        let stride = (FLOATS_PER_VERTEX * 4) as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_with_i32(1, 2, GL::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_with_i32(2, 3, GL::FLOAT, false, stride, 20);
        gl.enable_vertex_attrib_array(3);
        gl.vertex_attrib_pointer_with_i32(3, 2, GL::FLOAT, false, stride, 32);

        let empty_vao = gl.create_vertex_array()?;

        // Upload 256x256 procedural pixel-art atlas with crisp GL_NEAREST filtering.
        let atlas_tex = gl.create_texture()?;
        let pixels = build_atlas();
        gl.bind_texture(GL::TEXTURE_2D, Some(&atlas_tex));
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::NEAREST as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::NEAREST as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE as i32);
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            GL::TEXTURE_2D,
            0,
            GL::RGBA as i32,
            ATLAS_SIZE as i32,
            ATLAS_SIZE as i32,
            0,
            GL::RGBA,
            GL::UNSIGNED_BYTE,
            Some(&pixels),
        )
        .ok()?;

        let (scene_w, scene_h) = (480, 270);
        let (mirror_fbo, mirror_tex) = make_target(&gl, scene_w, scene_h)?;
        let (scene_fbo, scene_tex) = make_target(&gl, scene_w, scene_h)?;

        let u_focus = gl.get_uniform_location(&scene_prog, "u_focus")?;
        let u_half = gl.get_uniform_location(&scene_prog, "u_half")?;
        let u_scene_res = gl.get_uniform_location(&scene_prog, "u_scene_res")?;
        let u_time = gl.get_uniform_location(&scene_prog, "u_time")?;
        let u_day = gl.get_uniform_location(&scene_prog, "u_day")?;
        let u_mirror_pass = gl.get_uniform_location(&scene_prog, "u_mirror_pass")?;
        let u_atlas = gl.get_uniform_location(&scene_prog, "u_atlas")?;
        let u_mirror = gl.get_uniform_location(&scene_prog, "u_mirror")?;
        let u_lights = [
            gl.get_uniform_location(&scene_prog, "u_lights[0]")?,
            gl.get_uniform_location(&scene_prog, "u_lights[1]")?,
            gl.get_uniform_location(&scene_prog, "u_lights[2]")?,
            gl.get_uniform_location(&scene_prog, "u_lights[3]")?,
            gl.get_uniform_location(&scene_prog, "u_lights[4]")?,
        ];

        let uc_scene = gl.get_uniform_location(&comp_prog, "u_scene")?;
        let uc_scene_res = gl.get_uniform_location(&comp_prog, "u_scene_res")?;
        let uc_day = gl.get_uniform_location(&comp_prog, "u_day")?;

        // Keep compiler aware of exported constants used forPicking agreement.
        let _ = (CAMERA_RIGHT, CAMERA_SIN_P, CAMERA_COS_P);

        Some(Self {
            gl,
            scene_prog,
            comp_prog,
            vao,
            vbo,
            empty_vao,
            atlas_tex,
            mirror_fbo,
            mirror_tex,
            scene_fbo,
            scene_tex,
            scene_w,
            scene_h,
            u_focus,
            u_half,
            u_scene_res,
            u_time,
            u_day,
            u_mirror_pass,
            u_lights,
            u_atlas,
            u_mirror,
            uc_scene,
            uc_scene_res,
            uc_day,
            verts: Vec::with_capacity(12_000),
        })
    }

    pub fn resize_targets(&mut self, view_w: i32, view_h: i32) {
        let aspect = (view_w as f32 / view_h.max(1) as f32).clamp(0.6, 2.6);
        let target_h = if view_w < 640 { 220 } else { 270 };
        let target_w = ((target_h as f32 * aspect).round() as i32).clamp(180, 640);
        if target_w == self.scene_w && target_h == self.scene_h {
            return;
        }
        self.scene_w = target_w;
        self.scene_h = target_h;
        if let (Some((mf, mt)), Some((sf, st))) = (
            make_target(&self.gl, target_w, target_h),
            make_target(&self.gl, target_w, target_h),
        ) {
            self.gl.delete_framebuffer(Some(&self.mirror_fbo));
            self.gl.delete_texture(Some(&self.mirror_tex));
            self.gl.delete_framebuffer(Some(&self.scene_fbo));
            self.gl.delete_texture(Some(&self.scene_tex));
            self.mirror_fbo = mf;
            self.mirror_tex = mt;
            self.scene_fbo = sf;
            self.scene_tex = st;
        }
    }

    pub fn draw(&mut self, state: &WorldState, view_w: i32, view_h: i32) {
        self.resize_targets(view_w, view_h);
        let gl = &self.gl;
        let aspect = self.scene_w as f32 / self.scene_h.max(1) as f32;
        let (focus, half_w, half_h) = camera_focus(aspect);
        let lights = state.lights();
        let d = state.day_blend;

        gl.enable(GL::DEPTH_TEST);
        gl.depth_func(GL::LESS);
        gl.disable(GL::CULL_FACE);
        gl.enable(GL::BLEND);
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);

        gl.use_program(Some(&self.scene_prog));
        gl.bind_vertex_array(Some(&self.vao));
        gl.uniform3f(Some(&self.u_focus), focus[0], focus[1], focus[2]);
        gl.uniform2f(Some(&self.u_half), half_w, half_h);
        gl.uniform2f(Some(&self.u_scene_res), self.scene_w as f32, self.scene_h as f32);
        gl.uniform1f(Some(&self.u_time), state.time);
        gl.uniform1f(Some(&self.u_day), d);
        for (i, l) in lights.iter().enumerate() {
            gl.uniform4f(Some(&self.u_lights[i]), l[0], l[1], l[2], l[3]);
        }

        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.atlas_tex));
        gl.uniform1i(Some(&self.u_atlas), 0);

        // Pass 1: Planar reflection pass (mirrored across y = 0).
        build_geometry(state, true, &mut self.verts);
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&self.mirror_fbo));
        gl.viewport(0, 0, self.scene_w, self.scene_h);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);
        gl.uniform1f(Some(&self.u_mirror_pass), 1.0);
        upload_and_draw(gl, &self.vbo, &self.verts);

        // Pass 2: Main pixel-snapped HD-2D isometric scene.
        build_geometry(state, false, &mut self.verts);
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&self.scene_fbo));
        gl.viewport(0, 0, self.scene_w, self.scene_h);
        let bg_r = lerp(0.095, 0.89, d);
        let bg_g = lerp(0.072, 0.78, d);
        let bg_b = lerp(0.135, 0.62, d);
        gl.clear_color(bg_r, bg_g, bg_b, 1.0);
        gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);
        gl.uniform1f(Some(&self.u_mirror_pass), 0.0);
        gl.active_texture(GL::TEXTURE1);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.mirror_tex));
        gl.uniform1i(Some(&self.u_mirror), 1);
        upload_and_draw(gl, &self.vbo, &self.verts);

        // Pass 3: Crisp GL_NEAREST upscale + warm lantern bloom + vignette.
        gl.bind_framebuffer(GL::FRAMEBUFFER, None);
        gl.viewport(0, 0, view_w.max(1), view_h.max(1));
        gl.disable(GL::DEPTH_TEST);
        gl.disable(GL::BLEND);
        gl.use_program(Some(&self.comp_prog));
        gl.bind_vertex_array(Some(&self.empty_vao));
        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.scene_tex));
        gl.uniform1i(Some(&self.uc_scene), 0);
        gl.uniform2f(Some(&self.uc_scene_res), self.scene_w as f32, self.scene_h as f32);
        gl.uniform1f(Some(&self.uc_day), d);
        gl.draw_arrays(GL::TRIANGLES, 0, 3);
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn upload_and_draw(gl: &GL, vbo: &WebGlBuffer, verts: &[f32]) {
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(vbo));
    // SAFETY: slice borrows `verts` for the synchronous duration of `buffer_data`.
    unsafe {
        let view = js_sys::Float32Array::view(verts);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::DYNAMIC_DRAW);
    }
    let count = (verts.len() / FLOATS_PER_VERTEX) as i32;
    gl.draw_arrays(GL::TRIANGLES, 0, count);
}

fn make_target(gl: &GL, w: i32, h: i32) -> Option<(WebGlFramebuffer, WebGlTexture)> {
    let fbo = gl.create_framebuffer()?;
    let tex = gl.create_texture()?;
    gl.bind_texture(GL::TEXTURE_2D, Some(&tex));
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::NEAREST as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::NEAREST as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE as i32);
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        GL::TEXTURE_2D,
        0,
        GL::RGBA as i32,
        w,
        h,
        0,
        GL::RGBA,
        GL::UNSIGNED_BYTE,
        None,
    )
    .ok()?;

    let rbo = gl.create_renderbuffer()?;
    gl.bind_renderbuffer(GL::RENDERBUFFER, Some(&rbo));
    gl.renderbuffer_storage(GL::RENDERBUFFER, GL::DEPTH_COMPONENT16, w, h);

    gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&fbo));
    gl.framebuffer_texture_2d(
        GL::FRAMEBUFFER,
        GL::COLOR_ATTACHMENT0,
        GL::TEXTURE_2D,
        Some(&tex),
        0,
    );
    gl.framebuffer_renderbuffer(
        GL::FRAMEBUFFER,
        GL::DEPTH_ATTACHMENT,
        GL::RENDERBUFFER,
        Some(&rbo),
    );
    gl.bind_framebuffer(GL::FRAMEBUFFER, None);
    Some((fbo, tex))
}

fn compile(gl: &GL, kind: u32, src: &str) -> Option<WebGlShader> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, GL::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Some(shader)
    } else {
        if let Some(log) = gl.get_shader_info_log(&shader) {
            web_sys::console::error_1(&log.into());
        }
        gl.delete_shader(Some(&shader));
        None
    }
}

fn link(gl: &GL, vs_src: &str, fs_src: &str) -> Option<WebGlProgram> {
    let vs = compile(gl, GL::VERTEX_SHADER, vs_src)?;
    let fs = compile(gl, GL::FRAGMENT_SHADER, fs_src)?;
    let prog = gl.create_program()?;
    gl.attach_shader(&prog, &vs);
    gl.attach_shader(&prog, &fs);
    gl.link_program(&prog);
    gl.delete_shader(Some(&vs));
    gl.delete_shader(Some(&fs));
    if gl.get_program_parameter(&prog, GL::LINK_STATUS).as_bool().unwrap_or(false) {
        Some(prog)
    } else {
        if let Some(log) = gl.get_program_info_log(&prog) {
            web_sys::console::error_1(&log.into());
        }
        gl.delete_program(Some(&prog));
        None
    }
}
