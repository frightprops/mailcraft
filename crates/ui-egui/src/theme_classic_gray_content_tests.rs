// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Classic Dark Gray's content tier (#1203): the white reading page, the warm calendar grid,
//! the people card, and flat menus. Other palettes keep the fills they already had.

use egui::Color32;
use mailcraft_engine::Session;

use crate::calendar_view::{column_fills, grid_line, month_cell_fill};
use crate::reading::{Place, on_light_page};
use crate::theme::{Accent, Appearance, ThemeChoice, Tokens};
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

fn app() -> MailApp {
    let mut a = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    a.autosave = false;
    a.session.driver.set_auto_sync(false);
    a
}

fn channel(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn luminance(c: Color32) -> f32 {
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

fn ratio(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn the_reading_page_stays_white_whatever_light_messages_says() {
    let gray = Tokens::classic_gray();
    for light_messages in [false, true] {
        assert_eq!(gray.reading_body_fill(light_messages, true), gray.reading_surface);
        let laid = gray.reading_layout(true);
        assert_eq!((laid.surface, laid.text, laid.dark), (Color32::WHITE, Color32::BLACK, false));
    }
    // A quote under a reply is not the reading page.
    assert_eq!(gray.reading_body_fill(true, false), gray.reading_surface);
    assert_eq!(gray.reading_layout(false).text, gray.text);

    let mut a = app();
    a.ui.theme = Appearance::ClassicDarkGray;
    for light_messages in [false, true] {
        a.ui.light_messages = light_messages;
        assert!(on_light_page(&a, Place::Pane));
        assert!(on_light_page(&a, Place::Window(1)));
        assert!(!on_light_page(&a, Place::Quote));
        assert!(!on_light_page(&a, Place::Preview));
    }
}

#[test]
fn light_and_dark_reading_fills_are_unchanged() {
    let light = Tokens::light();
    let dark = Tokens::dark();
    assert_eq!(light.reading_body_fill(false, true), light.surface);
    assert_eq!(light.reading_body_fill(true, true), Tokens::light().surface);
    assert_eq!(light.reading_layout(false).surface, light.surface);
    assert_eq!(light.reading_layout(true).text, Tokens::light().text);
    assert_eq!(dark.reading_body_fill(false, true), dark.surface);
    assert_eq!(dark.reading_body_fill(true, true), Tokens::light().surface);
    assert_eq!(dark.reading_layout(true).text, Tokens::light().text);
    assert_eq!(dark.reading_layout(true).surface, Tokens::light().surface);
    assert_eq!(light.for_reading().text, light.text);
    assert_eq!(dark.for_reading().surface, dark.surface);

    let mut a = app();
    a.ui.theme = Appearance::Light;
    a.ui.light_messages = false;
    assert!(!on_light_page(&a, Place::Pane));
    a.ui.light_messages = true;
    assert!(on_light_page(&a, Place::Pane));
    a.ui.theme = Appearance::Dark;
    a.ui.light_messages = false;
    assert!(!on_light_page(&a, Place::Pane));
    a.ui.light_messages = true;
    assert!(on_light_page(&a, Place::Pane) && !on_light_page(&a, Place::Quote));
}

#[test]
fn the_slot_and_the_people_row_use_their_own_fills() {
    let gray = Tokens::classic_gray();
    assert_eq!((gray.slot_selected, gray.on_slot_selected), (gray.accent, gray.on_accent));
    assert_ne!(gray.slot_selected, gray.selection);
    assert_ne!(gray.selection_people, gray.selection);
    assert_ne!(gray.card_surface, gray.surface);

    for t in [Tokens::light(), Tokens::dark()] {
        assert_eq!((t.slot_selected, t.on_slot_selected), (t.selection, t.text));
        assert_eq!(t.selection_people, t.selection);
        assert_eq!(t.card_surface, t.surface);
    }
}

#[test]
fn the_calendar_grid_uses_the_warm_hours_and_a_light_today() {
    let gray = Tokens::classic_gray();
    assert_eq!(column_fills(&gray, false), (gray.work_hours, gray.off_hours));
    let (today_work, today_off) = column_fills(&gray, true);
    assert_ne!(today_work, gray.today);
    assert_ne!(today_off, gray.off_hours);
    // The tint stays nearer the warm hour than the solid today wash.
    let dist = |a: Color32, b: Color32| {
        let d = |x: u8, y: u8| u32::from(x.abs_diff(y));
        d(a.r(), b.r()) + d(a.g(), b.g()) + d(a.b(), b.b())
    };
    assert!(dist(today_work, gray.work_hours) < dist(today_work, gray.today));
    assert_eq!(month_cell_fill(&gray, false, false), Some(gray.work_hours));
    assert_eq!(month_cell_fill(&gray, false, true), Some(gray.off_hours));
    assert_eq!(month_cell_fill(&gray, true, false), Some(today_work));

    let start = 8 * 60;
    let end = 17 * 60;
    assert_eq!(grid_line(&gray, 9 * 60, start, end), gray.hour_line);
    assert_eq!(grid_line(&gray, start, start, end), gray.work_boundary);
    assert_eq!(grid_line(&gray, end, start, end), gray.work_boundary);
    assert_eq!(grid_line(&gray, 30, start, end), gray.half_hour_line);

    let light = Tokens::light();
    assert_eq!(column_fills(&light, false), (light.surface, light.off_hours));
    assert_eq!(column_fills(&light, true).0, light.today);
    assert_eq!(column_fills(&light, true).1, light.off_hours.lerp_to_gamma(light.today, 0.6));
    assert_eq!(month_cell_fill(&light, false, false), None);
    assert_eq!(month_cell_fill(&light, true, false), Some(light.today));
    assert_eq!(month_cell_fill(&light, false, true), Some(light.off_hours));
    assert_eq!(grid_line(&light, start, start, end), light.hour_line);
    assert_eq!(grid_line(&light, 30, start, end), light.half_hour_line);
    assert_eq!(light.hour_line, light.border);
    assert_eq!(light.half_hour_line, light.border.linear_multiply(0.45));
}

#[test]
fn the_list_wash_reads_and_is_clearly_its_accent() {
    for high in [false, true] {
        let min = if high { 7.0 } else { 4.5 };
        for accent in [Accent::Blue, Accent::Teal, Accent::Violet] {
            let t = Tokens::build_classic_gray(accent, None, high);
            assert!(ratio(t.text, t.selection) >= min, "{accent:?} high {high} text on selection");
            assert!(ratio(t.text_dim, t.selection) >= min, "{accent:?} high {high} dim on selection");
            assert!(ratio(t.accent_text, t.selection) >= min, "{accent:?} high {high} accent text on selection");
            assert!(ratio(t.text, t.today) >= min, "{accent:?} high {high} text on today");
            // More of the accent's own channel than a grey wash has.
            let (lead, other) = match accent {
                Accent::Blue => (t.selection.b(), t.selection.r().max(t.selection.g())),
                Accent::Teal => (t.selection.g().max(t.selection.b()), t.selection.r()),
                Accent::Violet => (t.selection.b(), t.selection.g()),
                _ => (0, 0),
            };
            let selection = t.selection;
            assert!(u16::from(lead) >= u16::from(other) + 16, "{accent:?} {selection:?}");
        }
    }
}

#[test]
fn menus_use_the_sheet_and_no_shadow() {
    let ctx = egui::Context::default();
    let choice = ThemeChoice { appearance: Appearance::ClassicDarkGray, ..Default::default() };
    crate::theme::apply(&ctx, egui::ThemePreference::Light, &choice);
    let v = ctx.style_of(egui::Theme::Light).visuals.clone();
    let t = Tokens::classic_gray();
    assert_eq!(v.window_fill, t.menu);
    assert_eq!(v.window_stroke, egui::Stroke::new(1.0, t.border_strong));
    assert_eq!(v.popup_shadow.color, t.shadow_popup);
    assert_eq!(v.window_shadow.color, t.shadow_popup);
    assert_eq!(v.popup_shadow.color.a(), 0);
    assert_eq!((v.popup_shadow.blur, v.window_shadow.blur), (0, 0));
    assert_eq!(t.sheet_radius, 0);

    let light = ThemeChoice { appearance: Appearance::Light, ..Default::default() };
    crate::theme::apply(&ctx, egui::ThemePreference::Light, &light);
    let v = ctx.style_of(egui::Theme::Light).visuals.clone();
    assert!(v.popup_shadow.color.a() > 0);
    assert!(v.window_shadow.blur > 0);
}
