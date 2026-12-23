//! The window.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use frame_link_core::names::{room, NameError};
use frame_link_core::{Kind, STREAMS};

use crate::plan::{Form, Found, FoundDevice};
use crate::text::{Lang, Text};
use crate::work::{self, State};

// The colors of the mixer and of the add-on's overlay.
const BG: Color32 = Color32::from_rgb(0x0e, 0x10, 0x15);
const CARD: Color32 = Color32::from_rgb(0x17, 0x1a, 0x21);
const INSET: Color32 = Color32::from_rgb(0x1f, 0x23, 0x2b);
const CONTROL: Color32 = Color32::from_rgb(0x2c, 0x32, 0x3c);
const CONTROL_HOVER: Color32 = Color32::from_rgb(0x38, 0x3f, 0x4b);
const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf3, 0xf5);
const MUTED: Color32 = Color32::from_rgb(0xa3, 0xa9, 0xb4);
const ACCENT: Color32 = Color32::from_rgb(0x33, 0xc4, 0xff);
const ACCENT_HOVER: Color32 = Color32::from_rgb(0x66, 0xd4, 0xff);
const GOOD: Color32 = Color32::from_rgb(0x4a, 0xde, 0x80);
const WARN: Color32 = Color32::from_rgb(0xf0, 0xc1, 0x4a);
const BAD: Color32 = Color32::from_rgb(0xff, 0x8a, 0x80);
const BAD_FILL: Color32 = Color32::from_rgb(0x3a, 0x1d, 0x21);

const SIZE: Vec2 = Vec2::new(900.0, 700.0);
const PAD: f32 = 24.0;
const ROW_H: f32 = 84.0;

enum Page {
    /// Reading what is on this PC.
    Looking,
    Devices,
    Working { removing: bool },
    /// `hint`: the SteamVR entry is missing.
    Done { hint: bool },
    Removed,
    Failed { details: String },
}

enum Outcome {
    Looked(anyhow::Result<State>),
    Applied(anyhow::Result<Vec<String>>),
    Removed(anyhow::Result<()>),
}

struct App {
    lang: Lang,
    page: Page,
    state: State,
    form: Form,
    /// The form as read from the PC.
    before: Form,
    asking: bool,
    purge: bool,
    job: Option<Receiver<Outcome>>,
    shots: Option<Shots>,
}

pub fn run(lang: Lang, uninstall: bool, screenshots: Option<PathBuf>) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(SIZE).with_min_inner_size(Vec2::new(820.0, 640.0)).with_icon(icon).with_title(lang.text().title);
    if screenshots.is_some() {
        viewport = viewport.with_position([40.0, 40.0]).with_decorations(false).with_active(false);
    }
    let options = eframe::NativeOptions { viewport, centered: screenshots.is_none(), ..Default::default() };
    eframe::run_native(
        "frame-audio-link-setup",
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx, lang);
            style(&cc.egui_ctx);
            let form = Form::from_pc(&Found::default());
            let mut app = App {
                lang,
                page: Page::Looking,
                state: State::default(),
                before: form.clone(),
                form,
                asking: uninstall,
                purge: false,
                job: None,
                shots: screenshots.map(Shots::new),
            };
            if app.shots.is_none() {
                app.start(&cc.egui_ctx, || Outcome::Looked(work::inspect()));
            }
            Ok(Box::new(app))
        }),
    )
}

/// Windows' own interface font, with a Japanese and a Chinese one behind it.
/// The one for the chosen language comes first: they draw some characters
/// differently.
fn fonts(ctx: &egui::Context, lang: Lang) {
    let dir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from).join("Fonts");
    let mut fonts = FontDefinitions::default();
    let wide = if lang == Lang::Ja { ["YuGothM.ttc", "msyh.ttc", "malgun.ttf"] } else { ["msyh.ttc", "YuGothM.ttc", "malgun.ttf"] };
    let mut add = |file: &str| {
        let Ok(bytes) = std::fs::read(dir.join(file)) else { return false };
        fonts.font_data.insert(file.to_string(), FontData::from_owned(bytes).into());
        true
    };
    let regular: Vec<String> = ["segoeui.ttf"].into_iter().chain(wide).filter(|file| add(file)).map(str::to_string).collect();
    let bold: Vec<String> = ["seguisb.ttf"].into_iter().filter(|file| add(file)).map(str::to_string).chain(regular.iter().filter(|file| *file != "segoeui.ttf").cloned()).collect();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.insert(FontFamily::Proportional, regular.into_iter().chain(fallback.iter().cloned()).collect());
    fonts.families.insert(bold_family(), bold.into_iter().chain(fallback).collect());
    ctx.set_fonts(fonts);
}

fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = BG;
        visuals.window_fill = CARD;
        visuals.override_text_color = Some(TEXT);
        visuals.extreme_bg_color = BG;
        visuals.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        visuals.selection.stroke = Stroke::new(1.5, ACCENT);
        let radius = CornerRadius::same(10);
        for (widget, fill) in [
            (&mut visuals.widgets.inactive, CONTROL),
            (&mut visuals.widgets.hovered, CONTROL_HOVER),
            (&mut visuals.widgets.active, CONTROL_HOVER),
            (&mut visuals.widgets.open, CONTROL_HOVER),
            (&mut visuals.widgets.noninteractive, INSET),
        ] {
            widget.corner_radius = radius;
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.expansion = 0.0;
        }
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT.gamma_multiply(0.6));
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(16.0, 8.0);
        style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.5));
    });
}

impl App {
    fn start(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Outcome + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
        self.job = Some(rx);
    }

    fn take_outcome(&mut self) {
        let Some(outcome) = self.job.as_ref().and_then(|job| job.try_recv().ok()) else { return };
        self.job = None;
        self.page = match outcome {
            Outcome::Looked(Ok(state)) => {
                self.form = Form::from_pc(&state.found);
                self.before = self.form.clone();
                self.asking &= state.installed.is_some() || !state.found.devices.is_empty();
                self.state = state;
                Page::Devices
            }
            Outcome::Applied(Ok(warnings)) => Page::Done { hint: !warnings.is_empty() },
            Outcome::Removed(Ok(())) => Page::Removed,
            Outcome::Looked(Err(err)) | Outcome::Applied(Err(err)) | Outcome::Removed(Err(err)) => {
                work::log(&format!("{err:#}"));
                Page::Failed { details: format!("{err:#}") }
            }
        };
    }

    fn look_again(&mut self, ctx: &egui::Context) {
        self.page = Page::Looking;
        self.start(ctx, || Outcome::Looked(work::inspect()));
    }

    fn installed(&self) -> bool {
        self.state.installed.is_some()
    }

    fn outdated(&self) -> bool {
        self.state.installed.as_deref().is_some_and(|version| version != work::VERSION)
    }

    /// The kinds Steam's driver is missing for although a device is wanted.
    fn lacks_driver(&self) -> bool {
        let found = &self.state.found;
        let new = |kind: Kind| (0..STREAMS).any(|index| self.form.rows(kind)[index].on && !found.devices.iter().any(|device| device.kind == kind && device.index == index));
        (new(Kind::Mic) && !found.steam_microphone) || (new(Kind::Output) && !found.steam_speakers)
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.shots.is_some() {
            self.shoot(&ctx);
        }
        self.take_outcome();
        let t = self.lang.text();
        Frame::new().fill(BG).inner_margin(Margin::same(PAD as i8)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            self.header(ui, t);
            ui.add_space(12.0);
            match &self.page {
                Page::Looking => busy(ui, t.looking),
                Page::Working { removing } => busy(ui, if *removing { t.removing } else { t.working }),
                Page::Devices => self.devices(ui, t),
                Page::Done { hint } => {
                    let hint = hint.then_some(t.steamvr_hint);
                    self.result(ui, t, GOOD, t.done, t.done_text, hint);
                }
                Page::Removed => self.result(ui, t, GOOD, t.removed, t.removed_text, None),
                Page::Failed { details } => {
                    let details = details.clone();
                    self.result(ui, t, BAD, t.failed, t.failed_text, Some(&details));
                }
            }
        });
        if self.asking && matches!(self.page, Page::Devices) {
            self.ask_uninstall(&ctx, t);
        }
    }
}

fn busy(ui: &mut egui::Ui, text: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(ui.available_height() * 0.32);
        ui.add(egui::Spinner::new().size(42.0).color(ACCENT));
        ui.add_space(18.0);
        ui.label(RichText::new(text).size(17.0));
    });
}

/// Things side by side, on one center line.
fn line(ui: &mut egui::Ui, height: f32, add: impl FnOnce(&mut egui::Ui)) {
    let size = Vec2::new(ui.available_width(), height);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), add);
}

/// A filled button for the one thing a page is about.
fn primary(ui: &mut egui::Ui, enabled: bool, text: &str) -> bool {
    let ink = if enabled { BG } else { MUTED };
    let fill = if enabled { ACCENT } else { CONTROL };
    ui.scope(|ui| {
        ui.visuals_mut().widgets.hovered.weak_bg_fill = ACCENT_HOVER;
        let button = egui::Button::new(RichText::new(text).font(bold(16.0)).color(ink)).corner_radius(22).min_size(Vec2::new(180.0, 44.0));
        let button = if enabled { button.fill(fill) } else { button };
        ui.add_enabled(enabled, button).clicked()
    })
    .inner
}

