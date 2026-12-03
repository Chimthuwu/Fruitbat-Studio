// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The in-app changelog (Import queue ▸ Community item 1): a small JSON file compiled into the binary with
//! `include_str!`, so HELP ▸ Changelog... works with no network, no credentials and no external service. The panel is
//! an overlay in the main window; it reports one Close hit and otherwise only draws text.

use os_ui::{Font, Rect};
use serde::Deserialize;

/// One release's notes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Entry {
    pub version: String,
    pub date: String,
    pub highlights: Vec<String>,
}

/// The bundled entries, newest first as written in `changelog.json`. A malformed bundle is a build-time bug: the
/// test below parses it on every `cargo test`, so a bad edit fails CI rather than the panel at run time.
pub fn entries() -> Vec<Entry> {
    serde_json::from_str(include_str!("../changelog.json")).expect("the bundled changelog parses")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// A click on the panel itself: it stays open.
    Body,
    Close,
}

/// Paints the open panel over the main window's views, under no other overlay (it is opened from HELP, not a popup).
pub fn paint(ui: &mut crate::app::Ui, s: &crate::app::State) {
    if !s.changelog_open {
        return;
    }
    let t = ui.t;
    let (sw, sh) = (s.screen.0, s.screen.1);
    ui.hit(Rect::new(0.0, 0.0, sw, sh), crate::app::Action::Changelog(Act::Close), "");
    ui.c.fill_rect(Rect::new(0.0, 0.0, sw, sh), os_ui::Color::rgb(0).with_alpha(90));
    let w = 560.0f32.min(sw - 20.0).max(200.0);
    let h = 420.0f32.min(sh - 20.0).max(200.0);
    let panel = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
    ui.hit(panel, crate::app::Action::Changelog(Act::Body), "");
    ui.c.fill_rrect(panel, 3.0, t.s(0x1c1e21));
    ui.c.stroke_rrect(panel, 3.0, 1.0, t.splitter_dark);
    ui.c.fill_rect(Rect::new(panel.x, panel.y, 3.0, panel.h), t.accent);
    ui.c.text(Font::new(15).bold(), panel.x + 16.0, panel.y + 12.0, t.text, "What's new in Fruitbat Studio");
    let close = Rect::new(panel.right() - 30.0, panel.y + 8.0, 22.0, 22.0);
    let hov = ui.hit(close, crate::app::Action::Changelog(Act::Close), "Close (Esc)");
    ui.c.icon(&os_ui::tabler::X, close.inset(4.0), if hov { t.glyph } else { t.text_dim });

    let body = Rect::new(panel.x + 16.0, panel.y + 40.0, panel.w - 32.0, panel.h - 52.0);
    ui.c.push_clip(body);
    let mut y = body.y;
    for entry in entries() {
        ui.c.text(Font::new(13).bold(), body.x, y, t.accent, &format!("{} — {}", entry.version, entry.date));
        y += 20.0;
        for note in entry.highlights {
            ui.c.text(Font::new(12), body.x + 10.0, y, t.text, &format!("•  {note}"));
            y += 19.0;
        }
        y += 10.0;
    }
    ui.c.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_changelog_parses_and_has_notes() {
        let list = entries();
        assert!(!list.is_empty(), "a release is bundled");
        for entry in &list {
            assert!(!entry.version.is_empty() && !entry.date.is_empty());
            assert!(!entry.highlights.is_empty(), "{} has notes", entry.version);
        }
    }

    /// HELP ▸ Changelog... opens the panel with no network; its bundled notes are drawn and Close dismisses it.
    #[test]
    fn the_help_menu_opens_and_closes_the_panel() {
        let Ok(mut canvas) = os_ui::Canvas::new(1280, 800, 1.0) else { return };
        let item = (0..20)
            .find(|i| crate::views::menus::item_at(crate::views::menus::HELP_MENU, *i).is_some_and(|it| it.label == "Changelog..."))
            .expect("the HELP entry");
        assert_eq!(
            crate::views::menus::item_at(crate::views::menus::HELP_MENU, item).unwrap().cmd,
            crate::views::menus::MenuCmd::Changelog
        );
        let mut app = crate::app::App::new(None);
        app.menu_item(crate::views::menus::HELP_MENU, item);
        assert!(app.state.changelog_open, "the menu opens the panel");
        app.paint(&mut canvas, None);
        assert!(app.hits.iter().any(|h| h.action == crate::app::Action::Changelog(Act::Close)), "a Close hit is painted");
        let click = |app: &mut crate::app::App, x: f32, y: f32| {
            app.mouse_move(x, y);
            app.mouse_down();
            app.mouse_up();
        };
        app.state.screen = (1280.0, 800.0);
        app.paint(&mut canvas, None);
        click(&mut app, 640.0, 400.0);
        assert!(app.state.changelog_open, "a click on the panel keeps it open");
        app.paint(&mut canvas, None);
        click(&mut app, 20.0, 780.0);
        assert!(!app.state.changelog_open, "a click outside dismisses it");
        app.menu_item(crate::views::menus::HELP_MENU, item);
        app.act(crate::app::Action::Changelog(Act::Close));
        assert!(!app.state.changelog_open, "Close dismisses it");
    }
}
