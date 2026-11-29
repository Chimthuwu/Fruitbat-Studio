// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! One reusable HSV colour picker for the app's colour menus (roadmap §3.1). The widget owns only the colour being
//! picked, where its panel opened and which project item the caller wants to colour: it never writes to the project
//! until the caller gets [`Picker::rgb`] on Apply. Dragging the square or the hue strip previews in the panel; the
//! theme settings' older `theme_adjust::Picker` is separate and unchanged.
//!
//! The first consumer is the playlist track header's Color ▸ Custom... entry. Clip and mixer menus can open the same
//! panel by adding a `Target` variant and a menu command; they do not need another picker.

use os_ui::{Color, Font, Rect};

/// A colour-menu picker's parts, in screen (main-window) coordinates.
pub struct Rects {
    pub panel: Rect,
    pub close: Rect,
    pub sv: Rect,
    pub hue: Rect,
    pub new: Rect,
    pub old: Rect,
    pub apply: Rect,
    pub cancel: Rect,
}

pub const W: f32 = 248.0;

/// The project item a picker applies to. Add a variant when another menu adopts the widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A playlist arrangement lane (the header's Color ▸ Custom... entry).
    Track(u16),
    /// First endpoint of a multi-track gradient: Apply reopens the picker for the end colour.
    GradientStart(u16),
    /// Second endpoint, carrying the first one chosen a moment ago.
    GradientEnd(u16, os_model::Rgb),
}

/// The open picker. `hsv` is kept as hue / saturation / value so the hue survives a black or grey preview.
#[derive(Debug, Clone, PartialEq)]
pub struct Picker {
    pub target: Target,
    pub title: String,
    pub hsv: [f32; 3],
    /// The colour the item had when the picker opened: shown beside the preview and restored by Cancel.
    pub before: Color,
    /// The caller's button: the panel opens beside it, inside the window.
    pub at: (f32, f32, f32),
}

impl Picker {
    pub fn new(target: Target, before: Color, at: (f32, f32, f32), title: impl Into<String>) -> Self {
        Self { target, title: title.into(), hsv: crate::theme_adjust::hsv(before), before, at }
    }

    /// The previewed colour.
    pub fn color(&self) -> Color {
        crate::theme_adjust::from_hsv(self.hsv)
    }

    /// The previewed colour in the format track colours are stored in.
    pub fn rgb(&self) -> os_model::Rgb {
        let c = self.color();
        os_model::Rgb::new(c.r, c.g, c.b)
    }

    /// Saturation left to right, brightness bottom to top, at the current hue.
    pub fn set_sv(&mut self, r: Rect, x: f32, y: f32) {
        self.hsv[1] = ((x - r.x) / r.w).clamp(0.0, 1.0);
        self.hsv[2] = (1.0 - (y - r.y) / r.h).clamp(0.0, 1.0);
    }

    /// Hue from 0° at the top round to 360° at the bottom.
    pub fn set_hue(&mut self, r: Rect, y: f32) {
        self.hsv[0] = ((y - r.y) / r.h).clamp(0.0, 1.0) * 360.0;
    }

    /// The panel's parts, under the caller's button (above it when there is no room below), inside `win`.
    pub fn rects(&self, win: Rect) -> Rects {
        let (cx, cy, radius) = self.at;
        let h = 214.0;
        let x = (cx - W / 2.0).clamp(win.x + 6.0, (win.right() - W - 6.0).max(win.x + 6.0)).round();
        let below = cy + radius + 6.0;
        let y = if below + h <= win.bottom() - 6.0 { below } else { (cy - radius - 6.0 - h).max(win.y + 6.0) }.round();
        let panel = Rect::new(x, y, W, h);
        Rects {
            panel,
            close: Rect::new(panel.right() - 26.0, y + 6.0, 20.0, 20.0),
            sv: Rect::new(x + 10.0, y + 34.0, 140.0, 110.0),
            hue: Rect::new(x + 160.0, y + 34.0, 14.0, 110.0),
            new: Rect::new(x + 184.0, y + 34.0, 54.0, 30.0),
            old: Rect::new(x + 184.0, y + 64.0, 54.0, 22.0),
            apply: Rect::new(x + 10.0, y + 164.0, 108.0, 26.0),
            cancel: Rect::new(x + 130.0, y + 164.0, 108.0, 26.0),
        }
    }
}

/// The widget's hit actions. The square and hue strip carry their rect (computed from the window size) so a drag
/// can go on resolving the pointer without the panel moving under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Body,
    Sv(Rect),
    Hue(Rect),
    Apply,
    Cancel,
}