fn quiet(ui: &mut egui::Ui, text: &str, ink: Color32, fill: Color32) -> bool {
    ui.add(egui::Button::new(RichText::new(text).size(15.0).color(ink)).fill(fill).corner_radius(22).min_size(Vec2::new(110.0, 44.0))).clicked()
}

/// A switch like the ones in the overlay.
fn switch(ui: &mut egui::Ui, on: &mut bool, name: &str) {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(46.0, 26.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, *on, name));
    let how = ui.ctx().animate_bool_responsive(response.id, *on);
    let mix = |a: Color32, b: Color32| a.lerp_to_gamma(b, how);
    ui.painter().rect_filled(rect, 13.0, mix(CONTROL_HOVER, ACCENT));
    let x = egui::lerp(rect.left() + 13.0..=rect.right() - 13.0, how);
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), 9.0, mix(MUTED, BG));
    if response.has_focus() {
        ui.painter().rect_stroke(rect.expand(3.0), 16.0, Stroke::new(1.5, ACCENT), egui::StrokeKind::Outside);
    }
}

impl App {
    fn header(&mut self, ui: &mut egui::Ui, t: &Text) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
            icon(ui.painter(), rect);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(t.title).font(bold(23.0)));
                ui.label(RichText::new(t.intro).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                let before = self.lang;
                egui::ComboBox::from_id_salt("language").selected_text(self.lang.name()).width(130.0).show_ui(ui, |ui| {
                    for lang in Lang::ALL {
                        ui.selectable_value(&mut self.lang, lang, lang.name());
                    }
                });
                if self.lang != before {
                    fonts(ui.ctx(), self.lang);
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(self.lang.text().title.to_string()));
                }
            });
        });
    }

    fn devices(&mut self, ui: &mut egui::Ui, t: &Text) {
        if self.lacks_driver() {
            Frame::new().fill(BAD_FILL).corner_radius(12).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(t.no_driver).color(BAD));
            });
        }
        ui.columns(2, |columns| {
            for (ui, kind) in columns.iter_mut().zip(Kind::BOTH) {
                self.group(ui, t, kind);
            }
        });
        self.footer(ui, t);
    }

    fn group(&mut self, ui: &mut egui::Ui, t: &Text, kind: Kind) {
        let (title, note) = match kind {
            Kind::Mic => (t.mics, t.mics_note),
            Kind::Output => (t.outputs, t.outputs_note),
        };
        Frame::new().fill(CARD).corner_radius(16).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).font(bold(18.0)));
            ui.label(RichText::new(note).small().color(MUTED));
            ui.add_space(4.0);
            line(ui, 30.0, |ui| {
                ui.label(RichText::new(t.how_many).color(MUTED));
                ui.spacing_mut().item_spacing.x = 6.0;
                let count = self.form.count(kind);
                for number in 0..=STREAMS {
                    let chosen = number == count;
                    let label = RichText::new(number.to_string()).font(bold(14.0)).color(if chosen { BG } else { TEXT });
                    let button = egui::Button::new(label).corner_radius(9).min_size(Vec2::new(34.0, 30.0));
                    if ui.add(if chosen { button.fill(ACCENT) } else { button }).clicked() {
                        self.form.set_count(kind, number);
                    }
                }
            });
            ui.add_space(4.0);
            for index in 0..STREAMS {
                self.row(ui, t, kind, index);
            }
        });
    }

    fn row(&mut self, ui: &mut egui::Ui, t: &Text, kind: Kind, index: usize) {
        let label = self.form.label(kind, index);
        let tag = kind.tag(index);
        let row = &mut self.form.rows_mut(kind)[index];
        let fill = if row.on { ACCENT.lerp_to_gamma(INSET, 0.9) } else { INSET };
        Frame::new().fill(fill).corner_radius(12).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(ROW_H - 20.0);
            line(ui, 34.0, |ui| {
                switch(ui, &mut row.on, &tag);
                let ink = if row.on { TEXT } else { MUTED };
                let (rect, _) = ui.allocate_exact_size(Vec2::new(46.0, 32.0), Sense::hover());
                ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, &tag, bold(20.0), ink);
                let field = egui::TextEdit::singleline(&mut row.name)
                    .hint_text(kind.default_name())
                    .desired_width(ui.available_width())
                    .margin(Margin::symmetric(10, 7))
                    .text_color(ink);
                ui.add_enabled(row.on, field);
            });
            let (note, ink) = match label {
                _ if !row.on => (t.off.to_string(), MUTED),
                Ok(name) => (format!("Windows: {name}"), MUTED),
                Err(NameError::TooLong) => (t.too_long.replace("{max}", &room(kind).to_string()), BAD),
                Err(NameError::BadCharacter) => (t.bad_character.to_string(), BAD),
            };
            ui.add(egui::Label::new(RichText::new(note).small().color(ink)).truncate());
        });
    }

    fn footer(&mut self, ui: &mut egui::Ui, t: &Text) {
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(PAD);
            line(ui, 44.0, |ui| {
                if (self.installed() || !self.state.found.devices.is_empty()) && quiet(ui, t.uninstall, BAD, BAD_FILL) {
                    self.asking = true;
                    self.purge = false;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let plan = self.form.plan();
                    let (label, wanted) = if !self.installed() {
                        (t.install, true)
                    } else if self.outdated() {
                        (t.update, true)
                    } else {
                        // Also when a device still has the name of an earlier version.
                        (t.apply, self.form.differs(&self.before))
                    };
                    if primary(ui, wanted && !self.lacks_driver() && plan.is_some(), label) {
                        if let Some(plan) = plan {
                            self.page = Page::Working { removing: false };
                            self.start(ui.ctx(), move || Outcome::Applied(work::apply(&plan)));
                        }
                    }
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(t.admin_hint).small().color(MUTED)).wrap());
                });
            });
        });
    }

    fn result(&mut self, ui: &mut egui::Ui, t: &Text, color: Color32, title: &str, text: &str, more: Option<&str>) {
        let failed = color == BAD;
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.16);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
            mark(ui.painter(), rect, color, failed);
            ui.add_space(14.0);
            ui.label(RichText::new(title).font(bold(25.0)));
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.set_max_width(560.0);
                ui.label(RichText::new(text).size(16.0).color(MUTED));
                if let Some(more) = more {
                    ui.add_space(8.0);
                    Frame::new().fill(INSET).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(more).color(if failed { TEXT } else { WARN })).selectable(true));
                        });
                    });
                }
            });
            ui.add_space(22.0);
            let removed = matches!(self.page, Page::Removed);
            if primary(ui, true, if failed { t.back } else { t.close }) {
                if failed {
                    self.look_again(ui.ctx());
                } else {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            if !failed && !removed {
                ui.add_space(4.0);
                if quiet(ui, t.back, MUTED, BG) {
                    self.look_again(ui.ctx());
                }
            }
        });
    }

    fn ask_uninstall(&mut self, ctx: &egui::Context, t: &Text) {
        let frame = Frame::new().fill(INSET).corner_radius(18).inner_margin(Margin::same(26));
        let modal = egui::Modal::new(egui::Id::unique("uninstall")).frame(frame).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(RichText::new(t.uninstall_ask).font(bold(20.0)));
            ui.add_space(4.0);
            ui.label(RichText::new(t.uninstall_text).color(MUTED));
            ui.add_space(8.0);
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, MUTED);
                ui.checkbox(&mut self.purge, t.purge);
            });
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet(ui, t.uninstall, BG, BAD) {
                    self.asking = false;
                    self.page = Page::Working { removing: true };
                    let purge = self.purge;
                    self.start(ui.ctx(), move || Outcome::Removed(work::uninstall(purge)));
                }
                if quiet(ui, t.cancel, TEXT, CONTROL) {
                    self.asking = false;
                }
            });
        });
        if modal.should_close() {
            self.asking = false;
        }
    }
}

