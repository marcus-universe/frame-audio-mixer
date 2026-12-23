//! One frame: the background, the header, the current page, the footer, then
//! whatever is open on top (language list, dialog, dropdown).

use super::hit::{Drag, Hit};
use super::layout::{HEADER_H, MARGIN};
use super::ui::Ui;
use super::{apps, dialogs, eq, flow, footer, fx, menu, mix, outputs, rail, vst};
use super::{Drawer, Overlay, Page, Panel};
use crate::draw::{self, ButtonKind, Font, Fonts, Rect, BUTTON, TITLE, theme};
use crate::i18n;
use crate::updater::{UpdateState, UpdateView, VERSION};
use crate::worker::{CheckPhase, Snapshot};
use cairo::Context;
use std::collections::HashMap;
use std::time::Duration;

/// Icon buttons and text buttons of the header share this height.
const HEADER_BUTTON: f64 = 48.0;
const HEADER_GAP: f64 = 12.0;
const HEADER_GLYPH: f64 = 22.0;
const VERSION_FONT: Font = Font::regular(15.0);

impl Panel {
    /// The frame as RGBA bytes, for the overlay texture.
    pub fn render(&mut self, fonts: &Fonts, snap: &Snapshot, peaks: &HashMap<String, f32>) -> Vec<u8> {
        let mut surface = self.render_surface(fonts, snap, peaks);
        draw::surface_to_rgba(&mut surface)
    }

    pub fn render_surface(&mut self, fonts: &Fonts, snap: &Snapshot, peaks: &HashMap<String, f32>) -> cairo::ImageSurface {
        let (w, h) = self.pixel_size();
        let surface = draw::surface_wh(w, h).expect("surface");
        let cr = Context::new(&surface).expect("context");
        self.draw(&cr, fonts, snap, peaks);
        surface
    }

