//! Help › About ADD Design: tabs About · Contributors · Models. About is the splash with the
//! ADD mark, version and project links (Report a problem, GitHub); Contributors and Models are
//! the compiled-in credits (`crate::credits`).
//!
//! ADD Design is ADD Individual Solutions Ltd's modified version of DesignCraft. The ArtCraft mark,
//! the ArtCraft community links and the list of other ArtCraft apps of the original are not part
//! of it.

use add_design_engine::links;
use egui::{Color32, Rect, Sense, pos2, vec2};
use serde_json::json;

use crate::DesignApp;
use crate::theme::{Tokens, semibold};

/// The plain ADD mark (`assets/app-icon/add-design-small.svg`): "ADD" in white over a gold bar on a
/// rounded navy tile. It is drawn from that file's own outlines, so the in-app mark is the icon's.
const MARK_SVG: &str = include_str!("../../../assets/app-icon/add-design-small.svg");
/// ADD navy: the mark's tile.
const NAVY: [u8; 3] = [0x05, 0x04, 0xaa];
/// The gold bar's gradient, top-left to bottom-right.
const GOLD: [[u8; 3]; 2] = [[0xe8, 0xa7, 0x31], [0xc4, 0x8a, 0x18]];
/// The mark's grid and the tile's corner radius on it.
const GRID: f64 = 512.0;
const TILE_RADIUS: f64 = 110.0;

/// The About window's tabs, in `UiState::about_tab` order (`help.about {tab}` names them in lowercase).
pub const ABOUT_TABS: [&str; 3] = ["About", "Contributors", "Models"];

/// The value of `name="…"` in one SVG tag.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let rest = tag.get(at..)?;
    rest.get(..rest.find('"')?)
}

/// A rounded rectangle tag's x, y, width, height and corner radius.
fn rounded_rect(tag: &str) -> Option<[f64; 5]> {
    let n = |k: &str| attr(tag, k).and_then(|v| v.parse::<f64>().ok());
    Some([n("x")?, n("y")?, n("width")?, n("height")?, n("rx")?])
}

/// The mark's letter outlines and its gold bar, on the 512 grid.
fn mark_parts() -> (Vec<&'static str>, Option<[f64; 5]>) {
    let mut letters = Vec::new();
    let mut bar = None;
    for tag in MARK_SVG.split('<') {
        if tag.starts_with("path ") {
            letters.extend(attr(tag, "d"));
        } else if tag.starts_with("rect ") && attr(tag, "fill") == Some("url(#g)") {
            bar = rounded_rect(tag);
        }
    }
    (letters, bar)
}

/// Paint the ADD mark into `rect` (square), rasterised once per size and cached.
pub fn paint_mark(ui: &egui::Ui, rect: Rect) {
    use add_design_render::vello_cpu::{self, kurbo, peniko};
    use kurbo::Shape as _;
    let ctx = ui.ctx();
    let ppp = ctx.pixels_per_point();
    let px = ((rect.width().min(rect.height()) * ppp).round() as u32).clamp(8, 1024);
    let key = egui::Id::unique(("add_mark", px));
    let tex: Option<egui::TextureHandle> = ctx.data(|d| d.get_temp(key));
    let tex = tex.unwrap_or_else(|| {
        let mut rc = vello_cpu::RenderContext::new_with(px as u16, px as u16, vello_cpu::RenderSettings { num_threads: 0, ..Default::default() });
        rc.set_transform(kurbo::Affine::scale(f64::from(px) / GRID));
        let color = |[r, g, b]: [u8; 3]| peniko::Color::from_rgba8(r, g, b, 255);
        rc.set_paint(color(NAVY));
        rc.fill_path(&kurbo::RoundedRect::new(0.0, 0.0, GRID, GRID, TILE_RADIUS).to_path(0.1));
        let (letters, bar) = mark_parts();
        rc.set_paint(color([0xff, 0xff, 0xff]));
        for d in letters {
            if let Ok(p) = kurbo::BezPath::from_svg(d) {
                rc.fill_path(&p);
            }
        }
        if let Some([x, y, w, h, r]) = bar {
            let stops = [peniko::ColorStop::from((0.0, color(GOLD[0]))), peniko::ColorStop::from((1.0, color(GOLD[1])))];
            rc.set_paint(peniko::Gradient::new_linear(kurbo::Point::new(x, y), kurbo::Point::new(x + w, y + h)).with_stops(stops.as_slice()));
            rc.fill_path(&kurbo::RoundedRect::new(x, y, x + w, y + h, r).to_path(0.1));
        }
        rc.flush();
        let mut pm = vello_cpu::Pixmap::new(px as u16, px as u16);
        let mut res = vello_cpu::Resources::new();
        rc.render(&mut pm, &mut res);
        let ci = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data_as_u8_slice());
        let t = crate::widgets::load_texture(ctx, "add_mark", ci, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(key, t.clone()));
        t
    });
    let side = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), vec2(side, side));
    ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// A text link that opens `url`. Returns true when clicked.
