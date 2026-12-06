// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Classic Dark Gray (#1203): a mid-light look with a dark frame, for people used to the dark grey
//! of the classic desktop mail programs. The sheets the rest of the window already paints — the
//! ribbon, the lists, the menus — stay mid-light with dark ink, so the contrast pairs and a custom
//! accent keep the light backgrounds they are fitted to. The dark frame lives in [`ChromeTokens`]
//! and is drawn by [`Tokens::on_chrome`]. The reading pane is white. Flat, like Light's corners and spacing: no popup
//! shadow. The accent rows are hand-written for these greys. Each value was chosen for this
//! palette and checked by `theme_contrast_tests.rs`.

use egui::{Color32, Stroke};

use super::ChromeTokens;
use super::Tokens;
use super::accent::{Accent, AccentInk, DEFAULT_CUSTOM_COLOR, custom_ink};

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn pick(high_contrast: bool, normal: u32, strong: u32) -> Color32 {
    hex(if high_contrast { strong } else { normal })
}

/// Accent colours on the mid-light sheets. A custom accent is fitted to the sheets.
fn classic_gray_ink(accent: Accent, high_contrast: bool, custom: Option<Color32>, base: &Tokens) -> AccentInk {
    let row = |a, at, oa, soft, st, sel, today| AccentInk {
        accent: hex(a),
        text: hex(at),
        on_accent: hex(oa),
        soft: hex(soft),
        soft_text: hex(st),
        selection: hex(sel),
        today: hex(today),
    };
    match (accent, high_contrast) {
        // The list wash and today's column are light but clearly the accent: a grey wash
        // disappears on the mid-light sheet. Checked against the sheet's ink in
        // `theme_contrast_tests`.
        (Accent::Blue, false) => row(0x2664CA, 0x1B478F, 0xFFFFFF, 0xC3C8D2, 0x1B478F, 0xA8C0EE, 0xB2CAF4),
        (Accent::Teal, false) => row(0x0C7566, 0x085348, 0xFFFFFF, 0xBEC8CA, 0x085348, 0x9FCFC8, 0xA6D9D3),
        (Accent::Violet, false) => row(0x6A4CDC, 0x4C369E, 0xFFFFFF, 0xC8C6D4, 0x4C369E, 0xC8B8EA, 0xD0C4F2),
        (Accent::Graphite, false) => row(0x58677D, 0x3F4A5A, 0xFFFFFF, 0xC6C8CC, 0x3F4A5A, 0xBDBFC4, 0xBABCC1),
        (Accent::Blue, true) => row(0x0E2B69, 0x0E2B67, 0xFFFFFF, 0xC3C8D2, 0x0E2B67, 0xA8C0EE, 0xB2CAF4),
        (Accent::Teal, true) => row(0x07342F, 0x073530, 0xFFFFFF, 0xBEC8CA, 0x073530, 0x9FCFC8, 0xA6D9D3),
        (Accent::Violet, true) => row(0x2A1D74, 0x2B1E76, 0xFFFFFF, 0xC8C6D4, 0x2B1E76, 0xC8B8EA, 0xD0C4F2),
        (Accent::Graphite, true) => row(0x272F3B, 0x262E3A, 0xFFFFFF, 0xC6C8CC, 0x262E3A, 0xBDBFC4, 0xBABCC1),
        (Accent::Custom, _) => custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), base),
    }
}

/// The accent as marks on the dark frame: pale, so they read on the bar. A custom accent is the
/// fitted colour eased toward white.
fn chrome_marks(accent: Accent, fitted: Color32) -> (Color32, Color32, Color32) {
    let row = |text, line, rail| (hex(text), hex(line), hex(rail));
    match accent {
        Accent::Blue => row(0xD2E0F6, 0xA4BEE9, 0xBED1EF),
        Accent::Teal => row(0xCDE4E0, 0x99C5BF, 0xB6D6D1),
        Accent::Violet => row(0xE1DBFA, 0xC0B4F0, 0xD2C9F5),
        Accent::Graphite => row(0xDCE0E4, 0xB9BFC8, 0xCDD1D8),
        Accent::Custom => {
            // Far enough toward white that the mark still reads on the lighter pane header.
            (fitted.lerp_to_gamma(Color32::WHITE, 0.88), fitted.lerp_to_gamma(Color32::WHITE, 0.70), fitted.lerp_to_gamma(Color32::WHITE, 0.74))
        }
    }
}

fn chrome(high_contrast: bool) -> ChromeTokens {
    if high_contrast {
        ChromeTokens {
            bar: hex(0x323438),
            sidebar: hex(0x24262A),
            status_bar: hex(0x383A3E),
            pane_header: hex(0x44464A),
            group_header: hex(0x2C2E32),
            mini_calendar: hex(0x404246),
            folder_selected: hex(0x4C4E52),
            hover: hex(0x3C3E42),
            pressed: hex(0x484A4E),
            border: hex(0x6A6C70),
            text: Color32::WHITE,
            text_dim: hex(0xF4F5F8),
            text_disabled: hex(0xD0D2D6),
            icon: hex(0xF6F7F9),
            accent_text: hex(0xD2E0F6),
            tab_underline: hex(0xA4BEE9),
            rail_active: hex(0xBED1EF),
        }
    } else {
        ChromeTokens {
            bar: hex(0x4A4C50),
            sidebar: hex(0x3A3C40),
            status_bar: hex(0x505256),
            pane_header: hex(0x606266),
            group_header: hex(0x46484C),
            mini_calendar: hex(0x5A5C60),
            folder_selected: hex(0x6C6E72),
            hover: hex(0x55575B),
            pressed: hex(0x64666A),
            border: hex(0x6A6C70),
            text: Color32::WHITE,
            text_dim: hex(0xF2F3F6),
            text_disabled: hex(0xD0D2D6),
            icon: hex(0xF2F3F5),
            accent_text: hex(0xD2E0F6),
            tab_underline: hex(0xA4BEE9),
            rail_active: hex(0xBED1EF),
        }
    }
}

