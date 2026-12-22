//! Full-viewport gamified SNES/GBA JRPG runtime for TBaguette's Atelier:
//! - Multi-zone Village (Lantern Courtyard, Hearth Square, Clockwork Mod Forge, Excuses Garden)
//!   + enterable Grand Grimoire Library interior with all 12 color-coded skill family alcoves.
//! - Projected crisp pixel signposts + `[E]` interact prompts tied directly to 3D world coords.
//! - SNES typewriter dialogue boxes with pixel NPC portraits & interactive choice routing.
//! - In-game Pixel Modals: Grimoire Spellbook (all 104 skills), Dynamic Reader (`fetch`),
//!   Hearth Bulletin Board (Fresh + Update Notes), Install Scroll Workbench, Crumb Star-Chart
//!   Portal, Pixel World Map Fast-Travel Watch, and Atelier Codex & Outfit Wardrobe.
//! - Subpage `[◀ Back to World]` floating dock so every standalone URL returns into the game.
//! - Seamless Classic Scroll View toggle (`#classic`), full URL hash routing, `prefers-reduced-motion`
//!   support, and zero hijack of inputs/dialogs.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, Event, HtmlButtonElement, HtmlCanvasElement,
    HtmlElement, HtmlImageElement, HtmlInputElement, KeyboardEvent, PointerEvent,
};

use crate::dom::{document, on, on_theme, prefers_reduced_motion, window};
use crate::install;

mod atlas;
mod audio;
mod gl;
mod scene;
mod ui;
mod world;

use atlas::Outfit;
use audio::SoundEngine;
use gl::Renderer;
use scene::{WorldState, camera_focus_for, pick_ground, project_world_to_ndc};
use ui::{
    Catalog, esc, extract_mod_slug, extract_skill_slug, fetch_article_html, hex_rgb,
    init_subpage_return_dock, load_codex, paint_portrait, paint_world_map, save_codex,
    scrape_catalog, wire_reader_tabs,
};
use world::{
    CodexState, DialogueScript, District, FAMILY_COLORS, GameAction, Interactable, MOD_COLORS,
    MOD_LABELS, MOD_SLUGS, MOD_SUMMARIES, MapId, STAMPS, Spot, WARP_COURTYARD, WARP_DOOR_OUT,
    WARP_FORGE, WARP_GARDEN, WARP_HEARTH, WARP_INSTALL, WARP_LIBRARY, cat_dialogue,
    dialogue_for, spots_for, warp_for_family, warp_for_mod,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum ModalKind {
    None,
    Grimoire { family: Option<usize> },
    Reader { url: String, title: String, subtitle: String },
    Hearth,
    Install { tab: u8 }, // 0=Scroll, 1=Getting started, 2=Verify install
    Crumb,
    Map,
    Codex,
}

struct DialogueState {
    script: DialogueScript,
    shown_chars: usize,
    char_timer: f32,
    selected: usize,
    el_text: HtmlElement,
    el_choices: HtmlElement,
}

struct MarkerPool {
    items: Vec<HtmlButtonElement>,
    prompt: HtmlButtonElement,
}

struct GameApp {
    doc: Document,
    canvas: HtmlCanvasElement,
    renderer: Renderer,
    atlas_img: Option<HtmlImageElement>,
    state: WorldState,
    sound: SoundEngine,
    codex: CodexState,
    catalog: Catalog,
    reduced: bool,
    game_mode: bool,

    // Persistent HUD nodes
    hud: HtmlElement,
    dpad: HtmlElement,
    dpad_pointer: Option<i32>,
    zone_name: HtmlElement,
    zone_sub: HtmlElement,
    stats_btn: HtmlButtonElement,
    sound_btn: HtmlButtonElement,
    toast: HtmlElement,
    toast_timer: f32,
    play_fab: HtmlButtonElement,
    markers: MarkerPool,
    marker_targets: Vec<Option<Spot>>,

    // Dialogue box
    dlg_root: HtmlElement,
    dlg_canvas: HtmlCanvasElement,
    dlg_name: HtmlElement,
    dlg_role: HtmlElement,
    dialogue: Option<DialogueState>,

    // Active modal
    modal_root: HtmlElement,
    modal_title: HtmlElement,
    modal_sub: HtmlElement,
    modal_body: HtmlElement,
    modal_ext_link: HtmlElement,
    modal_back_btn: HtmlButtonElement,
    modal_kind: ModalKind,
    reader_history: Vec<(String, String, String)>,
    grimoire_query: String,
    map_canvas: Option<HtmlCanvasElement>,

    // Animation loop state
    last_ts: f64,
    marker_tick: f32,
    raf: Option<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>,
}

fn is_flour_theme(doc: &Document) -> bool {
    doc.document_element()
        .and_then(|el| el.get_attribute("data-theme"))
        .is_some_and(|v| v == "flour")
}

fn text_input_focused(doc: &Document) -> bool {
    let Some(el) = doc.active_element() else {
        return false;
    };
    matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        || el.has_attribute("contenteditable")
}

fn set_hash(hash: &str) {
    if let Ok(w) = window()
        && let Ok(h) = w.history()
    {
        let target = if hash.is_empty() {
            w.location().pathname().unwrap_or_else(|_| "/".into())
        } else {
            hash.to_string()
        };
        let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&target));
    }
}

/// Map normalized touch offset `(nx, ny)` from the D-Pad center (`-1..1` at edges,
/// `+y` downward) to a smooth 360° analog vector `(jx, jy)` with a 0.14 center
/// deadzone and full speed reached at 0.86 radius (unit-circle clamped).
fn dpad_joystick_from_offset(nx: f32, ny: f32) -> (f32, f32) {
    const DEADZONE: f32 = 0.14;
    const FULL_RADIUS: f32 = 0.86;
    let r = (nx * nx + ny * ny).sqrt();
    if r <= DEADZONE {
        return (0.0, 0.0);
    }
    let mag = ((r - DEADZONE) / (FULL_RADIUS - DEADZONE)).clamp(0.0, 1.0);
    (nx / r * mag, ny / r * mag)
}

impl GameApp {
    fn render_once(&mut self) {
        if self.game_mode
            && let Ok(Some(hdr)) = self.doc.query_selector("header.site-header")
            && let Some(root) = self.doc.document_element()
        {
            let hh = hdr.get_bounding_client_rect().height().round().max(48.0);
            let _ = root.unchecked_ref::<HtmlElement>().style().set_property("--game-hdr-h", &format!("{hh}px"));
        }
        let rect = self.canvas.get_bounding_client_rect();
        let w = (rect.width().round() as i32).max(1);
        let h = (rect.height().round() as i32).max(1);
        if self.canvas.width() as i32 != w || self.canvas.height() as i32 != h {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
        }
        self.renderer.draw(&self.state, w, h);
        self.update_markers(w as f32, h as f32);
        if self.modal_kind == ModalKind::Map
            && let Some(mc) = self.map_canvas.as_ref()
        {
            paint_world_map(mc, self.state.map, self.state.baker_x, self.state.baker_z);
        }
    }

    fn sync_hud_stats(&self) {
        let d = self.state.district;
        self.zone_name.set_text_content(Some(d.name()));
        self.zone_sub.set_text_content(Some(d.subtitle()));
        let total = self.catalog.skills.len().max(1);
        self.stats_btn.set_text_content(Some(&format!(
            "★ {}/{} · {}/8",
            self.codex.discovered_skills.len(),
            total,
            self.codex.stamps_count()
        )));
        self.sound_btn.set_text_content(Some(self.sound.mode.label()));
        let _ = self.sound_btn.set_attribute(
            "aria-pressed",
            if self.sound.mode == audio::AudioMode::Off { "false" } else { "true" },
        );
    }

    fn show_toast(&mut self, text: &str) {
        self.toast.set_text_content(Some(text));
        let _ = self.toast.remove_attribute("hidden");
        self.toast_timer = 4.2;
    }

    fn award_stamp_check(&mut self, before_mask: u8) {
        let after = self.codex.stamps_mask();
        let newly = after & !before_mask;
        if newly != 0 {
            for (i, st) in STAMPS.iter().enumerate() {
                if (newly & (1 << i)) != 0 {
                    self.sound.stamp_fanfare();
                    self.state.trigger_sparkle();
                    self.show_toast(&format!("★ STAMP UNLOCKED: {}!", st.title));
                    break;
                }
            }
        }
        save_codex(&self.codex);
        self.sync_hud_stats();
    }

    fn sync_dpad_visuals(&self) {
        let (vx, vy) = if self.state.joy.0 * self.state.joy.0 + self.state.joy.1 * self.state.joy.1 > 0.0001 {
            self.state.joy
        } else {
            let mut x = 0.0_f32;
            let mut y = 0.0_f32;
            if self.state.keys[0] { y -= 1.0; }
            if self.state.keys[1] { y += 1.0; }
            if self.state.keys[2] { x -= 1.0; }
            if self.state.keys[3] { x += 1.0; }
            let len = (x * x + y * y).sqrt();
            if len > 0.0 { (x / len, y / len) } else { (0.0, 0.0) }
        };
        let mag = (vx * vx + vy * vy).sqrt().min(1.0);
        let up = (-vy).max(0.0).min(1.0);
        let down = vy.max(0.0).min(1.0);
        let left = (-vx).max(0.0).min(1.0);
        let right = vx.max(0.0).min(1.0);

        let st = self.dpad.style();
        let _ = st.set_property("--dpad-x", &format!("{vx:.3}"));
        let _ = st.set_property("--dpad-y", &format!("{vy:.3}"));
        let _ = st.set_property("--dpad-mag", &format!("{mag:.3}"));
        let _ = st.set_property("--dpad-up", &format!("{up:.3}"));
        let _ = st.set_property("--dpad-down", &format!("{down:.3}"));
        let _ = st.set_property("--dpad-left", &format!("{left:.3}"));
        let _ = st.set_property("--dpad-right", &format!("{right:.3}"));

        let set_flag = |attr: &str, active: bool| {
            if active {
                let _ = self.dpad.set_attribute(attr, "true");
            } else {
                let _ = self.dpad.remove_attribute(attr);
            }
        };
        set_flag("data-active", mag > 0.01);
        set_flag("data-dragging", self.dpad_pointer.is_some());
        set_flag("data-up", up >= 0.25);
        set_flag("data-down", down >= 0.25);
        set_flag("data-left", left >= 0.25);
        set_flag("data-right", right >= 0.25);
    }

    fn clear_movement_keys(&mut self) {
        self.state.keys = [false; 4];
        self.state.joy = (0.0, 0.0);
        self.dpad_pointer = None;
        self.sync_dpad_visuals();
    }

    fn set_game_mode(&mut self, on: bool) {
        self.game_mode = on;
        if let Some(root) = self.doc.document_element() {
            if on {
                let _ = root.set_attribute("data-game-mode", "world");
                self.play_fab.set_hidden(true);
                self.hud.set_hidden(false);
                self.render_once();
            } else {
                let _ = root.remove_attribute("data-game-mode");
                self.clear_movement_keys();
                self.close_all_overlays();
                self.hud.set_hidden(true);
                self.play_fab.set_hidden(false);
            }
        }
    }

    fn close_all_overlays(&mut self) {
        self.close_dialogue();
        self.close_modal();
    }

    fn close_dialogue(&mut self) {
        self.dialogue = None;
        self.dlg_root.set_hidden(true);
    }

