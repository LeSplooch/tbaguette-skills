//! Browser wiring for the interactive Cozy Autumn Lantern Courtyard:
//! - Safe keyboard & click-to-walk input handling (never hijacks inputs/modals/compose keys).
//! - Optional 16-bit SNES/GBA Web Audio chiptune SFX (off by default until user clicks `[SFX]`).
//! - Explore mode (`[data-courtyard-explore]`) hiding the docked HUD so the whole courtyard opens.
//! - Live theme syncing (`data-theme="flour"` smoothly brightens to Golden Autumn Morning).
//! - Clean `prefers-reduced-motion: reduce` support (renders crisp static frame, no idle loop).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    AudioContext, Document, Element, HtmlButtonElement, HtmlCanvasElement, HtmlElement,
    KeyboardEvent, OscillatorType, PointerEvent,
};

use crate::dom::{self, document, on_theme, prefers_reduced_motion, window};

mod atlas;
mod gl;
mod scene;

use gl::Renderer;
use scene::{Landmark, WorldState, camera_focus, pick_ground};

const SFX_STORAGE_KEY: &str = "tbaguette-sfx";

struct App {
    canvas: HtmlCanvasElement,
    renderer: Renderer,
    state: WorldState,
    reduced: bool,
    sfx_on: bool,
    audio: Option<AudioContext>,
    toast: Option<HtmlElement>,
    toast_timer: f32,
    last_ts: f64,
    raf: Option<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>,
}

impl App {
    fn render_once(&mut self) {
        let rect = self.canvas.get_bounding_client_rect();
        let w = (rect.width().round() as i32).max(1);
        let h = (rect.height().round() as i32).max(1);
        if self.canvas.width() as i32 != w || self.canvas.height() as i32 != h {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
        }
        self.renderer.draw(&self.state, w, h);
    }

    fn show_toast(&mut self, text: &str) {
        if let Some(el) = &self.toast {
            el.set_text_content(Some(text));
            let _ = el.remove_attribute("hidden");
            self.toast_timer = 4.2;
        }
    }

    fn play_blip(&mut self, freq_hz: f32, dur_s: f64, wave: OscillatorType, vol: f32) {
        if !self.sfx_on {
            return;
        }
        if self.audio.is_none() {
            self.audio = AudioContext::new().ok();
        }
        let Some(ctx) = self.audio.as_ref() else {
            return;
        };
        let _ = ctx.resume();
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(wave);
        let now = ctx.current_time();
        let _ = osc.frequency().set_value_at_time(freq_hz, now);
        let _ = gain.gain().set_value_at_time(vol, now);
        let _ = gain.gain().exponential_ramp_to_value_at_time(0.001, now + dur_s);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + dur_s + 0.02);
    }

    fn play_landmark(&mut self, lm: Landmark) {
        match lm {
            Landmark::Cat => {
                self.play_blip(523.25, 0.14, OscillatorType::Triangle, 0.08);
                self.play_blip(659.25, 0.18, OscillatorType::Triangle, 0.07);
                self.show_toast("Prrr... the courtyard cat dreams of golden commits.");
            }
            Landmark::Oven => {
                self.play_blip(261.63, 0.14, OscillatorType::Square, 0.05);
                self.play_blip(392.00, 0.22, OscillatorType::Triangle, 0.07);
                self.show_toast("Fresh from the oven! Scroll down for the latest baked skills.");
            }
            Landmark::Sigil => {
                self.play_blip(440.0, 0.18, OscillatorType::Triangle, 0.07);
                self.play_blip(554.37, 0.22, OscillatorType::Triangle, 0.07);
                self.show_toast("The Crumb hums softly — click Graph to wander all 104 skills.");
            }
            Landmark::Bookshelf => {
                self.play_blip(349.23, 0.12, OscillatorType::Square, 0.05);
                self.show_toast("Grimoire shelves: 104 skills across 12 families below.");
            }
            Landmark::Door => {
                self.play_blip(293.66, 0.12, OscillatorType::Triangle, 0.06);
                self.show_toast("Inside the Atelier: check Mods or Getting started above.");
            }
        }
    }
}

fn is_flour_theme(doc: &Document) -> bool {
    doc.document_element()
        .and_then(|el| el.get_attribute("data-theme"))
        .is_some_and(|v| v == "flour")
}

fn input_owns_keys(doc: &Document) -> bool {
    let Some(el) = doc.active_element() else {
        return false;
    };
    let tag = el.tag_name();
    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
        return true;
    }
    if el.has_attribute("contenteditable") {
        return true;
    }
    doc.query_selector("dialog[open]").ok().flatten().is_some()
}

