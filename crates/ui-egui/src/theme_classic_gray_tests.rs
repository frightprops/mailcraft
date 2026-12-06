// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Classic Dark Gray (#1203): junk `ui.theme` params, what the window draws, that the other
//! palettes keep their sheets, and that every accent and high contrast keeps the frame's steps
//! and survives a restart.

use egui::Color32;
use mailcraft_engine::Session;
use serde_json::{Value, json};

use crate::theme::{Accent, Appearance, DarkStyle, Tokens};
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

fn app() -> MailApp {
    let mut a = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    a.autosave = false;
    a.session.driver.set_auto_sync(false);
    a
}

fn shown(a: &mut MailApp, ctx: &egui::Context) -> Tokens {
    a.logic(ctx);
    Tokens::get(ctx)
}

fn channel(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn luminance(c: Color32) -> f32 {
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

fn plain_sheets(t: &Tokens, what: &str) {
    assert!(t.chrome.is_none(), "{what}");
    assert_eq!(t.reading_surface, t.surface, "{what}");
    assert_eq!(t.reading_text, t.text, "{what}");
    assert_eq!(t.card_surface, t.surface, "{what}");
    assert_eq!(t.work_hours, t.surface, "{what}");
    assert_eq!(t.hour_line, t.border, "{what}");
    assert_eq!(t.half_hour_line, t.border.linear_multiply(0.45), "{what}");
    assert_eq!(t.work_boundary, t.border, "{what}");
    assert_eq!(t.slot_selected, t.selection, "{what}");
    assert_eq!(t.on_slot_selected, t.text, "{what}");
    assert_eq!(t.selection_people, t.selection, "{what}");
}

#[test]
fn junk_params_to_ui_theme_are_refused_and_classic_dark_gray_stays() {
    let mut a = app();
    let junk = [
        json!({}),
        json!(null),
        json!([]),
        json!("classicDarkGray"),
        json!({"value": 1}),
        json!({"value": "classic"}),
        json!({"value": "classicDark"}),
        json!({"value": null}),
    ];
    for params in &junk {
        assert!(a.execute("ui.theme", params.clone()).is_err());
    }
    assert_eq!(a.ui.theme, Appearance::System);
    a.execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap();
    for params in &junk {
        assert!(a.execute("ui.theme", params.clone()).is_err());
    }
    assert_eq!(a.ui.theme, Appearance::ClassicDarkGray);
}

#[test]
fn the_window_draws_classic_dark_gray_and_light_has_no_chrome() {
    let mut a = app();
    let ctx = egui::Context::default();
    a.execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap();
    let drawn = shown(&mut a, &ctx);
    assert!(drawn.chrome.is_some());
    assert_eq!(ctx.options(|o| o.theme_preference), egui::ThemePreference::Light);
    assert_eq!(drawn.reading_surface, Color32::WHITE);
    assert_eq!(drawn.reading_text, Color32::BLACK);
    a.execute("ui.theme", json!({"value": "light"})).unwrap();
    assert!(shown(&mut a, &ctx).chrome.is_none());
}

#[test]
fn the_other_palettes_keep_their_sheets_for_every_accent() {
    plain_sheets(&Tokens::light(), "light");
    plain_sheets(&Tokens::dark(), "dark");
    plain_sheets(&Tokens::classic_light(), "classic light");
    plain_sheets(&Tokens::dark_blue(), "blue dark");
    for accent in Accent::ALL {
        for high in [false, true] {
            let what = format!("{accent:?} high {high}");
            plain_sheets(&Tokens::build(false, accent, high), &format!("light {what}"));
            plain_sheets(&Tokens::build_classic(accent, None, high), &format!("classic light {what}"));
            plain_sheets(&Tokens::build(true, accent, high), &format!("dark {what}"));
            plain_sheets(&Tokens::build_dark(DarkStyle::Blue, accent, high), &format!("blue dark {what}"));
        }
    }
}

#[test]
fn classic_dark_gray_keeps_its_frame_for_every_accent() {
    let custom = [Color32::from_rgb(0x20, 0x60, 0x48), Color32::from_rgb(0xC0, 0x48, 0x28)];
    let light = Tokens::light();
    for accent in Accent::ALL {
        for high in [false, true] {
            let colours: &[Option<Color32>] = if accent == Accent::Custom { &[None, Some(custom[0]), Some(custom[1])] } else { &[None] };
            for custom in colours {
                let t = Tokens::build_classic_gray(accent, *custom, high);
                let what = format!("{accent:?} high {high} {custom:?}");
                assert!(t.chrome.is_some(), "{what}");
                assert_eq!(t.high_contrast, high, "{what}");
                assert!(!t.dense && !t.tab_caps && !t.file_tab_fill && !t.row_bar && !t.status_band, "{what}");
                // The ribbon's sheet is square; controls keep Light's corners.
                assert_eq!(t.sheet_radius, 0, "{what}");
                assert_eq!(t.control_radius, light.control_radius, "{what}");
                assert_eq!(t.shadow_popup, Color32::TRANSPARENT, "{what}");
                assert_eq!((t.reading_surface, t.reading_text), (Color32::WHITE, Color32::BLACK), "{what}");
                let frame = t.chrome.expect("frame");
                assert!(luminance(frame.sidebar) < luminance(frame.bar), "{what}");
                assert!(luminance(frame.bar) < luminance(frame.pane_header), "{what}");
                assert!(luminance(frame.sidebar) < luminance(frame.group_header) && luminance(frame.group_header) < luminance(frame.bar), "{what}");
            }
        }
    }
}

#[test]
fn the_classic_dark_gray_choice_is_saved_and_survives_a_restart() {
    let mut a = app();
    a.execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap();
    a.execute("ui.accent", json!({"accent": "teal"})).unwrap();
    let saved: Value = serde_json::to_value(a.prefs()).unwrap();
    assert_eq!(saved["theme"], "classicDarkGray");
    let mut b = app();
    b.apply_prefs(serde_json::from_value(saved).unwrap());
    assert_eq!((b.ui.theme, b.ui.accent), (Appearance::ClassicDarkGray, Accent::Teal));
    let t = shown(&mut b, &egui::Context::default());
    assert!(t.chrome.is_some());
    assert!(!t.dark);
    assert_eq!(t.accent, Tokens::build_classic_gray(Accent::Teal, None, false).accent);
    assert_eq!(
        crate::theme::ThemeChoice { appearance: Appearance::ClassicDarkGray, ..Default::default() }.palette().dark.canvas,
        Tokens::dark().canvas
    );
}