    fn close_modal(&mut self) {
        self.modal_kind = ModalKind::None;
        self.map_canvas = None;
        self.reader_history.clear();
        self.modal_root.set_hidden(true);
        self.modal_back_btn.set_hidden(true);
        self.modal_ext_link.set_hidden(true);
    }

    fn update_markers(&mut self, view_w: f32, view_h: f32) {
        if !self.game_mode || view_w < 10.0 || view_h < 10.0 {
            return;
        }
        let aspect = view_w / view_h;
        let (focus, half_w, half_h) = camera_focus_for(&self.state, aspect);
        let spots = spots_for(self.state.map);
        let near_id = self.state.near_spot.map(|s| s.id);

        // Hide all pooled slots first.
        for btn in &self.markers.items {
            btn.set_hidden(true);
        }
        for slot in &mut self.marker_targets {
            *slot = None;
        }

        // Update floating [E] action prompt above nearest interactable.
        if let Some(near) = self.state.near_spot
            && self.dialogue.is_none()
            && self.modal_kind == ModalKind::None
        {
            let (nx, ny) = project_world_to_ndc(near.x, near.marker_y + 0.55, near.z, focus, half_w, half_h);
            let px = ((nx * 0.5 + 0.5) * view_w).clamp(84.0, (view_w - 84.0).max(84.0));
            let py = ((-ny * 0.5 + 0.5) * view_h).clamp(62.0, (view_h - 92.0).max(62.0));
            self.markers.prompt.set_text_content(Some(&format!("[E] {}", near.prompt)));
            let _ = self.markers.prompt.style().set_property(
                "transform",
                &format!("translate3d({px:.0}px, {py:.0}px, 0) translate(-50%, -100%)"),
            );
            self.markers.prompt.set_hidden(false);
        } else {
            self.markers.prompt.set_hidden(true);
        }

        // Place concise non-overlapping world signposts for visible landmarks.
        let mut placed: Vec<(f32, f32, f32)> = Vec::new();
        let mut slot_idx = 0usize;
        let max_slots = self.markers.items.len();

        for spot in spots {
            if slot_idx >= max_slots {
                break;
            }
            if Some(spot.id) == near_id && self.dialogue.is_none() && self.modal_kind == ModalKind::None {
                continue; // Prompt replaces signpost on the active target.
            }
            let (nx, ny) = project_world_to_ndc(spot.x, spot.marker_y, spot.z, focus, half_w, half_h);
            if nx < -0.92 || nx > 0.92 || ny < -0.80 || ny > 0.86 {
                continue;
            }
            let px = (nx * 0.5 + 0.5) * view_w;
            let py = (-ny * 0.5 + 0.5) * view_h;
            if py < 64.0 || py > view_h - 90.0 {
                continue;
            }
            let label = match spot.id {
                Interactable::FamilyShelf(i) => world::FAMILY_SHORT_LABELS[i.min(11)],
                _ => spot.label,
            };
            let short = label;
            let est_hw = (short.len() as f32 * 4.2 + 12.0).max(36.0);
            if px - est_hw < 8.0 || px + est_hw > view_w - 8.0 {
                continue;
            }
            let overlaps = placed.iter().any(|(ox, oy, ohw)| {
                (px - ox).abs() < (est_hw + ohw) * 0.9 && (py - oy).abs() < 26.0
            });
            if overlaps {
                continue;
            }
            placed.push((px, py, est_hw));

            let btn = &self.markers.items[slot_idx];
            btn.set_text_content(Some(short));
            let _ = btn.style().set_property(
                "transform",
                &format!("translate3d({px:.0}px, {py:.0}px, 0) translate(-50%, -100%)"),
            );
            let accent = match spot.id {
                Interactable::FamilyShelf(i) => hex_rgb(FAMILY_COLORS[i.min(11)]),
                Interactable::ModPedestal(i) => hex_rgb(MOD_COLORS[i.min(6)]),
                Interactable::EnterLibrary | Interactable::ExitLibrary => "#f3b34c".into(),
                Interactable::CrumbSigil => "#ffd275".into(),
                Interactable::ExcusesBoard => "#c8635d".into(),
                _ => "#9e7848".into(),
            };
            let _ = btn.style().set_property("--marker-accent", &accent);
            btn.set_hidden(false);
            self.marker_targets[slot_idx] = Some(spot);
            slot_idx += 1;
        }
    }

    fn interact(&mut self, id: Interactable, app_rc: &Rc<RefCell<GameApp>>) {
        self.state.keys = [false; 4];
        match id {
            Interactable::Cat => {
                let before = self.codex.stamps_mask();
                self.codex.cat_pets += 1;
                self.state.heart_timer = 2.8;
                self.sound.cat_purr();
                let script = cat_dialogue(self.codex.cat_pets);
                self.award_stamp_check(before);
                self.open_dialogue(script, app_rc);
            }
            Interactable::EnterLibrary => {
                self.sound.door_transition();
                self.state.start_warp(WARP_LIBRARY, self.reduced);
                if self.reduced {
                    self.on_warp_complete();
                }
            }
            Interactable::ExitLibrary => {
                self.sound.door_transition();
                self.state.start_warp(WARP_DOOR_OUT, self.reduced);
                if self.reduced {
                    self.on_warp_complete();
                }
            }
            Interactable::CrumbSigil => {
                let before = self.codex.stamps_mask();
                self.codex.crumb_gazed = true;
                self.state.sigil_pulse = 1.8;
                self.sound.sigil_chime();
                self.award_stamp_check(before);
                self.open_crumb(app_rc);
            }
            Interactable::HearthBoard => {
                self.sound.menu_confirm();
                self.state.oven_flare = 1.8;
                self.open_hearth(app_rc);
            }
            Interactable::InstallCounter => {
                self.sound.menu_confirm();
                self.open_install(0, app_rc);
            }
            Interactable::ExcusesBoard => {
                let before = self.codex.stamps_mask();
                self.codex.excuses_read = true;
                self.sound.menu_confirm();
                self.award_stamp_check(before);
                let url = format!("{}/excuses/", self.catalog.base_path);
                self.open_reader(url, "Board of Excuses".into(), "Red flags & the skills that answer them".into(), app_rc, false);
            }
            Interactable::WardrobeChest | Interactable::WorldMap => {
                self.sound.menu_confirm();
                if id == Interactable::WorldMap {
                    self.open_map(app_rc);
                } else {
                    self.open_codex(app_rc);
                }
            }
            Interactable::Npc(npc) => {
                self.sound.menu_confirm();
                self.open_dialogue(dialogue_for(npc), app_rc);
            }
            Interactable::FamilyShelf(idx) => {
                self.sound.menu_confirm();
                self.open_grimoire(Some(idx), app_rc);
            }
            Interactable::ModPedestal(idx) => {
                let slug = MOD_SLUGS[idx.min(6)];
                let before = self.codex.stamps_mask();
                self.codex.mark_mod(slug);
                self.sound.menu_confirm();
                self.award_stamp_check(before);
                let url = format!("{}/mods/{slug}/", self.catalog.base_path);
                self.open_reader(url, format!("Mod: {slug}"), MOD_SUMMARIES[idx.min(6)].into(), app_rc, false);
            }
        }
        if self.reduced {
            self.render_once();
        }
    }

    fn on_warp_complete(&mut self) {
        let before = self.codex.stamps_mask();
        let d = District::from_pos(self.state.map, self.state.baker_x, self.state.baker_z);
        self.state.district = d;
        if self.codex.mark_district(d) {
            self.show_toast(&format!("Entered {}", d.name()));
        }
        self.award_stamp_check(before);
        self.sound.door_transition();
        self.sync_hud_stats();
        if self.reduced {
            self.render_once();
        }
    }

    fn open_dialogue(&mut self, script: DialogueScript, app_rc: &Rc<RefCell<GameApp>>) {
        self.clear_movement_keys();
        self.close_modal();
        paint_portrait(&self.dlg_canvas, self.atlas_img.as_ref(), script.portrait);
        self.dlg_name.set_text_content(Some(script.speaker));
        self.dlg_role.set_text_content(Some(script.role));
        let el_text: HtmlElement = self.doc.create_element("p").unwrap().unchecked_into();
        el_text.set_class_name("rpg-dialogue__text");
        let el_choices: HtmlElement = self.doc.create_element("div").unwrap().unchecked_into();
        el_choices.set_class_name("rpg-dialogue__choices");

        if let Ok(Some(slot)) = self.dlg_root.query_selector(".rpg-dialogue__content") {
            slot.set_inner_html("");
            let _ = slot.append_child(&el_text);
            let _ = slot.append_child(&el_choices);
        }

        let shown = if self.reduced { script.text.chars().count() } else { 0 };
        el_text.set_text_content(Some(if self.reduced { script.text } else { "" }));

        self.dialogue = Some(DialogueState {
            script,
            shown_chars: shown,
            char_timer: 0.0,
            selected: 0,
            el_text,
            el_choices,
        });
        self.render_dialogue_choices(app_rc);
        self.dlg_root.set_hidden(false);
    }

    fn render_dialogue_choices(&self, app_rc: &Rc<RefCell<GameApp>>) {
        let Some(dlg) = self.dialogue.as_ref() else {
            return;
        };
        dlg.el_choices.set_inner_html("");
        for (idx, ch) in dlg.script.choices.iter().enumerate() {
            let Ok(el) = self.doc.create_element("button") else {
                continue;
            };
            let btn: HtmlButtonElement = el.unchecked_into();
            btn.set_type("button");
            btn.set_class_name(if idx == dlg.selected {
                "rpg-choice is-active"
            } else {
                "rpg-choice"
            });
            btn.set_text_content(Some(&format!(
                "{} {}",
                if idx == dlg.selected { "▶" } else { "·" },
                ch.label
            )));
            let action = ch.action;
            let rc = Rc::clone(app_rc);
            let _ = on(&btn, "click", move |_: Event| {
                rc.borrow_mut().run_action(action, &rc);
            });
            let _ = dlg.el_choices.append_child(&btn);
        }
    }

    fn run_action(&mut self, action: GameAction, app_rc: &Rc<RefCell<GameApp>>) {
        self.close_dialogue();
        match action {
            GameAction::Close => self.sound.menu_close(),
            GameAction::OpenGrimoire(f) => {
                self.sound.menu_confirm();
                self.open_grimoire(f, app_rc);
            }
            GameAction::OpenMod(idx) => {
                let slug = MOD_SLUGS[idx.min(6)];
                let before = self.codex.stamps_mask();
                self.codex.mark_mod(slug);
                self.sound.menu_confirm();
                self.award_stamp_check(before);
                let url = format!("{}/mods/{slug}/", self.catalog.base_path);
                self.open_reader(url, format!("Mod: {slug}"), MOD_SUMMARIES[idx.min(6)].into(), app_rc, false);
            }
            GameAction::OpenModsHub => {
                self.sound.menu_confirm();
                let url = format!("{}/mods/", self.catalog.base_path);
                self.open_reader(url, "Atelier Mods".into(), "7 standalone harness plugins".into(), app_rc, false);
            }
            GameAction::OpenHearth => {
                self.sound.menu_confirm();
                self.open_hearth(app_rc);
            }
            GameAction::OpenInstall => {
                self.sound.menu_confirm();
                self.open_install(0, app_rc);
            }
            GameAction::OpenGettingStarted => {
                self.sound.menu_confirm();
                self.open_install(1, app_rc);
            }
            GameAction::OpenVerifyInstall => {
                self.sound.menu_confirm();
                self.open_install(2, app_rc);
            }
            GameAction::OpenExcuses => {
                let before = self.codex.stamps_mask();
                self.codex.excuses_read = true;
                self.sound.menu_confirm();
                self.award_stamp_check(before);
                let url = format!("{}/excuses/", self.catalog.base_path);
                self.open_reader(url, "Board of Excuses".into(), "Red flags & their skills".into(), app_rc, false);
            }
            GameAction::OpenCrumb => {
                let before = self.codex.stamps_mask();
                self.codex.crumb_gazed = true;
                self.sound.sigil_chime();
                self.award_stamp_check(before);
                self.open_crumb(app_rc);
            }
            GameAction::OpenMap => {
                self.sound.menu_confirm();
                self.open_map(app_rc);
            }
            GameAction::OpenCodex => {
                self.sound.menu_confirm();
                self.open_codex(app_rc);
            }
            GameAction::Warp(target) => {
                self.sound.door_transition();
                self.state.start_warp(target, self.reduced);
                if self.reduced {
                    self.on_warp_complete();
                }
            }
        }
        if self.reduced {
            self.render_once();
        }
    }