fn link(ui: &mut egui::Ui, text: &str, url: &str, color: Color32) -> bool {
    let resp = ui.add(egui::Label::new(egui::RichText::new(text).size(13.0).color(color).underline()).sense(Sense::click()));
    let resp = resp.on_hover_text(url).on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}

pub fn show(app: &mut DesignApp, ctx: &egui::Context) {
    if !app.ui.about {
        return;
    }
    let t = Tokens::get(ctx);
    let mut open: Option<&'static str> = None;
    let area = egui::Id::unique("about");
    let instance = area.with("placement");
    let resp = crate::modal_drag::modal(ctx, area, instance).show(ctx, |ui| {
        ui.set_width(if app.ui.about_tab == 0 { 460.0 } else { 820.0_f32.min(ctx.content_rect().width() - 40.0).max(460.0) });
        // The tab row is the title row. The tabs register after the drag area, so they stay clickable.
        let margin = egui::Frame::popup(ui.style()).inner_margin;
        let top = ui.cursor().top();
        let title_row = Rect::from_min_max(
            pos2(ui.max_rect().left() - margin.leftf(), top - margin.topf()),
            pos2(ui.max_rect().right() + margin.rightf(), top + ui.spacing().interact_size.y),
        );
        crate::modal_drag::title_drag(ui, instance, title_row);
        ui.horizontal(|ui| {
            for (i, l) in ABOUT_TABS.iter().enumerate() {
                let i = i as u8;
                if ui.selectable_label(app.ui.about_tab == i, crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, l))).clicked() {
                    app.ui.about_tab = i;
                }
            }
        });
        ui.separator();
        if app.ui.about_tab != 0 {
            let h = 400.0_f32.min(ctx.content_rect().height() * 0.7).max(160.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_min_height(h);
                if app.ui.about_tab == 1 {
                    crate::credits::contributors_ui(ui, &app.ui.language);
                } else {
                    crate::credits::models_ui(ui, &app.ui.language);
                }
            });
            ui.separator();
            ui.vertical_centered(|ui| {
                if ui.button(crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, "  Close  "))).clicked() {
                    app.ui.about = false;
                }
            });
            return;
        }
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
            paint_mark(ui, r);
            ui.add_space(6.0);
            // The channel's own name and version: ADD Design (stable) or ADD Design Nightly.
            let channel = crate::channel::current();
            let app_name = match channel {
                crate::channel::Channel::Stable => crate::i18n::tr(&app.ui.language, "ADD Design").to_string(),
                crate::channel::Channel::NightlyV1 => channel.name().to_string(),
            };
            ui.label(crate::rtl::widget(ui, egui::RichText::new(app_name).font(semibold(26.0)).color(t.text_strong)));
            crate::rtl::label(
                ui,
                egui::RichText::new(format!("{} {}", crate::i18n::tr(&app.ui.language, "Version"), crate::channel::version()))
                    .size(12.0)
                    .color(t.text_dim),
            );
            // A nightly build says which commit it was made from; the links below include Report a problem.
            if let Some(commit) = crate::channel::commit() {
                let short = commit.get(..12).unwrap_or(commit);
                crate::rtl::label(ui, egui::RichText::new(format!("nightly-v1 · {short}")).size(11.0).color(t.text_dim));
            }
            ui.add_space(4.0);
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Page layout for print and screen — fast, open and scriptable."))
                    .size(13.0)
                    .color(t.text),
            ));
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Made by ADD Individual Solutions Ltd, based on DesignCraft."))
                    .size(12.0)
                    .color(t.text_dim),
            ));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                // Centre the row of links.
                let labels = [("Report a problem", "issues"), ("GitHub", "github")].map(|(text, key)| (crate::i18n::tr(&app.ui.language, text), key));
                let gap = 12.0;
                let w = labels
                    .iter()
                    .map(|(text, _)| ui.painter().layout_no_wrap((*text).to_string(), egui::FontId::proportional(13.0), Color32::WHITE).size().x)
                    .sum::<f32>()
                    + gap * (labels.len() - 1) as f32;
                ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                for (i, (text, key)) in labels.into_iter().enumerate() {
                    if i > 0 {
                        ui.add_space(gap);
                    }
                    if link(ui, text, links::get(key).unwrap_or_default(), t.accent) {
                        open = Some(key);
                    }
                }
            });
            ui.add_space(12.0);
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Open source. No telemetry.")).size(11.0).color(t.text_dim),
            ));
            ui.add_space(8.0);
            if ui.button(crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, "  Close  "))).clicked() {
                app.ui.about = false;
            }
        });
    });
    if resp.should_close() {
        app.ui.about = false;
    }
    if let Some(k) = open {
        let _ = app.run(&format!("help.{k}"), json!({}));
    }
}