/// The add-on's icon: a PC screen and a speaker.
fn icon(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, 13.0, ACCENT.lerp_to_gamma(CARD, 0.86));
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * (rect.width() / 24.0);
    let line = Stroke::new(1.7, ACCENT);
    let screen = egui::Rect::from_min_max(at(4.6, 7.6), at(12.6, 14.2));
    painter.rect_stroke(screen, 2.5, line, egui::StrokeKind::Middle);
    painter.line_segment([at(8.6, 14.2), at(8.6, 17.0)], line);
    painter.line_segment([at(6.4, 17.0), at(10.6, 17.0)], line);
    let speaker = egui::Rect::from_min_max(at(13.4, 6.2), at(19.4, 17.8));
    painter.rect(speaker, 2.5, ACCENT.lerp_to_gamma(CARD, 0.86), line, egui::StrokeKind::Middle);
    painter.circle_stroke(at(16.4, 13.8), rect.width() * 0.075, line);
    painter.circle_filled(at(16.4, 9.0), 1.6, ACCENT);
}

/// A check mark or an exclamation mark in a soft circle.
fn mark(painter: &egui::Painter, rect: egui::Rect, color: Color32, failed: bool) {
    painter.circle_filled(rect.center(), rect.width() / 2.0, color.gamma_multiply(0.16));
    let at = |x: f32, y: f32| rect.min + rect.size() * Vec2::new(x, y);
    let line = Stroke::new(4.0, color);
    if failed {
        painter.line_segment([at(0.5, 0.27), at(0.5, 0.56)], line);
        painter.circle_filled(at(0.5, 0.71), 3.0, color);
    } else {
        painter.add(egui::Shape::line(vec![at(0.3, 0.52), at(0.44, 0.66), at(0.7, 0.36)], line));
    }
}