    fn show_modal_shell(&mut self, kind: ModalKind, title: &str, subtitle: &str, ext_href: Option<&str>) {
        self.clear_movement_keys();
        self.close_dialogue();
        if !matches!(kind, ModalKind::Reader { .. }) {
            self.reader_history.clear();
        }
        self.modal_kind = kind;
        self.map_canvas = None;
        self.modal_title.set_text_content(Some(title));
        self.modal_sub.set_text_content(Some(subtitle));
        self.modal_body.set_inner_html("");
        self.modal_back_btn.set_hidden(self.reader_history.is_empty());
        if let Some(href) = ext_href {
            let _ = self.modal_ext_link.set_attribute("href", href);
            self.modal_ext_link.set_hidden(false);
        } else {
            self.modal_ext_link.set_hidden(true);
        }
        self.modal_root.set_hidden(false);
        self.modal_body.set_scroll_top(0);
    }

    fn open_grimoire(&mut self, family: Option<usize>, app_rc: &Rc<RefCell<GameApp>>) {
        self.reader_history.clear();
        let subtitle = match family.and_then(|i| self.catalog.families.get(i)) {
            Some(f) => format!("Family Wing · {} skills", f.skill_count),
            None => format!("All {} skills across {} families", self.catalog.skills.len(), self.catalog.families.len()),
        };
        self.show_modal_shell(ModalKind::Grimoire { family }, "Grand Grimoire", &subtitle, None);
        if let Some(f) = family
            && let Some(fam) = self.catalog.families.get(f)
        {
            set_hash(&format!("#family={}", fam.slug));
        }

        let wrap = self.doc.create_element("div").unwrap();
        wrap.set_class_name("rpg-grimoire");

        // Left sidebar: 12 families
        let side = self.doc.create_element("div").unwrap();
        side.set_class_name("rpg-grimoire__families");
        let add_fam_btn = |parent: &Element, idx: Option<usize>, label: &str, count: usize, color: &str| {
            let btn: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            btn.set_type("button");
            let active = idx == family;
            btn.set_class_name(if active { "rpg-fam-btn is-active" } else { "rpg-fam-btn" });
            btn.set_inner_html(&format!(
                r#"<span class="rpg-gem" style="background:{color}"></span><span class="rpg-fam-btn__name">{}</span><span class="rpg-fam-btn__cnt">{count}</span>"#,
                esc(label)
            ));
            let rc = Rc::clone(app_rc);
            let _ = on(&btn, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.sound.menu_move();
                a.open_grimoire(idx, &rc);
            });
            let _ = parent.append_child(&btn);
        };

        add_fam_btn(&side, None, "All Families", self.catalog.skills.len(), "#f3b34c");
        for f in &self.catalog.families {
            let c = hex_rgb(FAMILY_COLORS[f.index.min(11)]);
            add_fam_btn(&side, Some(f.index), &f.title, f.skill_count, &c);
        }

        // Right pane: search + optional warp to shelf + cards grid
        let right = self.doc.create_element("div").unwrap();
        right.set_class_name("rpg-grimoire__main");

        let toolbar = self.doc.create_element("div").unwrap();
        toolbar.set_class_name("rpg-grimoire__bar");
        let input: HtmlInputElement = self.doc.create_element("input").unwrap().unchecked_into();
        input.set_type("search");
        input.set_class_name("rpg-input");
        input.set_placeholder("Search 104 skills by name, trigger, or family…");
        input.set_value(&self.grimoire_query);
        let _ = toolbar.append_child(&input);

