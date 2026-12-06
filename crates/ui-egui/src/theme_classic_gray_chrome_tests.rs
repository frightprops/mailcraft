// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Classic Dark Gray's dark frame (#1203): `on_chrome` is a no-op for every other palette, the
//! chrome tokens are what a dark region draws with, and the window draws Mail, Calendar, People
//! and a new message in it.

use egui::{Color32, vec2};
use mailcraft_engine::Session;
use serde_json::json;

use crate::theme::{Accent, Appearance, DarkStyle, ThemeChoice, Tokens};
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

type Window = egui_kittest::Harness<'static, MailApp>;

fn app() -> MailApp {
    let mut a = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    a.autosave = false;
    a.session.driver.set_auto_sync(false);
    a
}

fn window(a: MailApp, width: f32, scale: f32) -> Window {
    let mut harness = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(vec2(width, 760.0))
        .with_pixels_per_point(scale)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            a,
        );
    harness.run_steps(4);
    let _ = harness.state_mut().execute("ui.dismissReminder", json!({"all": true}));
    harness.run_steps(3);
    harness
}

/// The colours a dark region would change, plus the field that must stay put.
fn drawn(t: &Tokens) -> (bool, [Color32; 32]) {
    (
        t.dark,
        [
            t.title_bar,
            t.tab_strip,
            t.nav,
            t.status_bar,
            t.canvas,
            t.panel,
            t.surface,
            t.text,
            t.text_dim,
            t.group_label,
            t.icon,
            t.text_disabled,
            t.accent_text,
            t.accent_soft_text,
            t.hover,
            t.hover_nav,
            t.hover_subtle,
            t.pressed,
            t.accent_soft,
            t.checked,
            t.selection,
            t.selection_unfocused,
            t.selection_pill,
            t.border,
            t.border_strong,
            t.border_faint,
            t.rule,
            t.selection_edge,
            t.focus_ring,
            t.input,
            t.field_edge,
            t.input_border,
        ],
    )
}

fn assert_same(what: &str, a: &Tokens, b: &Tokens) {
    assert_eq!(drawn(a), drawn(b), "{what}");
    assert_eq!(a.chrome.is_none(), b.chrome.is_none(), "{what}");
    assert_eq!(a.accent, b.accent, "{what}");
}

#[test]
fn on_chrome_is_the_identity_without_a_frame() {
    for accent in Accent::ALL {
        for high in [false, true] {
            let light = Tokens::build(false, accent, high);
            let classic = Tokens::build_classic(accent, None, high);
            let dark = Tokens::build(true, accent, high);
            let blue = Tokens::build_dark(DarkStyle::Blue, accent, high);
            for (name, t) in [("light", light), ("classic light", classic), ("dark", dark), ("blue dark", blue)] {
                let what = format!("{name} {} high contrast {high}", accent.code());
                assert!(t.chrome.is_none(), "{what}");
                assert_same(&what, &t, &t.on_chrome());
                assert_same(&format!("{what} fill"), &t, &t.on_chrome_fill(Color32::RED));
            }
        }
    }
}

#[test]
fn on_chrome_uses_the_bar_and_scoped_puts_the_sheets_back() {
    let t = Tokens::classic_gray();
    let c = t.chrome.expect("classic dark gray has a frame");
    let on = t.on_chrome();
    assert_eq!(on.title_bar, c.bar);
    assert_eq!(on.tab_strip, c.bar);
    assert_eq!(on.nav, c.bar);
    assert_eq!(on.text, c.text);
    assert_eq!(on.icon, c.icon);
    assert_eq!(on.accent_text, c.accent_text);
    assert_eq!(on.hover, c.hover);
    assert_eq!(on.pressed, c.pressed);
    assert_eq!(on.selection, c.folder_selected);
    assert_eq!(on.accent_soft_text, c.text);
    assert_eq!(on.border, c.border);
    assert_eq!(on.focus_ring, c.tab_underline);
    assert!(!on.dark);
    // A field on the bar stays the mid-light box.
    assert_eq!((on.input, on.field_edge, on.input_border), (t.input, t.field_edge, t.input_border));
    let side = t.on_chrome_fill(c.sidebar);
    assert_eq!(side.canvas, c.sidebar);
    assert_eq!(side.panel, c.sidebar);
    assert_eq!(side.text, c.text);
    assert_eq!(side.pill_quiet, c.pressed);

    let ctx = egui::Context::default();
    crate::theme::apply(&ctx, egui::ThemePreference::Light, &ThemeChoice { appearance: Appearance::ClassicDarkGray, ..Default::default() });
    let outer = Tokens::get(&ctx);
    let inside = Tokens::scoped(&ctx, outer.on_chrome(), || Tokens::get(&ctx).text);
    assert_eq!(inside, c.text);
    assert_eq!(Tokens::get(&ctx).text, outer.text);
}

#[test]
fn the_window_draws_classic_dark_gray_and_light_comes_back() {
    for (width, scale) in [(1440.0, 1.0), (640.0, 1.0), (1440.0, 2.0)] {
        let mut a = app();
        a.execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap();
        let mut harness = window(a, width, scale);
        for (module, command, params) in [
            ("mail", "view.mail", json!({})),
            ("compose", "mail.new", json!({"subject": "Narrow"})),
            ("calendar", "view.calendar", json!({})),
            ("people", "view.people", json!({})),
        ] {
            harness.state_mut().execute(command, params).unwrap();
            harness.run_steps(4);
            assert!(Tokens::get(&harness.ctx).chrome.is_some(), "{module} at {width} and {scale}x");
            if module == "compose" {
                let _ = harness.state_mut().execute("compose.discard", json!({}));
                harness.run_steps(2);
            }
        }
    }

    for (accent, high) in [(Accent::Blue, false), (Accent::Violet, true)] {
        let mut a = app();
        a.execute("ui.theme", json!({"value": "light"})).unwrap();
        a.execute("ui.accent", json!({"accent": accent.code()})).unwrap();
        a.execute("ui.highContrast", json!({"on": high})).unwrap();
        let mut harness = window(a, 900.0, 1.0);
        let light = Tokens::build(false, accent, high);
        assert_same("before", &Tokens::get(&harness.ctx), &light);
        harness.state_mut().execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap();
        harness.run_steps(3);
        assert!(Tokens::get(&harness.ctx).chrome.is_some());
        harness.state_mut().execute("ui.theme", json!({"value": "light"})).unwrap();
        harness.run_steps(3);
        assert_same("light again", &Tokens::get(&harness.ctx), &light);
    }
}
