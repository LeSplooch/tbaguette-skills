//! Game UI helpers: DOM catalog scraping, HTML-to-modal reader fetching,
//! procedural pixel World Map & NPC portrait canvas painting, HTML escaping,
//! and subpage "Back to Atelier World" dock.

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, Document, DomParser, Element, HtmlCanvasElement, HtmlElement,
    SupportedType,
};

use super::atlas::{ATLAS_SIZE, crop_cell};
use super::world::{
    CodexState, FAMILY_COLORS, MapId, MOD_COLORS, MOD_LABELS, MOD_SLUGS, mod_pos, shelf_pos,
};
use crate::dom::{document, on, select_within, then, window};

pub const CODEX_STORAGE_KEY: &str = "tbaguette-codex-v1";

#[derive(Clone, Debug)]
pub struct FamilyInfo {
    pub index: usize,
    pub slug: String,
    pub title: String,
    pub skill_count: usize,
}

#[derive(Clone, Debug)]
pub struct SkillInfo {
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub family_idx: usize,
    pub href: String,
    pub badge: Option<String>, // "new" | "updated"
    pub search_terms: String,
}

#[derive(Clone, Debug)]
pub struct Catalog {
    pub base_path: String,
    pub families: Vec<FamilyInfo>,
    pub skills: Vec<SkillInfo>,
    pub install_cmd: String,
    pub install_notes_html: String,
    pub graph_note: String,
    pub fresh_html: String,
    pub notes_html: String,
    pub unfold_note: String,
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn hex_rgb(c: [f32; 3]) -> String {
    let r = (c[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn detect_base_path(doc: &Document) -> String {
    let href = doc
        .query_selector("a.wordmark")
        .ok()
        .flatten()
        .and_then(|a| a.get_attribute("href"))
        .unwrap_or_default();
    let trimmed = href.trim_end_matches('/');
    trimmed.to_string()
}

pub fn extract_skill_slug(href: &str) -> Option<String> {
    let after = href.split("/skills/").nth(1)?;
    let slug = after.trim_matches('/').split('/').next()?;
    let slug = slug.split('#').next()?.split('?').next()?;
    (!slug.is_empty()).then(|| slug.to_string())
}

pub fn extract_mod_slug(href: &str) -> Option<String> {
    let after = href.split("/mods/").nth(1)?;
    let slug = after.trim_matches('/').split('/').next()?;
    let slug = slug.split('#').next()?.split('?').next()?;
    (!slug.is_empty()).then(|| slug.to_string())
}

pub fn scrape_catalog(doc: &Document) -> Catalog {
    let base_path = detect_base_path(doc);
    let mut families = Vec::new();
    let mut skills = Vec::new();

    if let Ok(sections) = doc.query_selector_all("[data-category-section]") {
        for i in 0..sections.length() {
            let Some(sec_el) = sections.item(i).and_then(|n| n.dyn_into::<Element>().ok()) else {
                continue;
            };
            let slug = sec_el.id();
            let title = sec_el
                .query_selector(".category-section__title")
                .ok()
                .flatten()
                .and_then(|e| e.text_content())
                .unwrap_or_else(|| slug.clone());
            let mut count = 0usize;
            if let Ok(cards) = select_within(&sec_el, "[data-search-card]") {
                for card in cards {
                    let href = card.get_attribute("href").unwrap_or_default();
                    let Some(s_slug) = extract_skill_slug(&href) else {
                        continue;
                    };
                    let name = card
                        .query_selector(".card__name")
                        .ok()
                        .flatten()
                        .and_then(|e| e.text_content())
                        .unwrap_or_else(|| s_slug.clone());
                    let summary = card
                        .query_selector(".card__summary")
                        .ok()
                        .flatten()
                        .and_then(|e| e.text_content())
                        .unwrap_or_default();
                    let badge = card
                        .query_selector(".change-badge")
                        .ok()
                        .flatten()
                        .and_then(|e| e.text_content())
                        .map(|t| t.trim().to_lowercase());
                    let search_terms = card
                        .get_attribute("data-search-terms")
                        .unwrap_or_else(|| format!("{} {} {}", name, summary, title).to_lowercase());
                    skills.push(SkillInfo {
                        slug: s_slug,
                        name: name.trim().to_string(),
                        summary: summary.trim().to_string(),
                        family_idx: i as usize,
                        href,
                        badge,
                        search_terms,
                    });
                    count += 1;
                }
            }
            families.push(FamilyInfo {
                index: i as usize,
                slug,
                title: title.trim().to_string(),
                skill_count: count,
            });
        }
    }

    let install_cmd = doc
        .query_selector(".install__command")
        .ok()
        .flatten()
        .and_then(|e| e.text_content())
        .unwrap_or_default()
        .trim()
        .to_string();

    let install_notes_html = doc
        .query_selector(".install-frame__notes")
        .ok()
        .flatten()
        .map(|e| e.inner_html())
        .unwrap_or_default();

    let graph_note = doc
        .query_selector(".counter__item--graph .counter__note")
        .ok()
        .flatten()
        .and_then(|e| e.text_content())
        .unwrap_or_else(|| "Cross-references between all skills, traced and drawn.".into());

    let fresh_html = doc
        .query_selector(".fresh__rail")
        .ok()
        .flatten()
        .map(|e| e.inner_html())
        .unwrap_or_default();

    let notes_html = doc
        .query_selector("[data-update-notes]")
        .ok()
        .flatten()
        .map(|e| e.inner_html())
        .unwrap_or_default();

    let unfold_note = doc
        .query_selector(".unfold")
        .ok()
        .flatten()
        .and_then(|e| e.get_attribute("aria-label"))
        .unwrap_or_default();

    Catalog {
        base_path,
        families,
        skills,
        install_cmd,
        install_notes_html,
        graph_note,
        fresh_html,
        notes_html,
        unfold_note,
    }
}

pub fn load_codex() -> CodexState {
    window()
        .ok()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(CODEX_STORAGE_KEY).ok().flatten())
        .map(|raw| CodexState::decode(&raw))
        .unwrap_or_default()
}

pub fn save_codex(codex: &CodexState) {
    if let Ok(w) = window()
        && let Ok(Some(s)) = w.local_storage()
    {
        let _ = s.set_item(CODEX_STORAGE_KEY, &codex.encode());
    }
}

/// Paints a crisp 32x32 pixel portrait cell from the procedural atlas onto a 2D `<canvas>`.
pub fn paint_portrait(canvas: &HtmlCanvasElement, atlas: &[u8], ox: usize, oy: usize) {
    canvas.set_width(32);
    canvas.set_height(32);
    let Ok(Some(raw)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = raw.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };
    ctx.clear_rect(0.0, 0.0, 32.0, 32.0);
    let cell = crop_cell(atlas, ox, oy, 32, 32);
    // Double-check bounds to match ATLAS_SIZE
    debug_assert_eq!(atlas.len(), ATLAS_SIZE * ATLAS_SIZE * 4);
    for y in 0..32usize {
        for x in 0..32usize {
            let i = (y * 32 + x) * 4;
            let a = cell[i + 3];
            if a < 20 {
                continue;
            }
            let r = cell[i];
            let g = cell[i + 1];
            let b = cell[i + 2];
            ctx.set_fill_style_str(&format!("rgb({r},{g},{b})"));
            ctx.fill_rect(x as f64, y as f64, 1.0, 1.0);
        }
    }
}

/// Draws the pixel-art overhead World Map of the Village (left) + Grand Grimoire Library (right).
pub fn paint_world_map(canvas: &HtmlCanvasElement, map: MapId, bx: f32, bz: f32) {
    canvas.set_width(320);
    canvas.set_height(190);
    let Ok(Some(raw)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = raw.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    // Deep twilight background
    ctx.set_fill_style_str("#14101c");
    ctx.fill_rect(0.0, 0.0, 320.0, 190.0);

    // Left panel: Village grounds (x: 10..186, y: 20..178)
    ctx.set_fill_style_str("#263022");
    ctx.fill_rect(10.0, 20.0, 176.0, 158.0);
    ctx.set_stroke_style_str("#9e7848");
    ctx.set_line_width(2.0);
    ctx.stroke_rect(10.0, 20.0, 176.0, 158.0);

    // Village coordinate mapper (x in -15..15, z in -8..12)
    let vx = |wx: f32| 10.0_f64 + ((wx as f64 + 15.0) / 30.0) * 176.0;
    let vz = |wz: f32| 20.0_f64 + ((wz as f64 + 8.0) / 20.0) * 158.0;

    // Districts flagstones
    ctx.set_fill_style_str("#565066");
    ctx.fill_rect(vx(-4.5), vz(-4.5), vx(4.8) - vx(-4.5), vz(4.8) - vz(-4.5)); // Courtyard
    ctx.set_fill_style_str("#615356");
    ctx.fill_rect(vx(-13.2), vz(-4.5), vx(-4.5) - vx(-13.2), vz(5.2) - vz(-4.5)); // Hearth Square
    ctx.set_fill_style_str("#52546c");
    ctx.fill_rect(vx(4.8), vz(-5.0), vx(13.2) - vx(4.8), vz(4.8) - vz(-5.0)); // Mod Forge
    ctx.set_fill_style_str("#4d534a");
    ctx.fill_rect(vx(-6.0), vz(4.8), vx(6.2) - vx(-6.0), vz(10.5) - vz(4.8)); // Excuses Garden

    // Cottage roof
    ctx.set_fill_style_str("#3c4362");
    ctx.fill_rect(vx(-4.2), vz(-7.4), vx(5.2) - vx(-4.2), vz(-4.0) - vz(-7.4));
    ctx.set_fill_style_str("#f3b34c");
    ctx.fill_rect(vx(0.2), vz(-4.2), 6.0, 4.0); // Doorway

    // Hearth Oven + Install Counter
    ctx.set_fill_style_str("#e27436");
    ctx.fill_rect(vx(-11.8), vz(-1.9), 12.0, 14.0);
    ctx.set_fill_style_str("#ffd275");
    ctx.fill_rect(vx(-9.4), vz(3.5), 10.0, 6.0);

    // Crumb sigil
    ctx.set_fill_style_str("#ffd275");
    ctx.fill_rect(vx(-0.35) - 5.0, vz(-0.45) - 5.0, 10.0, 10.0);
    ctx.set_fill_style_str("#251a14");
    ctx.fill_rect(vx(-0.35) - 3.0, vz(-0.45) - 3.0, 6.0, 6.0);
    ctx.set_fill_style_str("#ffd275");
    ctx.fill_rect(vx(-0.35) - 1.0, vz(-0.45) - 1.0, 2.0, 2.0);

    // 7 Mod Forge colored crystals
    for (i, c) in MOD_COLORS.iter().enumerate() {
        let (mx, mz, _, _) = mod_pos(i);
        ctx.set_fill_style_str(&hex_rgb(*c));
        ctx.fill_rect(vx(mx) - 3.0, vz(mz) - 3.0, 6.0, 6.0);
    }

    // Excuses Board + Wardrobe Chest
    ctx.set_fill_style_str("#c8635d");
    ctx.fill_rect(vx(-0.9), vz(8.2), 14.0, 5.0);
    ctx.set_fill_style_str("#d9a430");
    ctx.fill_rect(vx(-4.4), vz(7.2), 7.0, 6.0);

    // Right panel: Grand Grimoire Library (x: 196..310, y: 20..178)
    ctx.set_fill_style_str("#483022");
    ctx.fill_rect(196.0, 20.0, 114.0, 158.0);
    ctx.set_stroke_style_str("#9e7848");
    ctx.stroke_rect(196.0, 20.0, 114.0, 158.0);

    let lx = |wx: f32| 196.0_f64 + ((wx as f64 + 10.2) / 20.4) * 114.0;
    let lz = |wz: f32| 20.0_f64 + ((wz as f64 + 6.4) / 14.4) * 158.0;

    // Burgundy runner carpet + Exit Mat
    ctx.set_fill_style_str("#7c262c");
    ctx.fill_rect(lx(-1.1), lz(-2.6), lx(1.1) - lx(-1.1), lz(6.8) - lz(-2.6));
    ctx.set_fill_style_str("#f3b34c");
    ctx.fill_rect(lx(-0.9), lz(6.4), lx(0.9) - lx(-0.9), 6.0);
    // Archivist Desk
    ctx.set_fill_style_str("#c08b50");
    ctx.fill_rect(lx(-1.5), lz(-3.6), lx(1.5) - lx(-1.5), 10.0);

    // 12 family bookshelves in exact wing colors
    for (i, c) in FAMILY_COLORS.iter().enumerate() {
        let (sx, sz, _, _) = shelf_pos(i);
        ctx.set_fill_style_str(&hex_rgb(*c));
        ctx.fill_rect(lx(sx) - 7.0, lz(sz) - 4.0, 14.0, 8.0);
    }

    // Labels
    ctx.set_fill_style_str("#f7ebd4");
    ctx.set_font("bold 10px Silkscreen, monospace");
    ctx.fill_text("VILLAGE GROUNDS", 12.0, 14.0).ok();
    ctx.fill_text("LIBRARY (12)", 198.0, 14.0).ok();

    // Live blinking Player Baker dot
    let (px, py) = match map {
        MapId::Village => (vx(bx), vz(bz)),
        MapId::Library => (lx(bx), lz(bz)),
    };
    ctx.set_fill_style_str("#0a0709");
    ctx.fill_rect(px - 5.0, py - 5.0, 10.0, 10.0);
    ctx.set_fill_style_str("#fff2b2");
    ctx.fill_rect(px - 3.0, py - 3.0, 6.0, 6.0);
    ctx.set_fill_style_str("#e8742c");
    ctx.fill_rect(px - 2.0, py - 2.0, 4.0, 4.0);
}

/// Fetches a static site HTML page (`skills/<slug>/`, `mods/<slug>/`, etc.),
/// extracts its primary article HTML safely (stripping `<script>` tags), and hands it to `on_html`.
pub fn fetch_article_html(url: &str, on_html: impl FnOnce(Result<String, String>) + 'static) {
    let Ok(w) = window() else {
        on_html(Err("No browser window available.".into()));
        return;
    };
    let cb = std::rc::Rc::new(std::cell::RefCell::new(Some(on_html)));
    let cb_ok = cb.clone();
    let cb_err = cb.clone();

    let on_resp = Closure::once_into_js(move |resp_val: JsValue| {
        let resp: web_sys::Response = resp_val.unchecked_into();
        if !resp.ok() {
            if let Some(f) = cb_ok.borrow_mut().take() {
                f(Err(format!("Could not load page (HTTP {}).", resp.status())));
            }
            return;
        }
        let Ok(text_promise) = resp.text() else {
            if let Some(f) = cb_ok.borrow_mut().take() {
                f(Err("Could not read response body.".into()));
            }
            return;
        };
        let cb_txt = cb_ok.clone();
        let cb_txt_err = cb_ok.clone();
        let on_txt = Closure::once_into_js(move |txt_val: JsValue| {
            let raw = txt_val.as_string().unwrap_or_default();
            let extracted = extract_article_markup(&raw);
            if let Some(f) = cb_txt.borrow_mut().take() {
                f(extracted);
            }
        });
        let on_txt_fail = Closure::once_into_js(move |_: JsValue| {
            if let Some(f) = cb_txt_err.borrow_mut().take() {
                f(Err("Failed to parse page text.".into()));
            }
        });
        then(&text_promise, &on_txt, Some(&on_txt_fail));
    });

    let on_fail = Closure::once_into_js(move |_: JsValue| {
        if let Some(f) = cb_err.borrow_mut().take() {
            f(Err("Network request failed while opening scroll.".into()));
        }
    });

    then(&w.fetch_with_str(url), &on_resp, Some(&on_fail));
}

fn extract_article_markup(raw_html: &str) -> Result<String, String> {
    let parser = DomParser::new().map_err(|_| "DomParser unavailable.".to_string())?;
    let parsed = parser
        .parse_from_string(raw_html, SupportedType::TextHtml)
        .map_err(|_| "HTML parse error.".to_string())?;

    // Strip all scripts before injecting into reader container.
    if let Ok(scripts) = parsed.query_selector_all("script") {
        for i in (0..scripts.length()).rev() {
            if let Some(node) = scripts.item(i)
                && let Some(parent) = node.parent_node()
            {
                let _ = parent.remove_child(&node);
            }
        }
    }

    let picked = parsed
        .query_selector("article.skill-article")
        .ok()
        .flatten()
        .or_else(|| parsed.query_selector("main .container").ok().flatten())
        .or_else(|| parsed.query_selector("main").ok().flatten());

    if let Some(el) = picked {
        Ok(el.inner_html())
    } else {
        Err("No readable article found in scroll.".into())
    }
}

/// Wires tab buttons inside dynamically injected reader HTML (`[role="tab"]`).
pub fn wire_reader_tabs(container: &Element) {
    let Ok(tabs) = select_within(container, "[role='tab']") else {
        return;
    };
    if tabs.is_empty() {
        return;
    }
    let panels = select_within(container, "[role='tabpanel']").unwrap_or_default();
    let tab_els: Vec<HtmlElement> = tabs.iter().map(|e| e.clone().unchecked_into()).collect();
    let panel_els: Vec<HtmlElement> = panels.iter().map(|e| e.clone().unchecked_into()).collect();

    for (idx, tab) in tab_els.iter().enumerate() {
        let all_tabs = tab_els.clone();
        let all_panels = panel_els.clone();
        let _ = on(tab, "click", move |_: web_sys::Event| {
            let controls = all_tabs[idx].get_attribute("aria-controls");
            for (i, t) in all_tabs.iter().enumerate() {
                let _ = t.set_attribute("aria-selected", if i == idx { "true" } else { "false" });
                t.set_tab_index(if i == idx { 0 } else { -1 });
            }
            for p in &all_panels {
                p.set_hidden(Some(p.id()) != controls);
            }
        });
    }
}

/// Subpage floating dock: mounted on `/skills/*`, `/mods/*`, `/graph/`, `/getting-started/`,
/// `/excuses/`, `/verify-install/` so the entire website seamlessly loops back into the game world.
pub fn init_subpage_return_dock() -> Result<(), JsValue> {
    let doc = document()?;
    let Some(body) = doc.body() else {
        return Ok(());
    };
    if doc.query_selector(".rpg-return-dock")?.is_some() {
        return Ok(());
    }

    let base = detect_base_path(&doc);
    let path = window()?.location().pathname().unwrap_or_default();
    let mut codex = load_codex();
    let mut changed = false;

    let (hash, label) = if let Some(slug) = extract_skill_slug(&path) {
        changed |= codex.mark_skill(&slug);
        (format!("#skill={slug}"), "Back to Library")
    } else if let Some(slug) = extract_mod_slug(&path) {
        changed |= codex.mark_mod(&slug);
        if MOD_SLUGS.contains(&slug.as_str()) {
            (format!("#mod={slug}"), "Back to Mod Forge")
        } else {
            ("#zone=forge".to_string(), "Back to Mod Forge")
        }
    } else if path.contains("/mods/") {
        ("#zone=forge".to_string(), "Back to Mod Forge")
    } else if path.contains("/graph/") {
        if !codex.crumb_gazed {
            codex.crumb_gazed = true;
            changed = true;
        }
        ("#zone=courtyard".to_string(), "Back to Courtyard")
    } else if path.contains("/excuses/") {
        if !codex.excuses_read {
            codex.excuses_read = true;
            changed = true;
        }
        ("#zone=tavern".to_string(), "Back to Garden")
    } else if path.contains("/getting-started/") || path.contains("/verify-install/") {
        ("#zone=hearth".to_string(), "Back to Hearth")
    } else {
        ("".to_string(), "Back to Atelier World")
    };

    if changed {
        save_codex(&codex);
    }

    let href = format!("{base}/{hash}");
    let dock = doc.create_element("nav")?;
    dock.set_class_name("rpg-return-dock");
    dock.set_attribute("aria-label", "Return to Atelier game world")?;
    dock.set_inner_html(&format!(
        r#"<a class="rpg-return-dock__btn" href="{}"><span aria-hidden="true">◀</span> <span>{}</span></a>"#,
        esc(&href),
        esc(label),
    ));
    body.append_child(&dock)?;
    let _ = MOD_LABELS;
    Ok(())
}