        if let Some(f_idx) = family {
            let warp_btn: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            warp_btn.set_type("button");
            warp_btn.set_class_name("rpg-btn rpg-btn--gold");
            warp_btn.set_text_content(Some("Walk to Shelf"));
            let rc = Rc::clone(app_rc);
            let _ = on(&warp_btn, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.close_modal();
                a.sound.door_transition();
                let w = warp_for_family(f_idx);
                let red = a.reduced;
                a.state.start_warp(w, red);
                if red {
                    a.on_warp_complete();
                }
            });
            let _ = toolbar.append_child(&warp_btn);
        }

        let grid = self.doc.create_element("div").unwrap();
        grid.set_class_name("rpg-grimoire__grid");

        let _ = right.append_child(&toolbar);
        let _ = right.append_child(&grid);
        let _ = wrap.append_child(&side);
        let _ = wrap.append_child(&right);
        let _ = self.modal_body.append_child(&wrap);

        self.fill_grimoire_grid(&grid, family, app_rc);

        let rc_in = Rc::clone(app_rc);
        let grid_in = grid.clone();
        let _ = on(&input, "input", move |ev: Event| {
            let q = ev
                .target()
                .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
                .map(|i| i.value())
                .unwrap_or_default();
            let mut a = rc_in.borrow_mut();
            a.grimoire_query = q;
            a.fill_grimoire_grid(&grid_in, family, &rc_in);
        });
    }

    fn fill_grimoire_grid(&self, grid: &Element, family: Option<usize>, app_rc: &Rc<RefCell<GameApp>>) {
        grid.set_inner_html("");
        let q = self.grimoire_query.trim().to_lowercase();
        let mut shown = 0usize;
        for sk in &self.catalog.skills {
            if let Some(f) = family
                && q.is_empty()
                && sk.family_idx != f
            {
                continue;
            }
            if !q.is_empty() && !sk.search_terms.contains(&q) && !sk.slug.contains(&q) {
                continue;
            }
            shown += 1;
            let btn: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            btn.set_type("button");
            let discovered = self.codex.discovered_skills.iter().any(|d| d == &sk.slug);
            btn.set_class_name(if discovered { "rpg-spell-card is-found" } else { "rpg-spell-card" });
            let color = hex_rgb(FAMILY_COLORS[sk.family_idx.min(11)]);
            let badge = if discovered {
                r#"<span class="rpg-pill rpg-pill--gold">★ READ</span>"#
            } else if sk.badge.as_deref() == Some("new") {
                r#"<span class="rpg-pill rpg-pill--new">NEW</span>"#
            } else {
                ""
            };
            let fam_title = self.catalog.families.get(sk.family_idx).map_or("", |f| f.title.as_str());
            btn.set_inner_html(&format!(
                r#"<span class="rpg-spell-card__top"><span class="rpg-gem" style="background:{color}"></span><strong>{}</strong>{badge}</span><span class="rpg-spell-card__sum">{}</span><span class="rpg-spell-card__fam">{}</span>"#,
                esc(&sk.name),
                esc(&sk.summary),
                esc(fam_title)
            ));
            let href = sk.href.clone();
            let title = sk.name.clone();
            let sub = fam_title.to_string();
            let slug = sk.slug.clone();
            let rc = Rc::clone(app_rc);
            let _ = on(&btn, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                let before = a.codex.stamps_mask();
                if a.codex.mark_skill(&slug) {
                    a.sound.sigil_chime();
                    a.show_toast(&format!("★ Discovered {title}!"));
                } else {
                    a.sound.menu_confirm();
                }
                a.award_stamp_check(before);
                a.open_reader(href.clone(), title.clone(), sub.clone(), &rc, true);
            });
            let _ = grid.append_child(&btn);
        }
        if shown == 0 {
            grid.set_inner_html(&format!(
                r#"<p class="rpg-empty">No scrolls match &ldquo;{}&rdquo;. Clear search to view the full shelf.</p>"#,
                esc(&q)
            ));
        }
    }

    fn open_reader(
        &mut self,
        url: String,
        title: String,
        subtitle: String,
        app_rc: &Rc<RefCell<GameApp>>,
        push_history: bool,
    ) {
        if push_history
            && let ModalKind::Reader { url: prev_u, title: prev_t, subtitle: prev_s } = &self.modal_kind
        {
            self.reader_history.push((prev_u.clone(), prev_t.clone(), prev_s.clone()));
        } else if !push_history {
            self.reader_history.clear();
        }
        if let Some(slug) = extract_skill_slug(&url) {
            set_hash(&format!("#skill={slug}"));
        } else if let Some(slug) = extract_mod_slug(&url)
            && MOD_SLUGS.contains(&slug.as_str())
        {
            set_hash(&format!("#mod={slug}"));
        }

        self.show_modal_shell(
            ModalKind::Reader { url: url.clone(), title: title.clone(), subtitle: subtitle.clone() },
            &title,
            &subtitle,
            Some(&url),
        );
        self.modal_body.set_inner_html(r#"<div class="rpg-reader__loading">Unrolling scroll…</div>"#);

        let rc = Rc::clone(app_rc);
        let expected_url = url.clone();
        fetch_article_html(&url, move |res| {
            let a = rc.borrow();
            if let ModalKind::Reader { url: cur, .. } = &a.modal_kind
                && cur == &expected_url
            {
                let body = a.modal_body.clone();
                drop(a);
                match res {
                    Ok(html) => {
                        body.set_inner_html(&format!(r#"<div class="rpg-reader">{html}</div>"#));
                        wire_reader_tabs(&body);
                        // Wire in-article copy buttons cleanly via shared install helper.
                        if let Ok(copy_btns) = body.query_selector_all("[data-copy-target]") {
                            for i in 0..copy_btns.length() {
                                if let Some(el) = copy_btns.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                                    let tid = el.get_attribute("data-copy-target").unwrap_or_default();
                                    let rc_c = Rc::clone(&rc);
                                    let el_c = el.clone();
                                    let _ = on(&el, "click", move |ev: Event| {
                                        ev.prevent_default();
                                        let txt = rc_c
                                            .borrow()
                                            .modal_body
                                            .query_selector(&format!("#{tid}"))
                                            .ok()
                                            .flatten()
                                            .and_then(|t| t.text_content())
                                            .unwrap_or_default();
                                        let rc_done = Rc::clone(&rc_c);
                                        let btn_done = el_c.clone();
                                        install::copy_text(&txt, move || {
                                            btn_done.set_text_content(Some("COPIED!"));
                                            rc_done.borrow_mut().sound.stamp_fanfare();
                                        });
                                    });
                                }
                            }
                        }
                        // Intercept internal links so players stay inside the game world!
                        if let Ok(links) = body.query_selector_all("a[href]") {
                            for i in 0..links.length() {
                                if let Some(a_el) = links.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                                    let href = a_el.get_attribute("href").unwrap_or_default();
                                    if href.starts_with('#') || href.contains("/graph/") || href.starts_with("http") {
                                        continue;
                                    }
                                    let is_internal = href.contains("/skills/")
                                        || href.contains("/mods/")
                                        || href.contains("/getting-started/")
                                        || href.contains("/verify-install/")
                                        || href.contains("/excuses/");
                                    if is_internal {
                                        let rc_l = Rc::clone(&rc);
                                        let link_text = a_el.text_content().unwrap_or_else(|| "Scroll".into());
                                        let _ = on(&a_el, "click", move |ev: Event| {
                                            ev.prevent_default();
                                            let mut app = rc_l.borrow_mut();
                                            if let Some(sk) = extract_skill_slug(&href) {
                                                let before = app.codex.stamps_mask();
                                                app.codex.mark_skill(&sk);
                                                app.award_stamp_check(before);
                                                app.open_reader(href.clone(), link_text.trim().to_string(), "Skill Scroll".into(), &rc_l, true);
                                            } else if let Some(ms) = extract_mod_slug(&href) {
                                                let before = app.codex.stamps_mask();
                                                app.codex.mark_mod(&ms);
                                                app.award_stamp_check(before);
                                                app.open_reader(href.clone(), format!("Mod: {ms}"), "Harness Plugin".into(), &rc_l, true);
                                            } else {
                                                app.open_reader(href.clone(), link_text.trim().to_string(), "Atelier Tome".into(), &rc_l, true);
                                            }
                                        });
                                    }
                                }
                            }
                        }
                    }
                    Err(err) => {
                        body.set_inner_html(&format!(
                            r#"<p class="rpg-empty">{} <a href="{}">Open full page directly →</a></p>"#,
                            esc(&err),
                            esc(&expected_url)
                        ));
                    }
                }
            }
        });
    }

    fn open_hearth(&mut self, app_rc: &Rc<RefCell<GameApp>>) {
        set_hash("#zone=hearth");
        self.show_modal_shell(
            ModalKind::Hearth,
            "Hearth Bulletin Board",
            "Fresh from the oven & recent release notes",
            None,
        );
        let unfold_box = if self.catalog.unfold_note.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="rpg-banner">★ {}</div>"#, esc(&self.catalog.unfold_note))
        };
        let fresh_box = if self.catalog.fresh_html.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h3 class="rpg-section-title">Fresh from the oven</h3><div class="rpg-hearth-fresh">{}</div>"#,
                self.catalog.fresh_html
            )
        };
        self.modal_body.set_inner_html(&format!(
            r#"<div class="rpg-hearth">{unfold_box}{fresh_box}<div class="rpg-hearth-notes">{}</div></div>"#,
            self.catalog.notes_html
        ));

        // Clicking any skill link inside Fresh or Update Notes opens it right inside the Reader!
        if let Ok(links) = self.modal_body.query_selector_all("a[href*='/skills/']") {
            for i in 0..links.length() {
                if let Some(el) = links.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                    let href = el.get_attribute("href").unwrap_or_default();
                    let label = el.text_content().unwrap_or_else(|| "Skill".into());
                    let rc = Rc::clone(app_rc);
                    let _ = on(&el, "click", move |ev: Event| {
                        ev.prevent_default();
                        if let Some(slug) = extract_skill_slug(&href) {
                            let mut a = rc.borrow_mut();
                            let before = a.codex.stamps_mask();
                            a.codex.mark_skill(&slug);
                            a.award_stamp_check(before);
                            a.open_reader(href.clone(), label.trim().to_string(), "Fresh Scroll".into(), &rc, true);
                        }
                    });
                }
            }
        }
    }

    fn open_install(&mut self, tab: u8, app_rc: &Rc<RefCell<GameApp>>) {
        set_hash("#install");
        self.show_modal_shell(
            ModalKind::Install { tab },
            "Install Workbench",
            "Copy the universal prompt or read the setup guide",
            None,
        );
        let tabs = self.doc.create_element("div").unwrap();
        tabs.set_class_name("rpg-tabs");
        for (i, label) in ["Install Scroll", "Getting Started", "What It Touches"].iter().enumerate() {
            let b: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            b.set_type("button");
            b.set_class_name(if i as u8 == tab { "rpg-tab is-active" } else { "rpg-tab" });
            b.set_text_content(Some(label));
            let rc = Rc::clone(app_rc);
            let _ = on(&b, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.sound.menu_move();
                a.open_install(i as u8, &rc);
            });
            let _ = tabs.append_child(&b);
        }
        let _ = self.modal_body.append_child(&tabs);

        let panel = self.doc.create_element("div").unwrap();
        panel.set_class_name("rpg-install-panel");
        let _ = self.modal_body.append_child(&panel);

        if tab == 0 {
            let cmd = if self.catalog.install_cmd.is_empty() {
                "Install LeSplooch/tbaguette-skills"
            } else {
                &self.catalog.install_cmd
            };
            panel.set_inner_html(&format!(
                r#"<p class="rpg-lead">Paste this single prompt into your coding harness:</p>
<pre class="rpg-code"><code>{}</code></pre>
<div class="rpg-row"><button type="button" class="rpg-btn rpg-btn--gold" data-rpg-copy-scroll>COPY INSTALL SCROLL</button></div>
<div class="rpg-install-notes">{}</div>"#,
                esc(cmd),
                self.catalog.install_notes_html
            ));
            if let Ok(Some(btn)) = panel.query_selector("[data-rpg-copy-scroll]") {
                let text = cmd.to_string();
                let rc = Rc::clone(app_rc);
                let b_el = btn.clone();
                let _ = on(&btn, "click", move |_: Event| {
                    let rc_done = Rc::clone(&rc);
                    let bd = b_el.clone();
                    install::copy_text(&text, move || {
                        bd.set_text_content(Some("★ SCROLL COPIED!"));
                        let mut a = rc_done.borrow_mut();
                        let before = a.codex.stamps_mask();
                        a.codex.install_copied = true;
                        a.sound.stamp_fanfare();
                        a.award_stamp_check(before);
                    });
                });
            }
        } else {
            let rel = if tab == 1 { "getting-started/" } else { "verify-install/" };
            let url = format!("{}/{rel}", self.catalog.base_path);
            panel.set_inner_html(r#"<div class="rpg-reader__loading">Loading guide…</div>"#);
            fetch_article_html(&url, move |res| {
                match res {
                    Ok(html) => panel.set_inner_html(&format!(r#"<div class="rpg-reader">{html}</div>"#)),
                    Err(e) => panel.set_inner_html(&format!(r#"<p class="rpg-empty">{}</p>"#, esc(&e))),
                }
            });
        }
    }

    fn open_crumb(&mut self, app_rc: &Rc<RefCell<GameApp>>) {
        let graph_url = format!("{}/graph/", self.catalog.base_path);
        self.show_modal_shell(
            ModalKind::Crumb,
            "The Crumb Star-Chart",
            &self.catalog.graph_note.clone(),
            Some(&graph_url),
        );
        let mut pills = String::new();
        for f in &self.catalog.families {
            let c = hex_rgb(FAMILY_COLORS[f.index.min(11)]);
            pills.push_str(&format!(
                r#"<a class="rpg-crumb-pill" href="{graph_url}#cat={}"><span class="rpg-gem" style="background:{c}"></span>{}</a>"#,
                esc(&f.slug),
                esc(&f.title)
            ));
        }
        self.modal_body.set_inner_html(&format!(
            r#"<div class="rpg-crumb-hub">
  <p class="rpg-lead">Every citation connecting all {} skills is mapped as a living constellation.</p>
  <div class="rpg-row">
    <a class="rpg-btn rpg-btn--gold" href="{graph_url}">ENTER THE CRUMB (FULL SCREEN) →</a>
    <button type="button" class="rpg-btn" data-crumb-embed>PREVIEW INSIDE MODAL</button>
  </div>
  <div class="rpg-crumb-pills">{pills}</div>
  <div class="rpg-crumb-frame" data-crumb-frame hidden></div>
</div>"#,
            self.catalog.skills.len()
        ));
        if let Ok(Some(btn)) = self.modal_body.query_selector("[data-crumb-embed]") {
            let frame_slot = self.modal_body.query_selector("[data-crumb-frame]").ok().flatten();
            let rc = Rc::clone(app_rc);
            let _ = on(&btn, "click", move |_: Event| {
                rc.borrow_mut().sound.sigil_chime();
                if let Some(slot) = frame_slot.as_ref() {
                    let _ = slot.remove_attribute("hidden");
                    slot.set_inner_html(&format!(
                        r#"<iframe class="rpg-iframe" src="{graph_url}" title="The Crumb skill graph"></iframe>"#
                    ));
                }
            });
        }
    }

    fn open_map(&mut self, app_rc: &Rc<RefCell<GameApp>>) {
        set_hash("#map");
        self.show_modal_shell(
            ModalKind::Map,
            "Atelier World Map",
            "Click any district, family wing, or mod pedestal to fast-travel",
            None,
        );
        let wrap = self.doc.create_element("div").unwrap();
        wrap.set_class_name("rpg-map");

        let cv: HtmlCanvasElement = self.doc.create_element("canvas").unwrap().unchecked_into();
        cv.set_class_name("rpg-map__canvas");
        paint_world_map(&cv, self.state.map, self.state.baker_x, self.state.baker_z);
        self.map_canvas = Some(cv.clone());
        let _ = wrap.append_child(&cv);

        // District fast-travel buttons
        let warps = self.doc.create_element("div").unwrap();
        warps.set_class_name("rpg-map__warps");
        for (label, target) in [
            ("Lantern Courtyard", WARP_COURTYARD),
            ("Hearth Square", WARP_HEARTH),
            ("Install Desk", WARP_INSTALL),
            ("Mod Forge (7)", WARP_FORGE),
            ("Excuses Garden", WARP_GARDEN),
            ("Grand Library (12)", WARP_LIBRARY),
        ] {
            let b: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            b.set_type("button");
            b.set_class_name("rpg-btn");
            b.set_text_content(Some(&format!("✦ {label}")));
            let rc = Rc::clone(app_rc);
            let _ = on(&b, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.close_modal();
                a.sound.door_transition();
                let red = a.reduced;
                a.state.start_warp(target, red);
                if red {
                    a.on_warp_complete();
                }
            });
            let _ = warps.append_child(&b);
        }
        let _ = wrap.append_child(&warps);

        // Quick-warp grid to all 7 Mods + all 12 Library Families
        let sub = self.doc.create_element("div").unwrap();
        sub.set_class_name("rpg-map__cols");

        let f_col = self.doc.create_element("div").unwrap();
        f_col.set_inner_html(r#"<h3 class="rpg-section-title">Library Wings (12)</h3>"#);
        let f_list = self.doc.create_element("div").unwrap();
        f_list.set_class_name("rpg-chip-grid");
        for f in &self.catalog.families {
            let b: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            b.set_type("button");
            b.set_class_name("rpg-chip");
            let c = hex_rgb(FAMILY_COLORS[f.index.min(11)]);
            b.set_inner_html(&format!(r#"<span class="rpg-gem" style="background:{c}"></span>{}"#, esc(&f.title)));
            let idx = f.index;
            let rc = Rc::clone(app_rc);
            let _ = on(&b, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.close_modal();
                a.sound.door_transition();
                let red = a.reduced;
                a.state.start_warp(warp_for_family(idx), red);
                if red {
                    a.on_warp_complete();
                }
            });
            let _ = f_list.append_child(&b);
        }
        let _ = f_col.append_child(&f_list);

        let m_col = self.doc.create_element("div").unwrap();
        m_col.set_inner_html(r#"<h3 class="rpg-section-title">Mod Forge Pedestals (7)</h3>"#);
        let m_list = self.doc.create_element("div").unwrap();
        m_list.set_class_name("rpg-chip-grid");
        for (i, name) in MOD_LABELS.iter().enumerate() {
            let b: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            b.set_type("button");
            b.set_class_name("rpg-chip");
            let c = hex_rgb(MOD_COLORS[i]);
            b.set_inner_html(&format!(r#"<span class="rpg-gem" style="background:{c}"></span>{name}"#));
            let rc = Rc::clone(app_rc);
            let _ = on(&b, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.close_modal();
                a.sound.door_transition();
                let red = a.reduced;
                a.state.start_warp(warp_for_mod(i), red);
                if red {
                    a.on_warp_complete();
                }
            });
            let _ = m_list.append_child(&b);
        }
        let _ = m_col.append_child(&m_list);

        let _ = sub.append_child(&f_col);
        let _ = sub.append_child(&m_col);
        let _ = wrap.append_child(&sub);
        let _ = self.modal_body.append_child(&wrap);
    }

    fn open_codex(&mut self, app_rc: &Rc<RefCell<GameApp>>) {
        self.show_modal_shell(
            ModalKind::Codex,
            "Atelier Codex & Wardrobe",
            "Track stamps, discoveries, and swap your baker cloak",
            None,
        );
        let wrap = self.doc.create_element("div").unwrap();
        wrap.set_class_name("rpg-codex");

        // Stats strip
        let stats_html = format!(
            r#"<div class="rpg-codex__stats">
  <div><strong>{}/{}</strong><span>Skills</span></div>
  <div><strong>{}/7</strong><span>Mods</span></div>
  <div><strong>{}/5</strong><span>Districts</span></div>
  <div><strong>{}</strong><span>Mochi Pets</span></div>
  <div><strong>{}/8</strong><span>Stamps</span></div>
</div>"#,
            self.codex.discovered_skills.len(),
            self.catalog.skills.len(),
            self.codex.discovered_mods.len(),
            self.codex.districts_count(),
            self.codex.cat_pets,
            self.codex.stamps_count()
        );
        wrap.set_inner_html(&stats_html);

        // Outfits palette selector
        let o_head = self.doc.create_element("h3").unwrap();
        o_head.set_class_name("rpg-section-title");
        o_head.set_text_content(Some("Baker-Mage Wardrobe"));
        let _ = wrap.append_child(&o_head);

        let o_row = self.doc.create_element("div").unwrap();
        o_row.set_class_name("rpg-outfits");
        for outfit in Outfit::ALL {
            let b: HtmlButtonElement = self.doc.create_element("button").unwrap().unchecked_into();
            b.set_type("button");
            let active = self.codex.outfit == outfit;
            b.set_class_name(if active { "rpg-outfit is-active" } else { "rpg-outfit" });
            b.set_inner_html(&format!(
                r#"<span class="rpg-gem" style="background:{}"></span>{}"#,
                outfit.swatch_hex(),
                outfit.name()
            ));
            let rc = Rc::clone(app_rc);
            let _ = on(&b, "click", move |_: Event| {
                let mut a = rc.borrow_mut();
                a.codex.outfit = outfit;
                a.state.outfit = outfit;
                a.state.trigger_sparkle();
                a.sound.stamp_fanfare();
                save_codex(&a.codex);
                a.open_codex(&rc);
                if a.reduced {
                    a.render_once();
                }
            });
            let _ = o_row.append_child(&b);
        }
        let _ = wrap.append_child(&o_row);

        // 8 Atelier Stamps
        let s_head = self.doc.create_element("h3").unwrap();
        s_head.set_class_name("rpg-section-title");
        s_head.set_text_content(Some("Atelier Stamps"));
        let _ = wrap.append_child(&s_head);

        let s_grid = self.doc.create_element("div").unwrap();
        s_grid.set_class_name("rpg-stamps");
        for (i, st) in STAMPS.iter().enumerate() {
            let got = self.codex.stamp_unlocked(i);
            let card = self.doc.create_element("div").unwrap();
            card.set_class_name(if got { "rpg-stamp is-unlocked" } else { "rpg-stamp" });
            card.set_inner_html(&format!(
                r#"<span class="rpg-stamp__icon">{}</span><strong>{}</strong><span>{}</span>"#,
                if got { "★" } else { "☆" },
                esc(st.title),
                esc(st.hint)
            ));
            let _ = s_grid.append_child(&card);
        }
        let _ = wrap.append_child(&s_grid);

        let _ = self.modal_body.append_child(&wrap);
    }

    fn handle_hash(&mut self, hash: &str, app_rc: &Rc<RefCell<GameApp>>) {
        let h = hash.trim_start_matches('#');
        if h == "classic" {
            self.set_game_mode(false);
            return;
        }
        self.close_all_overlays();
        if !self.game_mode && !h.is_empty() {
            self.set_game_mode(true);
        }
        if let Some(slug) = h.strip_prefix("skill=") {
            if let Some(sk) = self.catalog.skills.iter().find(|s| s.slug == slug).cloned() {
                self.state.apply_warp(warp_for_family(sk.family_idx));
                let before = self.codex.stamps_mask();
                self.codex.mark_district(District::GrandLibrary);
                self.codex.mark_skill(&sk.slug);
                self.award_stamp_check(before);
                let fam_title = self.catalog.families.get(sk.family_idx).map_or("", |f| f.title.as_str()).to_string();
                self.open_reader(sk.href, sk.name, fam_title, app_rc, false);
            }
        } else if let Some(slug) = h.strip_prefix("mod=") {
            if let Some(idx) = MOD_SLUGS.iter().position(|m| *m == slug) {
                self.state.apply_warp(warp_for_mod(idx));
                let before = self.codex.stamps_mask();
                self.codex.mark_district(District::ModForge);
                self.codex.mark_mod(slug);
                self.award_stamp_check(before);
                let url = format!("{}/mods/{slug}/", self.catalog.base_path);
                self.open_reader(url, format!("Mod: {slug}"), MOD_SUMMARIES[idx].into(), app_rc, false);
            }
        } else if let Some(slug) = h.strip_prefix("family=") {
            if let Some(f) = self.catalog.families.iter().find(|f| f.slug == slug) {
                let idx = f.index;
                self.state.apply_warp(warp_for_family(idx));
                self.codex.mark_district(District::GrandLibrary);
                self.open_grimoire(Some(idx), app_rc);
            }
        } else if h == "skills" {
            self.state.apply_warp(WARP_LIBRARY);
            self.codex.mark_district(District::GrandLibrary);
            self.sync_hud_stats();
            self.open_grimoire(None, app_rc);
        } else if h == "zone=library" {
            self.state.apply_warp(WARP_LIBRARY);
            self.codex.mark_district(District::GrandLibrary);
            self.sync_hud_stats();
        } else if h == "zone=forge" {
            self.state.apply_warp(WARP_FORGE);
            self.codex.mark_district(District::ModForge);
            self.sync_hud_stats();
        } else if h == "zone=hearth" {
            self.state.apply_warp(WARP_HEARTH);
            self.codex.mark_district(District::HearthSquare);
            self.sync_hud_stats();
        } else if h == "zone=tavern" || h == "excuses" {
            self.state.apply_warp(WARP_GARDEN);
            self.codex.mark_district(District::ExcusesGarden);
            self.sync_hud_stats();
            if h == "excuses" {
                self.run_action(GameAction::OpenExcuses, app_rc);
            }
        } else if h == "install" {
            self.state.apply_warp(WARP_INSTALL);
            self.codex.mark_district(District::HearthSquare);
            self.open_install(0, app_rc);
        } else if h == "map" {
            self.open_map(app_rc);
        } else if h == "zone=courtyard" {
            self.state.apply_warp(WARP_COURTYARD);
            self.sync_hud_stats();
        } else if let Some(f) = self.catalog.families.iter().find(|f| f.slug == h) {
            let idx = f.index;
            self.state.apply_warp(warp_for_family(idx));
            self.open_grimoire(Some(idx), app_rc);
        }
        save_codex(&self.codex);
        if self.reduced {
            self.render_once();
        }
    }
}

pub fn init() -> Result<(), JsValue> {
    let doc = document()?;
    let Some(stage_el) = doc.query_selector("[data-courtyard]")? else {
        // Non-landing page: mount the `[◀ Back to World]` floating pixel dock & record discovery.
        return init_subpage_return_dock();
    };
    let Some(canvas_el) = stage_el.query_selector(".courtyard__canvas")? else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas_el.dyn_into()?;
    let stage: HtmlElement = stage_el.clone().dyn_into()?;

    let codex = load_codex();
    let Some(renderer) = Renderer::new(&canvas) else {
        stage_el.set_attribute("data-courtyard-state", "fallback")?;
        return Ok(());
    };
    stage_el.set_attribute("data-courtyard-state", "live")?;

    let catalog = scrape_catalog(&doc);
    let sound = SoundEngine::load();
    let reduced = prefers_reduced_motion();
    let start_day = is_flour_theme(&doc);
    let state = WorldState::new(start_day, codex.outfit);
    let atlas_url = stage_el
        .get_attribute("data-atlas")
        .unwrap_or_else(|| format!("{}/assets/atelier-atlas.png", catalog.base_path));

    // Hide the old minimal hero toast/controls inside `.courtyard` — superseded by full RPG HUD.
    if let Ok(Some(old_ctrl)) = stage_el.query_selector(".courtyard__controls") {
        let _ = old_ctrl.set_attribute("hidden", "");
    }

    // --- Mount Projected World Markers layer ---
    let markers_layer = doc.create_element("div")?;
    markers_layer.set_class_name("rpg-markers");
    let mut marker_items = Vec::new();
    for _ in 0..16 {
        let b: HtmlButtonElement = doc.create_element("button")?.unchecked_into();
        b.set_type("button");
        b.set_class_name("rpg-marker");
        b.set_hidden(true);
        markers_layer.append_child(&b)?;
        marker_items.push(b);
    }
    let prompt_btn: HtmlButtonElement = doc.create_element("button")?.unchecked_into();
    prompt_btn.set_type("button");
    prompt_btn.set_class_name("rpg-prompt");
    prompt_btn.set_hidden(true);
    markers_layer.append_child(&prompt_btn)?;
    stage.append_child(&markers_layer)?;

    // --- Mount Persistent RPG HUD overlay ---
    let hud: HtmlElement = doc.create_element("div")?.unchecked_into();
    hud.set_class_name("rpg-hud");
    hud.set_inner_html(&format!(
        r#"<div class="rpg-top">
  <div class="rpg-zone-plaque">
    <strong class="rpg-zone-plaque__name" data-rpg-zone>Lantern Courtyard</strong>
    <span class="rpg-zone-plaque__sub" data-rpg-zone-sub>The Atelier Plaza</span>
  </div>
  <button type="button" class="rpg-stats-btn" data-rpg-stats aria-label="Open Atelier Codex">★ 0/104 · 0/8</button>
</div>
<p class="rpg-toast" data-rpg-toast aria-live="polite" hidden></p>
<div class="rpg-dpad" data-rpg-dpad role="group" aria-label="Directional pad">
  <svg class="rpg-dpad__well-svg" viewBox="0 0 40 40" shape-rendering="crispEdges" aria-hidden="true">
    <path class="rpg-dpad__well-edge" d="M14 0h12v1h4v1h2v1h2v1h1v1h1v1h1v2h1v2h1v4h1v12h-1v4h-1v2h-1v2h-1v1h-1v1h-1v1h-2v1h-2v1h-4v1H14v-1h-4v-1H8v-1H6v-1H5v-1H4v-1H3v-2H2v-2H1v-4H0V14h1v-4h1V8h1V6h1V5h1V4h1V3h2V2h2V1h4z"/>
    <path class="rpg-dpad__well-rim" d="M14 1h12v1h4v1h2v1h2v1h1v1h1v2h1v2h1v4h1v12h-1v4h-1v2h-1v2h-1v1h-1v1h-2v1h-2v1h-4v1H14v-1h-4v-1H8v-1H6v-1H5v-1H4v-2H3v-2H2v-4H1V14h1v-4h1V8h1V6h1V5h1V4h2V3h2V2h4z"/>
    <path class="rpg-dpad__well-bg" d="M14 2h12v1h4v1h2v1h2v1h1v2h1v2h1v4h1v12h-1v4h-1v2h-1v2h-1v1h-2v1h-2v1h-4v1H14v-1h-4v-1h-2v-1h-2v-1h-1v-2h-1v-2h-1v-4h-1V14h1v-4h1v-2h1v-2h1v-1h2v-1h2v-1h4z"/>
    <rect class="rpg-dpad__diag-socket" x="8" y="8" width="4" height="4"/>
    <rect class="rpg-dpad__diag-socket" x="28" y="8" width="4" height="4"/>
    <rect class="rpg-dpad__diag-socket" x="8" y="28" width="4" height="4"/>
    <rect class="rpg-dpad__diag-socket" x="28" y="28" width="4" height="4"/>
    <rect class="rpg-dpad__diag rpg-dpad__diag--ul" x="9" y="9" width="2" height="2"/>
    <rect class="rpg-dpad__diag rpg-dpad__diag--ur" x="29" y="9" width="2" height="2"/>
    <rect class="rpg-dpad__diag rpg-dpad__diag--dl" x="9" y="29" width="2" height="2"/>
    <rect class="rpg-dpad__diag rpg-dpad__diag--dr" x="29" y="29" width="2" height="2"/>
  </svg>
  <div class="rpg-dpad__rocker" aria-hidden="true">
    <svg class="rpg-dpad__cross-svg" viewBox="0 0 40 40" shape-rendering="crispEdges">
      <path class="rpg-dpad__outline" d="M14 2h12v1h1v10h10v1h1v12h-1v1H27v10h-1v1H14v-1h-1V27H3v-1H2V14h1v-1h10V3h1z"/>
      <path class="rpg-dpad__skirt" d="M14 3h12v11h11v12H26v11H14V26H3V14h11z"/>
      <path class="rpg-dpad__body" d="M14 3h12v11h11v10H26v11H14V24H3V14h11z"/>
      <rect class="rpg-dpad__hi" x="15" y="3" width="10" height="1"/>
      <rect class="rpg-dpad__hi" x="4" y="14" width="10" height="1"/>
      <rect class="rpg-dpad__hi" x="26" y="14" width="10" height="1"/>
      <rect class="rpg-dpad__hi" x="14" y="4" width="1" height="10"/>
      <rect class="rpg-dpad__hi" x="3" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__hi" x="14" y="24" width="1" height="10"/>
      <rect class="rpg-dpad__lo" x="25" y="4" width="1" height="10"/>
      <rect class="rpg-dpad__lo" x="36" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__lo" x="25" y="24" width="1" height="10"/>
      <rect class="rpg-dpad__lo" x="4" y="23" width="10" height="1"/>
      <rect class="rpg-dpad__lo" x="26" y="23" width="10" height="1"/>
      <rect class="rpg-dpad__lo" x="15" y="34" width="10" height="1"/>
      <rect class="rpg-dpad__press rpg-dpad__press--up" x="15" y="4" width="10" height="10"/>
      <rect class="rpg-dpad__press rpg-dpad__press--down" x="15" y="24" width="10" height="10"/>
      <rect class="rpg-dpad__press rpg-dpad__press--left" x="4" y="15" width="10" height="8"/>
      <rect class="rpg-dpad__press rpg-dpad__press--right" x="26" y="15" width="10" height="8"/>
      <rect class="rpg-dpad__groove" x="16" y="10" width="8" height="1"/>
      <rect class="rpg-dpad__ridge-hi" x="16" y="11" width="8" height="1"/>
      <rect class="rpg-dpad__groove" x="16" y="12" width="8" height="1"/>
      <rect class="rpg-dpad__ridge-hi" x="16" y="13" width="8" height="1"/>
      <rect class="rpg-dpad__groove" x="16" y="25" width="8" height="1"/>
      <rect class="rpg-dpad__ridge-hi" x="16" y="26" width="8" height="1"/>
      <rect class="rpg-dpad__groove" x="16" y="27" width="8" height="1"/>
      <rect class="rpg-dpad__ridge-hi" x="16" y="28" width="8" height="1"/>
      <rect class="rpg-dpad__groove" x="10" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__ridge-hi" x="11" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__groove" x="12" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__ridge-hi" x="13" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__groove" x="26" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__ridge-hi" x="27" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__groove" x="28" y="15" width="1" height="8"/>
      <rect class="rpg-dpad__ridge-hi" x="29" y="15" width="1" height="8"/>
      <path class="rpg-dpad__dimple-dark" d="M18 15h4v1h1v1h1v4h-1v1h-1v1h-4v-1h-1v-1h-1v-4h1v-1h1z"/>
      <path class="rpg-dpad__dimple-mid" d="M18 16h4v1h1v4h-1v1h-4v-1h-1v-4h1z"/>
      <rect class="rpg-dpad__dimple-hi" x="22" y="19" width="1" height="2"/>
      <rect class="rpg-dpad__dimple-hi" x="19" y="21" width="3" height="1"/>
      <path class="rpg-dpad__pip" d="M19 5h2v1h1v1h1v1h-6V7h1V6h1z"/>
      <path class="rpg-dpad__pip" d="M17 30h6v1h-1v1h-1v1h-2v-1h-1v-1h-1z"/>
      <path class="rpg-dpad__pip" d="M5 18h1v-1h1v-1h1v6H7v-1H6v-1H5z"/>
      <path class="rpg-dpad__pip" d="M32 16h1v1h1v1h1v2h-1v1h-1v1h-1z"/>
      <path class="rpg-dpad__pip-lit rpg-dpad__pip-lit--up" d="M19 5h2v1h1v1h1v1h-6V7h1V6h1z"/>
      <path class="rpg-dpad__pip-lit rpg-dpad__pip-lit--down" d="M17 30h6v1h-1v1h-1v1h-2v-1h-1v-1h-1z"/>
      <path class="rpg-dpad__pip-lit rpg-dpad__pip-lit--left" d="M5 18h1v-1h1v-1h1v6H7v-1H6v-1H5z"/>
      <path class="rpg-dpad__pip-lit rpg-dpad__pip-lit--right" d="M32 16h1v1h1v1h1v2h-1v1h-1v1h-1z"/>
    </svg>
  </div>
  <button type="button" class="rpg-dpad__hit rpg-dpad__hit--up" data-dir="0" aria-label="Walk up"></button>
  <button type="button" class="rpg-dpad__hit rpg-dpad__hit--left" data-dir="2" aria-label="Walk left"></button>
  <button type="button" class="rpg-dpad__hit rpg-dpad__hit--right" data-dir="3" aria-label="Walk right"></button>
  <button type="button" class="rpg-dpad__hit rpg-dpad__hit--down" data-dir="1" aria-label="Walk down"></button>
</div>
<button type="button" class="rpg-act-btn" data-rpg-act aria-label="Interact">E</button>
<nav class="rpg-dock" aria-label="Game controls">
  <button type="button" class="rpg-dock__btn" data-rpg-map><span class="rpg-kbd">M</span> Map</button>
  <button type="button" class="rpg-dock__btn" data-rpg-grimoire><span class="rpg-kbd">/</span> Grimoire</button>
  <button type="button" class="rpg-dock__btn" data-rpg-install><span class="rpg-kbd">I</span> Install</button>
  <button type="button" class="rpg-dock__btn" data-rpg-codex><span class="rpg-kbd">C</span> Codex</button>
  <button type="button" class="rpg-dock__btn" data-rpg-sound aria-pressed="false">{}</button>
  <button type="button" class="rpg-dock__btn" data-rpg-classic>≡ Classic</button>
</nav>"#,
        sound.mode.label()
    ));
    stage.append_child(&hud)?;

    // --- Mount Dialogue Box ---
    let dlg_root: HtmlElement = doc.create_element("div")?.unchecked_into();
    dlg_root.set_class_name("rpg-dialogue");
    dlg_root.set_hidden(true);
    dlg_root.set_attribute("role", "dialog")?;
    dlg_root.set_attribute("aria-label", "Character dialogue")?;
    dlg_root.set_inner_html(
        r#"<div class="rpg-dialogue__box">
  <div class="rpg-dialogue__portrait"><canvas class="rpg-dialogue__canvas"></canvas></div>
  <div class="rpg-dialogue__main">
    <div class="rpg-dialogue__head">
      <strong data-dlg-name></strong>
      <span data-dlg-role></span>
    </div>
    <div class="rpg-dialogue__content"></div>
  </div>
</div>"#,
    );
    stage.append_child(&dlg_root)?;

    // --- Mount Modal Overlay (Grimoire / Reader / Hearth / Install / Crumb / Map / Codex) ---
    let modal_root: HtmlElement = doc.create_element("div")?.unchecked_into();
    modal_root.set_class_name("rpg-modal-backdrop");
    modal_root.set_hidden(true);
    modal_root.set_inner_html(
        r#"<div class="rpg-modal" role="dialog" aria-modal="true" aria-labelledby="rpg-modal-title">
  <div class="rpg-modal__head">
    <div class="rpg-modal__titles">
      <button type="button" class="rpg-btn rpg-modal__back" data-rpg-back hidden>◀ Back</button>
      <div>
        <h2 class="rpg-modal__title" id="rpg-modal-title" data-rpg-mtitle></h2>
        <p class="rpg-modal__sub" data-rpg-msub></p>
      </div>
    </div>
    <div class="rpg-modal__actions">
      <a class="rpg-btn" data-rpg-ext hidden>Full Page ↗</a>
      <button type="button" class="rpg-btn rpg-btn--close" data-rpg-close aria-label="Close">✕</button>
    </div>
  </div>
  <div class="rpg-modal__body" data-rpg-mbody></div>
</div>"#,
    );
    doc.body().ok_or_else(|| JsValue::from_str("no body"))?.append_child(&modal_root)?;

    // --- Floating "Play World" button when Classic View is active ---
    let play_fab: HtmlButtonElement = doc.create_element("button")?.unchecked_into();
    play_fab.set_type("button");
    play_fab.set_class_name("rpg-play-fab");
    play_fab.set_text_content(Some("▶ Play World"));
    play_fab.set_hidden(true);
    doc.body().ok_or_else(|| JsValue::from_str("no body"))?.append_child(&play_fab)?;

    let q_html = |root: &Element, sel: &str| -> HtmlElement {
        root.query_selector(sel).ok().flatten().unwrap().unchecked_into()
    };
    let q_btn = |root: &Element, sel: &str| -> HtmlButtonElement {
        root.query_selector(sel).ok().flatten().unwrap().unchecked_into()
    };

    let app = Rc::new(RefCell::new(GameApp {
        doc: doc.clone(),
        canvas: canvas.clone(),
        renderer,
        atlas_img: None,
        state,
        sound,
        codex,
        catalog,
        reduced,
        game_mode: false,
        hud: hud.clone(),
        dpad: q_html(&hud, "[data-rpg-dpad]"),
        dpad_pointer: None,
        zone_name: q_html(&hud, "[data-rpg-zone]"),
        zone_sub: q_html(&hud, "[data-rpg-zone-sub]"),
        stats_btn: q_btn(&hud, "[data-rpg-stats]"),
        sound_btn: q_btn(&hud, "[data-rpg-sound]"),
        toast: q_html(&hud, "[data-rpg-toast]"),
        toast_timer: 0.0,
        play_fab: play_fab.clone(),
        markers: MarkerPool {
            items: marker_items.clone(),
            prompt: prompt_btn.clone(),
        },
        marker_targets: vec![None; marker_items.len()],
        dlg_root: dlg_root.clone(),
        dlg_canvas: dlg_root.query_selector(".rpg-dialogue__canvas")?.unwrap().unchecked_into(),
        dlg_name: q_html(&dlg_root, "[data-dlg-name]"),
        dlg_role: q_html(&dlg_root, "[data-dlg-role]"),
        dialogue: None,
        modal_root: modal_root.clone(),
        modal_title: q_html(&modal_root, "[data-rpg-mtitle]"),
        modal_sub: q_html(&modal_root, "[data-rpg-msub]"),
        modal_body: q_html(&modal_root, "[data-rpg-mbody]"),
        modal_ext_link: modal_root.query_selector("[data-rpg-ext]")?.unwrap().unchecked_into(),
        modal_back_btn: q_btn(&modal_root, "[data-rpg-back]"),
        modal_kind: ModalKind::None,
        reader_history: Vec::new(),
        grimoire_query: String::new(),
        map_canvas: None,
        last_ts: 0.0,
        marker_tick: 0.0,
        raf: None,
    }));

    // Enter World mode unless explicitly `#classic`
    let initial_hash = window()?.location().hash().unwrap_or_default();
    if initial_hash == "#classic" {
        app.borrow_mut().set_game_mode(false);
    } else {
        app.borrow_mut().set_game_mode(true);
        if !initial_hash.is_empty() {
            app.borrow_mut().handle_hash(&initial_hash, &app);
        }
    }
    app.borrow().sync_hud_stats();
    app.borrow_mut().render_once();

    // Load the packed 1024x512 Game Boy Advance pixel-art atlas PNG asynchronously.
    {
        let img = HtmlImageElement::new()?;
        let rc = Rc::clone(&app);
        let stage_flag = stage.clone();
        let img_ok = img.clone();
        on(img.as_ref(), "load", move |_: Event| {
            let mut a = rc.borrow_mut();
            if a.renderer.upload_atlas_image(&img_ok) {
                a.atlas_img = Some(img_ok.clone());
                let _ = stage_flag.set_attribute("data-atlas-loaded", "true");
                if let Some(dlg) = a.dialogue.as_ref() {
                    paint_portrait(&a.dlg_canvas, a.atlas_img.as_ref(), dlg.script.portrait);
                }
                a.render_once();
            }
        })?;
        img.set_src(&atlas_url);
    }

    // --- Wire dock & modal buttons ---
    {
        let rc = Rc::clone(&app);
        on(&play_fab, "click", move |_: Event| {
            set_hash("");
            let mut a = rc.borrow_mut();
            a.sound.door_transition();
            a.set_game_mode(true);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-classic]"), "click", move |_: Event| {
            set_hash("#classic");
            let mut a = rc.borrow_mut();
            a.sound.menu_close();
            a.set_game_mode(false);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-map]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_confirm();
            a.open_map(&rc);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-grimoire]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_confirm();
            a.open_grimoire(None, &rc);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-install]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_confirm();
            a.open_install(0, &rc);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-codex]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_confirm();
            a.open_codex(&rc);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-stats]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_confirm();
            a.open_codex(&rc);
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-sound]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.cycle();
            a.sync_hud_stats();
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&hud, "[data-rpg-act]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            if let Some(near) = a.state.near_spot {
                a.interact(near.id, &rc);
            }
        })?;
    }

    // Unified analog-core GBA cross D-Pad with pointer capture for 360° thumb rolling
    {
        let dpad_el = app.borrow().dpad.clone();
        let apply_pointer = |rc: &Rc<RefCell<GameApp>>, el: &HtmlElement, cx: i32, cy: i32| {
            let rect = el.get_bounding_client_rect();
            let rx = (rect.width() * 0.5).max(1.0);
            let ry = (rect.height() * 0.5).max(1.0);
            let nx = ((cx as f64 - (rect.left() + rx)) / rx) as f32;
            let ny = ((cy as f64 - (rect.top() + ry)) / ry) as f32;
            let mut a = rc.borrow_mut();
            a.state.joy = dpad_joystick_from_offset(nx, ny);
            a.sync_dpad_visuals();
            if a.reduced && a.state.joy != (0.0, 0.0) {
                let (_, ch, done) = a.state.step(0.08);
                if done {
                    a.on_warp_complete();
                } else if let Some(d) = ch {
                    let before = a.codex.stamps_mask();
                    if a.codex.mark_district(d) {
                        a.show_toast(&format!("Entered {}", d.name()));
                    }
                    a.award_stamp_check(before);
                }
                a.render_once();
            }
        };

        {
            let rc = Rc::clone(&app);
            let el = dpad_el.clone();
            on(&dpad_el, "pointerdown", move |ev: PointerEvent| {
                ev.prevent_default();
                ev.stop_propagation();
                {
                    let mut a = rc.borrow_mut();
                    if !a.game_mode || a.dialogue.is_some() || a.modal_kind != ModalKind::None {
                        return;
                    }
                    a.dpad_pointer = Some(ev.pointer_id());
                    let _ = el.set_pointer_capture(ev.pointer_id());
                }
                apply_pointer(&rc, &el, ev.client_x(), ev.client_y());
            })?;
        }
        {
            let rc = Rc::clone(&app);
            let el = dpad_el.clone();
            on(&dpad_el, "pointermove", move |ev: PointerEvent| {
                let captured = {
                    let a = rc.borrow();
                    a.dpad_pointer == Some(ev.pointer_id())
                };
                if !captured {
                    return;
                }
                ev.prevent_default();
                let allowed = {
                    let a = rc.borrow();
                    a.game_mode && a.dialogue.is_none() && a.modal_kind == ModalKind::None
                };
                if !allowed {
                    rc.borrow_mut().clear_movement_keys();
                    return;
                }
                apply_pointer(&rc, &el, ev.client_x(), ev.client_y());
            })?;
        }
        for evt_name in ["pointerup", "pointercancel", "lostpointercapture"] {
            let rc = Rc::clone(&app);
            let el = dpad_el.clone();
            on(&dpad_el, evt_name, move |ev: PointerEvent| {
                let mut a = rc.borrow_mut();
                if a.dpad_pointer == Some(ev.pointer_id()) {
                    let _ = el.release_pointer_capture(ev.pointer_id());
                    a.clear_movement_keys();
                }
            })?;
        }

        // Keyboard fallback on accessible transparent arm buttons
        for d in 0..4usize {
            if let Ok(Some(btn)) = dpad_el.query_selector(&format!("[data-dir='{d}']")) {
                let rc_kd = Rc::clone(&app);
                on(&btn, "keydown", move |ev: KeyboardEvent| {
                    let k = ev.key();
                    if k != "Enter" && k != " " {
                        return;
                    }
                    ev.prevent_default();
                    let mut a = rc_kd.borrow_mut();
                    if !a.game_mode || a.dialogue.is_some() || a.modal_kind != ModalKind::None {
                        return;
                    }
                    a.state.keys[d] = true;
                    a.sync_dpad_visuals();
                    if a.reduced {
                        let (_, ch, done) = a.state.step(0.08);
                        if done {
                            a.on_warp_complete();
                        } else if let Some(dist) = ch {
                            let before = a.codex.stamps_mask();
                            if a.codex.mark_district(dist) {
                                a.show_toast(&format!("Entered {}", dist.name()));
                            }
                            a.award_stamp_check(before);
                        }
                        a.render_once();
                    }
                })?;
                let rc_ku = Rc::clone(&app);
                on(&btn, "keyup", move |ev: KeyboardEvent| {
                    let k = ev.key();
                    if k != "Enter" && k != " " {
                        return;
                    }
                    let mut a = rc_ku.borrow_mut();
                    a.state.keys[d] = false;
                    a.sync_dpad_visuals();
                })?;
                let rc_bl = Rc::clone(&app);
                on(&btn, "blur", move |_: Event| {
                    let mut a = rc_bl.borrow_mut();
                    a.state.keys[d] = false;
                    a.sync_dpad_visuals();
                })?;
            }
        }
    }

    // Modal controls
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&modal_root, "[data-rpg-close]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            a.sound.menu_close();
            a.close_modal();
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&q_btn(&modal_root, "[data-rpg-back]"), "click", move |_: Event| {
            let mut a = rc.borrow_mut();
            if let Some((u, t, s)) = a.reader_history.pop() {
                a.sound.menu_move();
                a.open_reader(u, t, s, &rc, false);
            }
        })?;
    }
    {
        let rc = Rc::clone(&app);
        let backdrop = modal_root.clone();
        on(&modal_root, "click", move |ev: Event| {
            if ev.target().as_ref() == Some(backdrop.as_ref()) {
                let mut a = rc.borrow_mut();
                a.sound.menu_close();
                a.close_modal();
            }
        })?;
    }

    // Projected markers click-to-walk & interact
    for (idx, btn) in marker_items.iter().enumerate() {
        let rc = Rc::clone(&app);
        on(btn, "click", move |ev: Event| {
            ev.stop_propagation();
            let mut a = rc.borrow_mut();
            if let Some(spot) = a.marker_targets.get(idx).and_then(|s| *s) {
                a.sound.menu_move();
                a.state.walk_to_spot(spot);
                if a.reduced {
                    a.state.baker_x = spot.approach_x;
                    a.state.baker_z = spot.approach_z;
                    a.interact(spot.id, &rc);
                }
            }
        })?;
    }
    {
        let rc = Rc::clone(&app);
        on(&prompt_btn, "click", move |ev: Event| {
            ev.stop_propagation();
            let mut a = rc.borrow_mut();
            if let Some(near) = a.state.near_spot {
                a.interact(near.id, &rc);
            }
        })?;
    }

    // Intercept header `#skills` link while in Game Mode so clicking Skills warps into the Library!
    if let Ok(Some(skills_nav)) = doc.query_selector("header a[href$='#skills']") {
        let rc = Rc::clone(&app);
        on(&skills_nav, "click", move |ev: Event| {
            let mut a = rc.borrow_mut();
            if a.game_mode {
                ev.prevent_default();
                a.sound.door_transition();
                let red = a.reduced;
                a.state.start_warp(WARP_LIBRARY, red);
                a.open_grimoire(None, &rc);
            }
        })?;
    }

    // Canvas click-to-walk / click-spot interaction
    {
        let rc = Rc::clone(&app);
        let cv = canvas.clone();
        on(&canvas, "pointerdown", move |ev: PointerEvent| {
            if ev.button() != 0 {
                return;
            }
            let mut a = rc.borrow_mut();
            if !a.game_mode || a.dialogue.is_some() || a.modal_kind != ModalKind::None {
                return;
            }
            let rect = cv.get_bounding_client_rect();
            let nx = ((ev.client_x() as f64 - rect.left()) / rect.width().max(1.0)) as f32 * 2.0 - 1.0;
            let ny = 1.0 - ((ev.client_y() as f64 - rect.top()) / rect.height().max(1.0)) as f32 * 2.0;
            let aspect = (rect.width() / rect.height().max(1.0)) as f32;
            let (focus, hw, hh) = camera_focus_for(&a.state, aspect);
            let (wx, wz) = pick_ground(nx, ny, hw, hh, focus);

            // Snap to a nearby interactive spot if clicked directly on it!
            let hit = spots_for(a.state.map).into_iter().find(|s| {
                ((wx - s.x).powi(2) + (wz - s.z).powi(2)).sqrt() <= s.radius * 0.95
            });
            if let Some(spot) = hit {
                a.state.walk_to_spot(spot);
                if a.reduced {
                    a.state.baker_x = spot.approach_x;
                    a.state.baker_z = spot.approach_z;
                    a.interact(spot.id, &rc);
                }
            } else {
                a.state.set_walk_target(wx, wz);
                if a.reduced {
                    a.state.step(0.16);
                    a.render_once();
                }
            }
        })?;
    }

    // Keyboard controls (safe around inputs, dialogue choice navigation, modal Esc)
    {
        let rc = Rc::clone(&app);
        let doc_k = doc.clone();
        on(window()?.as_ref(), "keydown", move |ev: KeyboardEvent| {
            if ev.meta_key() || ev.ctrl_key() || ev.alt_key() {
                return;
            }
            let key = ev.key();
            let mut a = rc.borrow_mut();
            if !a.game_mode {
                return;
            }

            if key == "Escape" {
                if a.dialogue.is_some() {
                    a.sound.menu_close();
                    a.close_dialogue();
                    return;
                }
                if a.modal_kind != ModalKind::None {
                    a.sound.menu_close();
                    a.close_modal();
                    return;
                }
                return;
            }

            if text_input_focused(&doc_k) {
                return;
            }

            // Dialogue keyboard navigation
            if a.dialogue.is_some() {
                match key.as_str() {
                    "ArrowUp" | "w" | "W" => {
                        ev.prevent_default();
                        if let Some(d) = a.dialogue.as_mut() {
                            let n = d.script.choices.len();
                            d.selected = (d.selected + n - 1) % n;
                        }
                        a.sound.menu_move();
                        a.render_dialogue_choices(&rc);
                    }
                    "ArrowDown" | "s" | "S" => {
                        ev.prevent_default();
                        if let Some(d) = a.dialogue.as_mut() {
                            let n = d.script.choices.len();
                            d.selected = (d.selected + 1) % n;
                        }
                        a.sound.menu_move();
                        a.render_dialogue_choices(&rc);
                    }
                    "Enter" | "e" | "E" | " " => {
                        ev.prevent_default();
                        let act = {
                            let d = a.dialogue.as_mut().unwrap();
                            let total = d.script.text.chars().count();
                            if d.shown_chars < total {
                                d.shown_chars = total;
                                d.el_text.set_text_content(Some(d.script.text));
                                None
                            } else {
                                Some(d.script.choices[d.selected].action)
                            }
                        };
                        if let Some(action) = act {
                            a.run_action(action, &rc);
                        }
                    }
                    _ => {}
                }
                return;
            }

            // Global quick-menu hotkeys
            if key == "m" || key == "M" {
                if a.modal_kind == ModalKind::Map {
                    a.close_modal();
                } else {
                    a.sound.menu_confirm();
                    a.open_map(&rc);
                }
                return;
            }
            if key == "/" {
                ev.prevent_default();
                a.sound.menu_confirm();
                a.open_grimoire(None, &rc);
                return;
            }
            if key == "i" || key == "I" {
                if matches!(a.modal_kind, ModalKind::Install { .. }) {
                    a.close_modal();
                } else {
                    a.sound.menu_confirm();
                    a.open_install(0, &rc);
                }
                return;
            }
            if key == "c" || key == "C" {
                if a.modal_kind == ModalKind::Codex {
                    a.close_modal();
                } else {
                    a.sound.menu_confirm();
                    a.open_codex(&rc);
                }
                return;
            }

            if a.modal_kind != ModalKind::None {
                return;
            }

            match key.as_str() {
                "w" | "W" | "ArrowUp" => {
                    ev.prevent_default();
                    a.state.keys[0] = true;
                    a.sync_dpad_visuals();
                }
                "s" | "S" | "ArrowDown" => {
                    ev.prevent_default();
                    a.state.keys[1] = true;
                    a.sync_dpad_visuals();
                }
                "a" | "A" | "ArrowLeft" => {
                    ev.prevent_default();
                    a.state.keys[2] = true;
                    a.sync_dpad_visuals();
                }
                "d" | "D" | "ArrowRight" => {
                    ev.prevent_default();
                    a.state.keys[3] = true;
                    a.sync_dpad_visuals();
                }
                "e" | "E" | "Enter" => {
                    if let Some(near) = a.state.near_spot {
                        ev.prevent_default();
                        a.interact(near.id, &rc);
                    }
                }
                _ => return,
            }
            if a.reduced {
                let (_, ch, done) = a.state.step(0.08);
                if done {
                    a.on_warp_complete();
                } else if let Some(d) = ch {
                    let before = a.codex.stamps_mask();
                    if a.codex.mark_district(d) {
                        a.show_toast(&format!("Entered {}", d.name()));
                    }
                    a.award_stamp_check(before);
                }
                a.render_once();
            }
        })?;
    }

    {
        let rc = Rc::clone(&app);
        on(window()?.as_ref(), "keyup", move |ev: KeyboardEvent| {
            let mut a = rc.borrow_mut();
            let changed = match ev.key().as_str() {
                "w" | "W" | "ArrowUp" => { a.state.keys[0] = false; true }
                "s" | "S" | "ArrowDown" => { a.state.keys[1] = false; true }
                "a" | "A" | "ArrowLeft" => { a.state.keys[2] = false; true }
                "d" | "D" | "ArrowRight" => { a.state.keys[3] = false; true }
                _ => false,
            };
            if changed {
                a.sync_dpad_visuals();
            }
        })?;
    }

    {
        let rc = Rc::clone(&app);
        on(window()?.as_ref(), "blur", move |_: Event| {
            rc.borrow_mut().clear_movement_keys();
        })?;
    }

    // Hash routing (Back/Forward)
    {
        let rc = Rc::clone(&app);
        on(window()?.as_ref(), "hashchange", move |_: Event| {
            let h = window().ok().and_then(|w| w.location().hash().ok()).unwrap_or_default();
            rc.borrow_mut().handle_hash(&h, &rc);
        })?;
    }

    // Sync day/night lighting live when the header theme toggle changes `data-theme`.
    {
        let rc = Rc::clone(&app);
        let doc_t = doc.clone();
        on_theme(move || {
            let mut a = rc.borrow_mut();
            let day = is_flour_theme(&doc_t);
            a.state.day_target = if day { 1.0 } else { 0.0 };
            if a.reduced {
                a.state.day_blend = a.state.day_target;
                a.render_once();
            }
        })?;
    }

    // Re-render on window resize
    {
        let rc = Rc::clone(&app);
        on(window()?.as_ref(), "resize", move |_: Event| {
            rc.borrow_mut().render_once();
        })?;
    }

    // Main animation loop (skipped under reduced motion)
    if !reduced {
        let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let g = Rc::clone(&f);
        let rc_loop = Rc::clone(&app);
        app.borrow_mut().raf = Some(Rc::clone(&f));

        *g.borrow_mut() = Some(Closure::new(move |ts: f64| {
            let mut a = rc_loop.borrow_mut();
            let dt = if a.last_ts == 0.0 {
                0.016
            } else {
                ((ts - a.last_ts) / 1000.0) as f32
            };
            a.last_ts = ts;

            let hidden = a.doc.hidden();
            if a.game_mode && !hidden {
                let (arrived, new_district, warp_done) = a.state.step(dt);
                let walking = a.state.walking;
                let wood = a.state.map == MapId::Library;
                a.sound.step_footstep(dt, walking, wood);
                a.sound.step_bgm(dt, false);

                if warp_done {
                    a.on_warp_complete();
                } else if let Some(d) = new_district {
                    let before = a.codex.stamps_mask();
                    if a.codex.mark_district(d) {
                        a.show_toast(&format!("Entered {}", d.name()));
                    }
                    a.award_stamp_check(before);
                }

                if let Some(id) = arrived {
                    a.interact(id, &rc_loop);
                }

                // Typewriter dialogue progression
                let mut blip_pitch: Option<f32> = None;
                if let Some(dlg) = a.dialogue.as_mut() {
                    let total = dlg.script.text.chars().count();
                    if dlg.shown_chars < total {
                        dlg.char_timer += dt;
                        while dlg.char_timer >= 0.022 && dlg.shown_chars < total {
                            dlg.char_timer -= 0.022;
                            dlg.shown_chars += 1;
                            if dlg.shown_chars % 3 == 0 {
                                blip_pitch = Some((dlg.shown_chars % 5) as f32 * 22.0);
                            }
                            let slice: String = dlg.script.text.chars().take(dlg.shown_chars).collect();
                            dlg.el_text.set_text_content(Some(&slice));
                        }
                    }
                }
                if let Some(p) = blip_pitch {
                    a.sound.talk_blip(p);
                }

                if a.toast_timer > 0.0 {
                    a.toast_timer -= dt;
                    if a.toast_timer <= 0.0 {
                        let _ = a.toast.set_attribute("hidden", "");
                    }
                }

                a.marker_tick += dt;
                a.render_once();
            }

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

    Ok(())
}

#[cfg(test)]
mod dpad_tests {
    use super::dpad_joystick_from_offset;

    #[test]
    fn deadzone_returns_zero_vector() {
        assert_eq!(dpad_joystick_from_offset(0.0, 0.0), (0.0, 0.0));
        assert_eq!(dpad_joystick_from_offset(0.09, -0.09), (0.0, 0.0));
    }

    #[test]
    fn half_press_and_edge_clamping_behave_like_analog_stick() {
        let (hx, hy) = dpad_joystick_from_offset(0.5, 0.0);
        assert!(hx > 0.4 && hx < 0.6, "hx={hx}");
        assert_eq!(hy, 0.0);

        let (ex, ey) = dpad_joystick_from_offset(1.0, 0.0);
        assert!((ex - 1.0).abs() < 1e-5 && ey.abs() < 1e-5);

        let (ox, oy) = dpad_joystick_from_offset(2.4, 0.0);
        assert!((ox - 1.0).abs() < 1e-5 && oy.abs() < 1e-5);
    }

    #[test]
    fn arbitrary_angle_is_preserved_and_clamped_to_unit_circle() {
        let (jx, jy) = dpad_joystick_from_offset(0.9, -0.35);
        let mag = (jx * jx + jy * jy).sqrt();
        assert!(mag <= 1.0 + 1e-5, "mag={mag}");
        let expected_ang = (-0.35_f32).atan2(0.9);
        let actual_ang = jy.atan2(jx);
        assert!((actual_ang - expected_ang).abs() < 1e-4, "{actual_ang} vs {expected_ang}");
    }
}
