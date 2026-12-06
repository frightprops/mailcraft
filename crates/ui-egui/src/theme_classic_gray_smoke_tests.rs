// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Classic Dark Gray (#1203) through the APIs a build already had: `ui.theme`, `ui.json` and
//! [`Appearance`] codes. The value is unknown until this theme exists, so these fail on a build
//! without it.

use mailcraft_engine::Session;
use serde_json::{Value, json};

use crate::theme::Appearance;
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

fn app() -> MailApp {
    let mut a = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    a.autosave = false;
    a.session.driver.set_auto_sync(false);
    a
}

#[test]
fn ui_theme_classic_dark_gray_is_saved_and_reads_back() {
    let mut a = app();
    assert_eq!(a.execute("ui.theme", json!({"value": "classicDarkGray"})).unwrap()["value"], "classicDarkGray");
    assert_eq!(a.execute("ui.theme", json!({"value": " ClassicDarkGray "})).unwrap()["value"], "classicDarkGray");
    let saved: Value = serde_json::to_value(a.prefs()).unwrap();
    assert_eq!(saved["theme"], "classicDarkGray");
    let mut b = app();
    b.apply_prefs(serde_json::from_value(saved).unwrap());
    assert_eq!(b.ui.theme.code(), "classicDarkGray");
    assert_eq!(b.ui.theme, a.ui.theme);
}

#[test]
fn classic_dark_gray_is_offered_after_classic_light() {
    let theme = Appearance::from_code("classicDarkGray").expect("classicDarkGray");
    assert_eq!(theme.code(), "classicDarkGray");
    assert_eq!(theme.label(), "Classic Dark Gray");
    assert_eq!(Appearance::from_code(theme.code()), Some(theme));
    // A shorter code is still unknown, as it was before this theme.
    assert!(Appearance::from_code("classicDark").is_none());
    let codes: Vec<&str> = Appearance::ALL.iter().map(|a| a.code()).collect();
    let at = codes.iter().position(|c| *c == "classicDarkGray").expect("offered");
    assert_eq!(codes.get(at - 1).copied(), Some("classicLight"));
    assert_eq!(codes.get(at + 1).copied(), Some("dark"));
    let saved = serde_json::to_value(theme).unwrap();
    assert_eq!(saved, json!("classicDarkGray"));
    let back: Appearance = serde_json::from_value(saved).unwrap();
    assert_eq!(back.code(), "classicDarkGray");
}