/// Mid-light sheets, white reading pane, warm calendar hours, and the dark frame. The accent is
/// applied by [`Tokens::build_classic_gray`].
fn classic_gray_sheets(high_contrast: bool) -> Tokens {
    let t = Tokens::light();
    let canvas = hex(0xC9CACD);
    let ribbon = hex(0xBBBCBF);
    let surface = hex(0xD2D3D6);
    let panel = hex(0xCFD0D3);
    let text = pick(high_contrast, 0x1E1F22, 0x101214);
    let dim = pick(high_contrast, 0x3A3C42, 0x24262C);
    let border = pick(high_contrast, 0xA4A6AA, 0x1A1C20);
    let input_border = pick(high_contrast, 0x5C5E64, 0x1A1C20);
    Tokens {
        dark: false,
        high_contrast,
        title_bar: canvas,
        tab_strip: canvas,
        nav: canvas,
        canvas,
        status_bar: canvas,
        lane: hex(0xC3C5C9),
        ribbon,
        menu: ribbon,
        panel,
        surface,
        input: hex(0xC6C7CA),
        border,
        border_strong: pick(high_contrast, 0x7E8085, 0x101214),
        border_faint: pick(high_contrast, 0xC2C4C8, 0x5E6066),
        rule: pick(high_contrast, 0x909298, 0x5A5C62),
        text,
        text_dim: dim,
        group_label: dim,
        text_disabled: pick(high_contrast, 0x5A5C62, 0x4E5056),
        icon: pick(high_contrast, 0x2E3034, 0x181A1E),
        hover: hex(0xC4C5C9),
        pressed: hex(0xB8BABC),
        input_border,
        field_edge: input_border,
        selection_unfocused: hex(0xC4C6CA),
        selection_edge_unfocused: pick(high_contrast, 0x565860, 0x3A3C42),
        off_hours: hex(0xA3A09B),
        pill_quiet: hex(0xC0C2C6),
        track: hex(0xB0B2B6),
        ribbon_edge: Stroke::new(1.0, border),
        hover_subtle: hex(0xC8C9CD),
        hover_nav: hex(0xC3C5C9),
        surface_sunken: hex(0xB0B2B6),
        backstage_column: panel,
        backstage_ink: text,
        ink_on_light: text,
        ink_on_dark: Color32::WHITE,
        group_header: Color32::TRANSPARENT,
        shadow_popup: Color32::TRANSPARENT,
        scrim: Color32::from_black_alpha(80),
        find_highlight: Color32::from_rgba_unmultiplied(0xE6, 0xC2, 0x2A, 0xC0),
        flagged_row: hex(0xE2D4D6),
        overdue: pick(high_contrast, 0x8A1C14, 0x5C100C),
        red: pick(high_contrast, 0x8E1E1A, 0x6A1210),
        green: pick(high_contrast, 0x0C5A30, 0x09311B),
        blue: pick(high_contrast, 0x1A4E9E, 0x0C2958),
        orange: pick(high_contrast, 0x8A4E08, 0x6A3A08),
        icon_red: pick(high_contrast, 0x9A2840, 0x7A1830),
        icon_yellow: pick(high_contrast, 0x7A5208, 0x5C4008),
        icon_green: pick(high_contrast, 0x1A6840, 0x146030),
        icon_purple: pick(high_contrast, 0x6A3E9A, 0x5A3888),
        // A flat sheet: square corners, and no popup shadow (set above).
        sheet_radius: 0,
        chrome: Some(chrome(high_contrast)),
        reading_surface: Color32::WHITE,
        reading_text: Color32::BLACK,
        card_surface: hex(0xEEEFF1),
        work_hours: hex(0xD0CDC8),
        hour_line: hex(0x524F4A),
        half_hour_line: hex(0x93908B),
        work_boundary: hex(0x47443F),
        selection_people: hex(0xB6B8BC),
        ..t
    }
}

impl Tokens {
    /// Classic Dark Gray in the blue accent, at ordinary contrast.
    pub fn classic_gray() -> Tokens {
        Tokens::build_classic_gray(Accent::Blue, None, false)
    }

    /// Classic Dark Gray in `accent` (with `custom` as the colour when the accent is a custom one,
    /// fitted to these sheets), with high contrast on or off. High contrast keeps the mid-light
    /// sheets and darkens the ink, the borders and the frame; it does not call
    /// [`Tokens::high_contrast`], which would paint the light theme's near-whites over the sheets.
    pub fn build_classic_gray(accent: Accent, custom: Option<Color32>, high_contrast: bool) -> Tokens {
        let base = classic_gray_sheets(high_contrast);
        let mut tokens = base.with_accent(classic_gray_ink(accent, high_contrast, custom, &base));
        // A selected hour is the accent itself, not the list's light wash. Marks on the frame are
        // a light tint of the same accent.
        tokens.slot_selected = tokens.accent;
        tokens.on_slot_selected = tokens.on_accent;
        if let Some(frame) = tokens.chrome.as_mut() {
            let (accent_text, tab_underline, rail_active) = chrome_marks(accent, tokens.accent);
            frame.accent_text = accent_text;
            frame.tab_underline = tab_underline;
            frame.rail_active = rail_active;
        }
        tokens
    }
}