fn load_sfx_pref() -> bool {
    window()
        .ok()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(SFX_STORAGE_KEY).ok().flatten())
        .is_some_and(|v| v == "on")
}

fn save_sfx_pref(on: bool) {
    if let Ok(w) = window()
        && let Ok(Some(s)) = w.local_storage()
    {
        let _ = s.set_item(SFX_STORAGE_KEY, if on { "on" } else { "off" });
    }
}

fn update_sfx_btn(btn: &HtmlButtonElement, on: bool) {
    btn.set_text_content(Some(if on { "SFX: ON" } else { "SFX: OFF" }));
    let _ = btn.set_attribute("aria-pressed", if on { "true" } else { "false" });
}

fn scroll_to_id(doc: &Document, id: &str) {
    if let Some(el) = doc.get_element_by_id(id) {
        let opts = web_sys::ScrollIntoViewOptions::new();
        opts.set_behavior(if prefers_reduced_motion() {
            web_sys::ScrollBehavior::Auto
        } else {
            web_sys::ScrollBehavior::Smooth
        });
        el.scroll_into_view_with_scroll_into_view_options(&opts);
    }
}

pub fn init() -> Result<(), JsValue> {
    let doc = document()?;
    let Some(root) = doc.query_selector("[data-courtyard]")? else {
        return Ok(());
    };
    let Some(canvas_el) = root.query_selector("canvas")? else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas_el.dyn_into()?;
    let Some(renderer) = Renderer::new(&canvas) else {
        let _ = root.set_attribute("data-courtyard-state", "fallback");
        return Ok(());
    };
    let _ = root.set_attribute("data-courtyard-state", "live");

    let reduced = prefers_reduced_motion();
    let toast = doc
        .query_selector("[data-courtyard-toast]")
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let sfx_on = load_sfx_pref();

    let app = Rc::new(RefCell::new(App {
        canvas: canvas.clone(),
        renderer,
        state: WorldState::new(is_flour_theme(&doc)),
        reduced,
        sfx_on,
        audio: None,
        toast,
        toast_timer: 0.0,
        last_ts: 0.0,
        raf: None,
    }));

    // Initial crisp frame immediately so first paint never shows a blank canvas.
    app.borrow_mut().render_once();

    // Wire `[SFX]` toggle button.
    if let Some(btn_el) = doc.query_selector("[data-courtyard-sfx]")?
        && let Ok(btn) = btn_el.dyn_into::<HtmlButtonElement>()
    {
        update_sfx_btn(&btn, sfx_on);
        let app_c = Rc::clone(&app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut a = app_c.borrow_mut();
            a.sfx_on = !a.sfx_on;
            save_sfx_pref(a.sfx_on);
            update_sfx_btn(&btn_c, a.sfx_on);
            if a.sfx_on {
                a.play_blip(587.33, 0.12, OscillatorType::Triangle, 0.08);
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Wire `[Explore]` button to hide/show the docked HUD panels for full courtyard roaming.
    if let Some(exp_el) = doc.query_selector("[data-courtyard-explore]")?
        && let Ok(exp_btn) = exp_el.clone().dyn_into::<HtmlButtonElement>()
        && let Some(hero) = doc.query_selector(".hero")?
    {
        let exp_target = exp_btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let hidden = hero.has_attribute("data-hud-hidden");
            if hidden {
                let _ = hero.remove_attribute("data-hud-hidden");
                exp_target.set_text_content(Some("Explore"));
                let _ = exp_target.set_attribute("aria-pressed", "false");
            } else {
                let _ = hero.set_attribute("data-hud-hidden", "");
                exp_target.set_text_content(Some("Show HUD"));
                let _ = exp_target.set_attribute("aria-pressed", "true");
            }
        });
        exp_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Click-to-walk / landmark interaction on the canvas.
    {
        let app_c = Rc::clone(&app);
        let canvas_c = canvas.clone();
        let doc_c = doc.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            if ev.button() != 0 {
                return;
            }
            let rect = canvas_c.get_bounding_client_rect();
            let w = rect.width().max(1.0) as f32;
            let h = rect.height().max(1.0) as f32;
            let nx = ((ev.client_x() as f32 - rect.left() as f32) / w) * 2.0 - 1.0;
            let ny = 1.0 - ((ev.client_y() as f32 - rect.top() as f32) / h) * 2.0;
            let (focus, hw, hh) = camera_focus(w / h);
            let (wx, wz) = pick_ground(nx, ny, hw, hh, focus);

            let mut a = app_c.borrow_mut();
            a.state.set_walk_target(wx, wz);
            a.play_blip(220.0, 0.05, OscillatorType::Triangle, 0.04);
            if a.reduced {
                if let Some(lm) = a.state.target_landmark.take() {
                    a.state.trigger_landmark(lm);
                    a.play_landmark(lm);
                    if lm == Landmark::Bookshelf {
                        scroll_to_id(&doc_c, "skills");
                    }
                }
                a.render_once();
            }
        });
        canvas.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Safe global keyboard navigation (WASD / Arrows / E to interact).
    {
        let app_d = Rc::clone(&app);
        let doc_d = doc.clone();
        let down = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.ctrl_key() || ev.meta_key() || ev.alt_key() || ev.get_modifier_state("AltGraph") {
                return;
            }
            if input_owns_keys(&doc_d) {
                return;
            }
            let mut a = app_d.borrow_mut();
            match ev.key().as_str() {
                "w" | "W" | "ArrowUp" => a.state.keys[0] = true,
                "s" | "S" | "ArrowDown" => a.state.keys[1] = true,
                "a" | "A" | "ArrowLeft" => a.state.keys[2] = true,
                "d" | "D" | "ArrowRight" => a.state.keys[3] = true,
                "e" | "E" => {
                    if let Some(lm) = a.state.near_landmark {
                        a.state.trigger_landmark(lm);
                        a.play_landmark(lm);
                        match lm {
                            Landmark::Oven => scroll_to_id(&doc_d, "notes-title"),
                            Landmark::Bookshelf => scroll_to_id(&doc_d, "skills"),
                            _ => {}
                        }
                        if a.reduced {
                            a.render_once();
                        }
                    }
                }
                _ => return,
            }
            if a.reduced {
                a.state.step(0.08);
                a.render_once();
            }
        });
        window()?.add_event_listener_with_callback("keydown", down.as_ref().unchecked_ref())?;
        down.forget();

        let app_u = Rc::clone(&app);
        let up = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            let mut a = app_u.borrow_mut();
            match ev.key().as_str() {
                "w" | "W" | "ArrowUp" => a.state.keys[0] = false,
                "s" | "S" | "ArrowDown" => a.state.keys[1] = false,
                "a" | "A" | "ArrowLeft" => a.state.keys[2] = false,
                "d" | "D" | "ArrowRight" => a.state.keys[3] = false,
                _ => {}
            }
        });
        window()?.add_event_listener_with_callback("keyup", up.as_ref().unchecked_ref())?;
        up.forget();
    }

    // Play a tiny chime when the user presses COPY anywhere on the page.
    if let Some(copy_btn) = doc.query_selector("[data-copy-target]")? {
        let app_c = Rc::clone(&app);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut a = app_c.borrow_mut();
            a.play_blip(659.25, 0.10, OscillatorType::Square, 0.05);
            a.play_blip(880.0, 0.16, OscillatorType::Triangle, 0.06);
        });
        copy_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Sync day/night lighting live when the header theme toggle changes `data-theme`.
    {
        let app_t = Rc::clone(&app);
        let doc_t = doc.clone();
        on_theme(move || {
            let mut a = app_t.borrow_mut();
            let day = is_flour_theme(&doc_t);
            a.state.day_target = if day { 1.0 } else { 0.0 };
            if a.reduced {
                a.state.day_blend = a.state.day_target;
                a.render_once();
            }
        })?;
    }

    // Re-render on window resize (essential under reduced-motion too).
    {
        let app_r = Rc::clone(&app);
        let cb = Closure::<dyn FnMut()>::new(move || {
            app_r.borrow_mut().render_once();
        });
        window()?.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Gentle animation loop when motion is allowed (snappy, zero allocations per frame).
    if !reduced {
        let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let g = Rc::clone(&f);
        let app_l = Rc::clone(&app);
        app.borrow_mut().raf = Some(Rc::clone(&f));

        *g.borrow_mut() = Some(Closure::new(move |ts: f64| {
            let mut a = app_l.borrow_mut();
            let dt = if a.last_ts == 0.0 {
                0.016
            } else {
                ((ts - a.last_ts) / 1000.0) as f32
            };
            a.last_ts = ts;
            let hit = a.state.step(dt);
            if a.toast_timer > 0.0 {
                a.toast_timer -= dt;
                if a.toast_timer <= 0.0
                    && let Some(el) = &a.toast
                {
                    let _ = el.set_attribute("hidden", "");
                }
            }
            if let Some(lm) = hit {
                a.play_landmark(lm);
            }
            a.render_once();
            drop(a);
            if let Ok(w) = window()
                && let Some(cb) = f.borrow().as_ref()
            {
                let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
        if let Ok(w) = window()
            && let Some(cb) = g.borrow().as_ref()
        {
            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    // Keep unused warning away for `dom` / `Element` helper imports.
    let _: fn(&Element) = |_| {};
    let _ = dom::distance_to_box;

    Ok(())
}