/// Draws the pages for the documentation, in English and German, with a
/// made-up PC. Nothing on this one is read or changed.
struct Shots {
    dir: PathBuf,
    next: usize,
    /// Frames the current page has been on screen.
    shown: u32,
    /// The picture, once it has been asked for.
    taken: Option<Receiver<std::sync::Arc<egui::ColorImage>>>,
}

const SHOTS: [&str; 6] = ["setup-install", "setup-change", "setup-error", "setup-uninstall", "setup-done", "setup-removed"];
const SHOT_LANGS: [Lang; 2] = [Lang::En, Lang::De];

impl Shots {
    fn new(dir: PathBuf) -> Self {
        Self { dir, next: 0, shown: 0, taken: None }
    }
}

impl App {
    fn shoot(&mut self, ctx: &egui::Context) {
        ctx.request_repaint();
        let Some(mut shots) = self.shots.take() else { return };
        if let Some(image) = shots.taken.as_ref().and_then(|taken| taken.try_recv().ok()) {
            let (lang, name) = shot(shots.next);
            if let Err(err) = save_png(&shots.dir.join(format!("{name}-{}.png", lang.code())), &image) {
                work::log(&format!("{err:#}"));
            }
            shots.next += 1;
            shots.shown = 0;
            shots.taken = None;
        }
        if shots.next >= SHOTS.len() * SHOT_LANGS.len() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if shots.shown == 0 {
            self.stage(ctx, shots.next);
        }
        shots.shown += 1;
        // A moment for the fonts and the switches' animation to settle.
        if shots.shown > 40 && shots.taken.is_none() {
            let (tx, rx) = channel();
            shots.taken = Some(rx);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                let _ = tx.send(image);
            })));
        }
        self.shots = Some(shots);
    }

    fn stage(&mut self, ctx: &egui::Context, number: usize) {
        let (lang, name) = shot(number);
        self.lang = lang;
        fonts(ctx, lang);
        let device = |kind: Kind, index: usize, name: &str, installed: bool| FoundDevice { kind, index, name: name.into(), installed };
        let devices = vec![
            device(Kind::Mic, 0, "Discord", true),
            device(Kind::Mic, 1, "OBS", true),
            device(Kind::Mic, 2, "", false),
            device(Kind::Mic, 3, "", false),
            device(Kind::Output, 0, "Game", true),
            device(Kind::Output, 1, "Music", true),
            device(Kind::Output, 2, "Browser", true),
            device(Kind::Output, 3, "", false),
        ];
        let fresh = name == "setup-install";
        self.state = State {
            found: Found { steam_microphone: true, steam_speakers: true, devices: if fresh { Vec::new() } else { devices } },
            installed: (!fresh).then(|| work::VERSION.to_string()),
        };
        self.form = Form::from_pc(&self.state.found);
        self.before = self.form.clone();
        self.asking = name == "setup-uninstall";
        self.page = match name {
            "setup-done" => Page::Done { hint: false },
            "setup-removed" => Page::Removed,
            _ => Page::Devices,
        };
        match name {
            "setup-change" => self.form.outputs[1].name = "Spotify".into(),
            "setup-error" => {
                self.form.mics[0].name = "A name that is much too long for Windows".into();
                self.form.outputs[0].name = "Game {1}".into();
            }
            _ => {}
        }
    }
}

fn shot(number: usize) -> (Lang, &'static str) {
    (SHOT_LANGS[number / SHOTS.len() % SHOT_LANGS.len()], SHOTS[number % SHOTS.len()])
}

fn save_png(path: &std::path::Path, image: &egui::ColorImage) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), image.width() as u32, image.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(image.as_raw())?;
    Ok(())
}