/// Paints the open picker over everything else, as the playlist's own popups do. Called from `views::paint` so a
/// partial repaint draws the same hits as a full one.
pub fn paint(ui: &mut crate::app::Ui, s: &crate::app::State) {
    let Some(p) = s.color_picker.as_ref() else { return };
    let t = ui.t;
    let rr = p.rects(Rect::new(0.0, 0.0, s.screen.0, s.screen.1));
    ui.hit(rr.panel, crate::app::Action::ColorPicker(Act::Body), "");
    ui.c.fill_rrect(rr.panel.outset(3.0), 3.0, Color::rgb(0).with_alpha(80));
    ui.c.fill_rrect(rr.panel, 3.0, t.s(0x1c1e21));
    ui.c.fill_rrect(rr.panel.inset(1.0), 2.0, t.s(0x2b2d30));
    ui.c.text(Font::new(13).bold(), rr.panel.x + 10.0, rr.panel.y + 8.0, t.text, &p.title);
    let close_hov = ui.hit(rr.close, crate::app::Action::ColorPicker(Act::Cancel), "Close (Esc)");
    ui.c.icon(&os_ui::tabler::X, rr.close.inset(3.0), if close_hov { t.glyph } else { t.text });

    let (w, h) = (48usize, 36usize);
    let sv: Vec<u32> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            let c = crate::theme_adjust::from_hsv([p.hsv[0], x as f32 / (w - 1) as f32, 1.0 - y as f32 / (h - 1) as f32]);
            u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b)
        })
        .collect();
    ui.hit(rr.sv, crate::app::Action::ColorPicker(Act::Sv(rr.sv)), "Saturation left to right, brightness bottom to top");
    ui.c.image(rr.sv, w, h, &sv);
    let (mx, my) = (rr.sv.x + p.hsv[1] * rr.sv.w, rr.sv.y + (1.0 - p.hsv[2]) * rr.sv.h);
    ui.c.stroke_circle(mx, my, 5.0, 1.5, Color::rgb(0));
    ui.c.stroke_circle(mx, my, 4.0, 1.5, Color::rgb(0xffffff));
    let hue: Vec<u32> = (0..64)
        .map(|y| {
            let c = crate::theme_adjust::from_hsv([y as f32 / 63.0 * 360.0, 1.0, 1.0]);
            u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b)
        })
        .collect();
    ui.hit(rr.hue, crate::app::Action::ColorPicker(Act::Hue(rr.hue)), "Hue");
    ui.c.image(rr.hue, 1, 64, &hue);
    let hy = (rr.hue.y + p.hsv[0] / 360.0 * rr.hue.h).round();
    ui.c.fill_rect(Rect::new(rr.hue.x - 2.0, hy - 2.0, rr.hue.w + 4.0, 4.0), Color::rgb(0));
    ui.c.fill_rect(Rect::new(rr.hue.x - 1.0, hy - 1.0, rr.hue.w + 2.0, 2.0), Color::rgb(0xffffff));

    let new = p.color();
    ui.c.fill_rect(rr.new, new);
    ui.c.stroke_rrect(rr.new, 0.0, 1.0, t.s(0x161819));
    ui.c.fill_rect(rr.old, p.before);
    ui.c.stroke_rrect(rr.old, 0.0, 1.0, t.s(0x161819));
    ui.c.text_center(Font::new(12), Rect::new(rr.new.x, rr.old.bottom() + 3.0, rr.new.w, 16.0), t.text, &format!("#{:02x}{:02x}{:02x}", new.r, new.g, new.b));
    for (r, label, act) in [
        (rr.apply, "Apply", crate::app::Action::ColorPicker(Act::Apply)),
        (rr.cancel, "Cancel", crate::app::Action::ColorPicker(Act::Cancel)),
    ] {
        let hov = ui.hit(r, act, label);
        ui.c.fill_rrect(r, 2.0, if hov { t.s(0x3b454a) } else { t.s(0x272d30) });
        ui.c.stroke_rrect(r, 2.0, 1.0, t.splitter_dark);
        ui.c.text_center(Font::new(12), r, if hov { t.glyph } else { t.text }, label);
    }
}

/// The widget's controller: opens, previews and applies. Preview writes only to `State::color_picker`; Apply goes
/// through the target's own undo-aware command.
impl crate::app::App {
    pub(crate) fn open_color_picker(&mut self, target: Target, before: Color, title: impl Into<String>) {
        let at = (self.mouse.0, self.mouse.1, 6.0);
        self.open_color_picker_at(target, before, at, title);
    }