    pub fn thumbnail(&self, _fonts: &Fonts) -> Vec<u8> {
        let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 256, 256).expect("thumb");
        {
            let cr = Context::new(&surface).expect("context");
            let bytes = crate::brand::icon_png(draw::theme_info(&self.config.accent).pink_logo, 256);
            draw::paint_png_bytes(&cr, bytes, Rect::square(0.0, 0.0, 256.0));
        }
        draw::surface_to_rgba(&mut surface)
    }

    fn draw(&mut self, cr: &Context, fonts: &Fonts, snap: &Snapshot, peaks: &HashMap<String, f32>) {
        self.take_snapshot(snap);
        self.shoot_themes(fonts, snap, peaks);
        draw::set_theme(&self.config.accent, self.config.light);
        self.scrollbar = None;
        self.strip = None;
        self.out_list = None;
        self.flow.canvas = None;
        // The hit lists are rebuilt every frame. Taking them keeps their allocation.
        let mut hots = std::mem::take(&mut self.hots);
        let mut faders = std::mem::take(&mut self.faders);
        hots.clear();
        faders.clear();
        let mut ui = Ui { cr, fonts, t: i18n::text(self.lang), pointer: self.pointer, pressed: self.pressed, bounds: None, hots, faders };

        self.base(&mut ui, snap, peaks);
        if self.language_open {
            footer::language_menu(self, &mut ui);
        }
        self.dialog(&mut ui, snap);
        menu::draw(self, &mut ui);
        self.toast(&mut ui);

        self.hots = ui.hots;
        self.faders = ui.faders;
    }

    /// The panel without anything open on top.
    fn base(&mut self, ui: &mut Ui, snap: &Snapshot, peaks: &HashMap<String, f32>) {
        ui.fill(self.window(), 28.0, theme().bg);
        self.header(ui, &snap.update);
        self.page(ui, snap, peaks);
        footer::draw(self, ui, snap.autostart);
    }

    /// Draws the mixer once in every theme for the theme dialog, so each preview
    /// is what a press gives. They stay until the dialog closes or its light
    /// switch changes. Runs before the frame itself, which then records its own
    /// scroll areas over the ones left here.
    fn shoot_themes(&mut self, fonts: &Fonts, snap: &Snapshot, peaks: &HashMap<String, f32>) {
        if !matches!(self.overlay, Overlay::Themes) {
            self.theme_shots = None;
            return;
        }
        let size = dialogs::theme_shot_size(self);
        let light = self.config.light;
        if self.theme_shots.as_ref().is_some_and(|shots| shots.light == light && shots.size == size) {
            return;
        }
        let page = std::mem::replace(&mut self.page, Page::Mix);
        let accent = self.config.accent.clone();
        let mut pictures = Vec::with_capacity(draw::THEMES.len());
        for info in &draw::THEMES {
            self.config.accent = info.id.to_string();
            draw::set_theme(info.id, light);
            let surface = draw::surface_wh(size.0, size.1).expect("surface");
            let cr = Context::new(&surface).expect("context");
            let (w, h) = self.size_f();
            cr.scale(f64::from(size.0) / w, f64::from(size.1) / h);
            let mut ui = Ui { cr: &cr, fonts, t: i18n::text(self.lang), pointer: None, pressed: false, bounds: None, hots: Vec::new(), faders: Vec::new() };
            self.base(&mut ui, snap, peaks);
            pictures.push(surface);
        }
        self.config.accent = accent;
        self.page = page;
        self.theme_shots = Some(dialogs::ThemeShots { light, size, pictures });
    }

    /// What the frame needs from the worker's snapshot before anything is drawn.
    fn take_snapshot(&mut self, snap: &Snapshot) {
        self.note_check(snap);
        if self.link != snap.link {
            self.link = snap.link.clone();
        }
        if self.vst_plugins != snap.vsts {
            self.vst_plugins = snap.vsts.clone();
        }
        if self.vst_status != snap.vst_status {
            self.vst_status = snap.vst_status.clone();
        }
    }

    /// Clears a pending Record once the worker reports it, or once it has failed.
    fn note_check(&mut self, snap: &Snapshot) {
        let failed = self.record_pending
            && snap.check != CheckPhase::Recording
            && (snap.check_epoch != self.record_epoch || self.record_at.is_some_and(|start| start.elapsed() > Duration::from_secs(8)));
        if snap.check == CheckPhase::Recording || failed {
            self.record_pending = false;
            self.record_at = None;
        }
        self.seen_epoch = snap.check_epoch;
    }

    fn page(&mut self, ui: &mut Ui, snap: &Snapshot, peaks: &HashMap<String, f32>) {
        match self.page {
            Page::Apps => apps::draw(self, ui, snap),
            Page::Flow => flow::draw(self, ui, snap, peaks),
            Page::Mix => {
                mix::draw(self, ui, snap, peaks);
                match self.drawer {
                    Drawer::Outputs => outputs::draw(self, ui, snap, peaks),
                    Drawer::FxA => fx::draw(self, ui, 0),
                    Drawer::FxB => fx::draw(self, ui, 1),
                    Drawer::Closed => {}
                }
                self.split_handle(ui);
                rail::draw(self, ui);
            }
        }
    }

    /// A short message over the lower edge of the panel: why a press did nothing.
    fn toast(&self, ui: &mut Ui) {
        let Some((text, _)) = &self.notice else { return };
        let window = self.window();
        let font = Font::regular(15.0);
        let w = (ui.text_width(font, text) + 56.0).min(window.w - 80.0);
        let pill = Rect::new(window.x + (window.w - w) / 2.0, window.y + window.h - 148.0, w, 48.0);
        ui.fill(pill, 24.0, draw::theme().text);
        ui.label_fit(font, draw::theme().bg, pill.x + 28.0, pill.y + 29.0, w - 52.0, text);
    }

    /// The open dialog, if any.
    fn dialog(&mut self, ui: &mut Ui, snap: &Snapshot) {
        match &self.overlay {
            Overlay::None => {}
            Overlay::Add => dialogs::add(self, ui, snap),
            Overlay::Mic => dialogs::mic(self, ui, snap),
            Overlay::Settings => dialogs::settings(self, ui),
            Overlay::Themes => dialogs::themes(self, ui),
            Overlay::AppsList => apps::list(self, ui, snap),
            Overlay::Confirm(key) => {
                let key = key.clone();
                apps::confirm(self, ui, snap, &key);
            }
            Overlay::Name(_) => dialogs::name(self, ui),
            Overlay::Eq(slot) => {
                let slot = *slot;
                eq::sheet(self, ui, slot);
            }
            Overlay::Projects => dialogs::projects(self, ui),
            Overlay::FxPicker(bus) => {
                let bus = *bus;
                vst::picker(self, ui, bus);
            }
            Overlay::Vst => vst::settings(self, ui),
        }
    }

    /// Logo, title, version and what the updater has to offer on the left. On the right
    /// the Mix page offers Expand, Projects, Signal Flow and Apps; every other page
    /// offers the way back.
    fn header(&mut self, ui: &mut Ui, update: &UpdateView) {
        let t = ui.t;
        let mid = MARGIN + HEADER_H / 2.0;
        let top = mid - HEADER_BUTTON / 2.0;
        let logo = crate::brand::icon_png(draw::theme_info(&self.config.accent).pink_logo, 128);
        draw::paint_png_bytes(ui.cr, logo, Rect::square(MARGIN, mid - 18.0, 36.0));
        let title_x = MARGIN + 50.0;
        ui.label_mid(TITLE, theme().text, title_x, mid, t.title);
        let version = format!("v{VERSION}");
        let version_x = title_x + ui.text_width(TITLE, t.title) + 12.0;
        // On the title's baseline, not on its middle.
        ui.label_mid(VERSION_FONT, theme().muted, version_x, mid + 3.0, &version);
        let offer = match update.state {
            // The Apps page has both buttons itself.
            _ if self.page == Page::Apps => None,
            UpdateState::Installed => Some((t.restart_app, Hit::RestartApp)),
            _ if update.can_install() => Some((t.apps_available, Hit::Page(Page::Apps))),
            _ => None,
        };
        if let Some((caption, hit)) = offer {
            let x = version_x + ui.text_width(VERSION_FONT, &version) + 20.0;
            let rect = Rect::new(x, top + 4.0, ui.text_width(BUTTON, caption) + 40.0, HEADER_BUTTON - 8.0);
            ui.button_hot(rect, caption, ButtonKind::Accent, hit);
        }
        let (w, _) = self.size_f();
        if self.page != Page::Mix {
            let back = Rect::new(w - MARGIN - 200.0, top, 200.0, HEADER_BUTTON);
            ui.button_hot(back, &format!("‹  {}", t.back_mixer), ButtonKind::Plain, Hit::Back);
            return;
        }
        let apps_w = (ui.text_width(BUTTON, t.apps) + 48.0).max(150.0);
        let flow_w = (ui.text_width(BUTTON, t.flow) + 76.0).max(150.0);
        let apps = Rect::new(w - MARGIN - apps_w, top, apps_w, HEADER_BUTTON);
        let flow = Rect::new(apps.x - HEADER_GAP - flow_w, top, flow_w, HEADER_BUTTON);
        // Projects: an icon button; the dialog carries the words.
        let projects = Rect::square(flow.x - HEADER_GAP - HEADER_BUTTON, top, HEADER_BUTTON);
        header_icon(ui, projects, draw::FOLDER_PATH, 24.0, Hit::Projects);
        // Expand or reduce the whole window. The icon shows what a press does.
        let wide = Rect::square(projects.x - HEADER_GAP - HEADER_BUTTON, top, HEADER_BUTTON);
        let (glyph, hit) = if self.config.wide { (draw::MINIMIZE_PATH, Hit::Wide(false)) } else { (draw::MAXIMIZE_PATH, Hit::Wide(true)) };
        header_icon(ui, wide, glyph, 16.0, hit);
        ui.button_hot(apps, t.apps, ButtonKind::Plain, Hit::Page(Page::Apps));
        // The caption sits a little right of center, making room for the glyph.
        ui.button(flow, "", ButtonKind::Plain);
        let caption_w = ui.text_width(BUTTON, t.flow);
        let content_w = HEADER_GLYPH + 10.0 + caption_w;
        let start = flow.x + (flow.w - content_w) / 2.0;
        ui.icon(draw::FLOW_PATH, 24.0, start, mid - 11.0, HEADER_GLYPH, draw::theme().soft);
        ui.label_mid(BUTTON, theme().text, start + 32.0, mid, t.flow);
        ui.hot(Hit::Page(Page::Flow), flow);
    }

    /// Grip in the gutter between the mixer and the drawer. The hit is wider than the pill.
    fn split_handle(&mut self, ui: &mut Ui) {
        let stage = self.stage();
        if stage.drawer.w < 8.0 {
            return;
        }
        let gap_x = stage.mix.right();
        let gap_w = stage.drawer.x - gap_x;
        if gap_w < 4.0 {
            return;
        }
        let cx = gap_x + gap_w / 2.0;
        let hit_w = gap_w + 12.0;
        let hit = Rect::new(cx - hit_w / 2.0, stage.mix.y, hit_w, stage.mix.h);
        let dragging = self.drag == Some(Drag::Split);
        let hover = dragging || self.pointer.is_some_and(|(px, py)| hit.contains(px, py));
        let (grip_w, grip_h) = (6.0, 56.0);
        let grip = Rect::new(cx - grip_w / 2.0, hit.y + (hit.h - grip_h) / 2.0, grip_w, grip_h);
        ui.fill(grip, 3.0, if hover { draw::accent() } else { draw::theme().muted });
        ui.hot(Hit::Split, hit);
    }
}

/// A square header button with one glyph.
fn header_icon(ui: &mut Ui, rect: Rect, path: &str, view: f64, hit: Hit) {
    ui.button(rect, "", ButtonKind::Plain);
    ui.icon(path, view, rect.x + 13.0, rect.y + 13.0, HEADER_GLYPH, draw::theme().soft);
    ui.hot(hit, rect);
}