    pub(crate) fn open_color_picker_at(&mut self, target: Target, before: Color, at: (f32, f32, f32), title: impl Into<String>) {
        self.state.color_picker = Some(Picker::new(target, before, at, title));
        self.invalidate();
    }

    pub(crate) fn color_picker_act(&mut self, act: Act) {
        match act {
            Act::Body => {}
            Act::Sv(r) => {
                if let Some(p) = &mut self.state.color_picker {
                    p.set_sv(r, self.mouse.0, self.mouse.1);
                }
                self.drag = Some(crate::app::Drag::ColorSv(r));
                self.invalidate();
            }
            Act::Hue(r) => {
                if let Some(p) = &mut self.state.color_picker {
                    p.set_hue(r, self.mouse.1);
                }
                self.drag = Some(crate::app::Drag::ColorHue(r));
                self.invalidate();
            }
            Act::Apply => {
                // Take it first: the gradient's first step opens the end picker in the same act.
                let Some(p) = self.state.color_picker.take() else { return };
                match p.target {
                    Target::Track(t) => {
                        if let Some(m) = crate::playlist::run(self, crate::playlist::Cmd::TrackColor(t, Some(p.rgb()))) {
                            self.state.message = Some(m);
                        }
                    }
                    Target::GradientStart(t) => {
                        // Keep the panel where it was and use the picked start as the end picker's preview: the two
                        // steps read as one action, and Cancel at either step writes nothing.
                        let start = p.rgb();
                        let before = Color::rgb((u32::from(start.r) << 16) | (u32::from(start.g) << 8) | u32::from(start.b));
                        self.open_color_picker_at(Target::GradientEnd(t, start), before, p.at, "Gradient end colour");
                    }
                    Target::GradientEnd(t, start) => {
                        if let Some(m) = crate::playlist::run(self, crate::playlist::Cmd::TrackGradient(t, start, p.rgb())) {
                            self.state.message = Some(m);
                        }
                    }
                }
                self.invalidate();
            }
            Act::Cancel => {
                self.state.color_picker = None;
                self.invalidate();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_the_picker_selects_an_arbitrary_rgb_and_preview_stays_out_of_the_project() {
        let mut p = Picker::new(Target::Track(0), Color::rgb(0x4060a0), (100.0, 100.0, 6.0), "Track 1 colour");
        let rr = p.rects(Rect::new(0.0, 0.0, 800.0, 600.0));
        assert_eq!(p.color(), Color::rgb(0x4060a0), "the preview starts at the item's colour");
        // A drag to the middle of the square and a third way down the hue strip selects an arbitrary colour.
        p.set_sv(rr.sv, rr.sv.x + rr.sv.w * 0.5, rr.sv.y + rr.sv.h * 0.75);
        p.set_hue(rr.hue, rr.hue.y + rr.hue.h / 3.0);
        assert!((p.hsv[0] - 120.0).abs() < 0.01);
        assert!((p.hsv[1] - 0.5).abs() < 0.01);
        assert!((p.hsv[2] - 0.25).abs() < 0.01);
        let preview = p.color();
        assert_eq!(preview, crate::theme_adjust::from_hsv([120.0, 0.5, 0.25]));
        assert_eq!(p.before, Color::rgb(0x4060a0), "the caller still holds the old colour until Apply");
        let rgb = p.rgb();
        assert_eq!(Color { r: rgb.r, g: rgb.g, b: rgb.b, a: 255 }, preview);
        assert!(rr.sv.y >= rr.panel.y && rr.apply.bottom() <= rr.panel.bottom(), "every part fits the panel");
    }

    /// The track header's Color menu opens the widget: dragging only previews, Apply writes the colour in one undo
    /// step, and Cancel / Escape leave the project alone.
    #[test]
    fn the_track_colour_menu_uses_the_picker_with_preview_then_apply() {
        let Ok(mut canvas) = os_ui::Canvas::new(1280, 800, 1.0) else { return };
        let mut app = crate::app::App::new(None);
        app.state.project = crate::app::test_project();
        app.state.screen = (1280.0, 800.0);
        let menu = crate::playlist::track_menu(&app.state, 0, 100.0, 100.0);
        let colors = menu.items.iter().find(|i| i.label == "Color").expect("the track menu's Color submenu");
        assert!(colors.children.iter().any(|i| i.label == "Custom..."), "one menu opens the shared picker");

        let before = crate::playlist::track_color(&app.state, 0);
        app.mouse_move(300.0, 160.0);
        crate::playlist::run(&mut app, crate::playlist::Cmd::TrackColorCustom(0));
        assert!(app.state.color_picker.is_some(), "the menu item opens it");
        app.paint(&mut canvas, None);
        let sv = app
            .hits
            .iter()
            .rev()
            .find(|h| matches!(h.action, crate::app::Action::ColorPicker(Act::Sv(_))))
            .map(|h| h.rect)
            .expect("the saturation / brightness square");
        app.mouse_move(sv.x + sv.w * 0.75, sv.y + sv.h * 0.25);
        app.mouse_down();
        app.mouse_move(sv.x + sv.w * 0.25, sv.y + sv.h * 0.75);
        app.mouse_up();
        assert!(app.state.color_picker.as_ref().is_some_and(|p| p.hsv != crate::theme_adjust::hsv(Color::rgb(0x8a8f96))), "the drag previewed a new colour");
        assert_eq!(crate::playlist::track_color(&app.state, 0), before, "no project write before Apply");

        let (apply_rect, _) = app
            .hits
            .iter()
            .rev()
            .find(|h| h.action == crate::app::Action::ColorPicker(Act::Apply))
            .map(|h| (h.rect, h.action.clone()))
            .expect("the Apply button");
        let picked = app.state.color_picker.as_ref().unwrap().rgb();
        app.mouse_move(apply_rect.cx(), apply_rect.cy());
        app.mouse_down();
        app.mouse_up();
        assert!(app.state.color_picker.is_none(), "Apply closes the panel");
        assert_eq!(crate::playlist::track_color(&app.state, 0), Some(picked));
        crate::playlist::run(&mut app, crate::playlist::Cmd::Undo);
        assert_eq!(crate::playlist::track_color(&app.state, 0), before, "one undo step puts the track back");

        crate::playlist::run(&mut app, crate::playlist::Cmd::TrackColorCustom(0));
        app.act(crate::app::Action::ColorPicker(Act::Cancel));
        assert!(app.state.color_picker.is_none() && crate::playlist::track_color(&app.state, 0) == before, "Cancel previews nothing");
    }

    /// The Color ▸ Gradient... entry drives both picker steps and applies the result to the selected lanes.
    #[test]
    fn the_gradient_menu_entry_chooses_two_endpoints_then_applies() {
        let Ok(mut canvas) = os_ui::Canvas::new(1280, 800, 1.0) else { return };
        let mut app = crate::app::App::new(None);
        app.state.project = crate::app::test_project();
        app.state.screen = (1280.0, 800.0);
        crate::playlist::arr_mut(&mut app.state);
        crate::playlist::select_track(&mut app.state, 1, false);
        for row in 2..=5 {
            crate::playlist::select_track(&mut app.state, row, true);
        }
        let menu = crate::playlist::track_menu(&app.state, 5, 100.0, 100.0);
        assert!(menu.items.iter().find(|i| i.label == "Color").is_some_and(|c| c.children.iter().any(|i| i.label == "Gradient...")));
        app.mouse_move(300.0, 160.0);
        crate::playlist::run(&mut app, crate::playlist::Cmd::TrackGradientStart(5));

        let mut pick = |app: &mut crate::app::App, hue_fraction: f32| {
            app.paint(&mut canvas, None);
            let hue = app
                .hits
                .iter()
                .rev()
                .find(|h| matches!(h.action, crate::app::Action::ColorPicker(Act::Hue(_))))
                .map(|h| h.rect)
                .expect("the hue strip");
            app.mouse_move(hue.cx(), hue.y + hue.h * hue_fraction);
            app.mouse_down();
            app.mouse_up();
            let apply = app
                .hits
                .iter()
                .rev()
                .find(|h| h.action == crate::app::Action::ColorPicker(Act::Apply))
                .map(|h| h.rect)
                .expect("the Apply button");
            app.mouse_move(apply.cx(), apply.cy());
            app.mouse_down();
            app.mouse_up();
        };
        pick(&mut app, 0.1);
        let start = match app.state.color_picker.as_ref().map(|p| p.target.clone()).expect("the end picker opens") {
            Target::GradientEnd(5, start) => start,
            other => panic!("expected the gradient's end step, got {other:?}"),
        };
        assert_eq!(crate::playlist::track_color(&app.state, 1), None, "no write after the first endpoint");
        pick(&mut app, 0.6);
        assert!(app.state.color_picker.is_none());
        let end = app.state.project.arrangement().and_then(|a| a.tracks.get(5)).and_then(|t| t.color).expect("the end colour was applied");
        let want = crate::playlist::gradient_colors(start, end, 5);
        for (i, row) in (1..=5).enumerate() {
            assert_eq!(crate::playlist::track_color(&app.state, row), Some(want[i]), "lane {row} took step {i}");
        }
    }
}
