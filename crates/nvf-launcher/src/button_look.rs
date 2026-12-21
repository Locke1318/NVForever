//! A theme's button pictures in the window (phase 3 of #6949; docs/design/launcher-custom-themes.md,
//! "Pictures (phases 2 and 3)") [design]: which picture each kind of button wears this frame, and
//! how it is drawn: the picture, then a hover or pressed picture (or a tint), then a plate in
//! the button's theme colour behind the label, only as solid as 4.5:1 needs.

use crate::theme::{self, Kind};
use crate::theme_picture::Range;
use eframe::egui::{self, Color32, CornerRadius, Rect, Shape, TextureId};
use std::cell::Cell;

/// One picture to draw: the texture and the colours it holds.
#[derive(Debug, Clone, Copy)]
pub struct Pic {
    pub id: TextureId,
    pub range: Range,
}

/// What a kind of button wears: its picture, and its hover and pressed ones when it has them.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub normal: Pic,
    pub hover: Option<Pic>,
    pub pressed: Option<Pic>,
}

thread_local! {
    /// This frame's looks, for [`Kind::Play`], `Regular` and `Tab`.
    static LOOKS: Cell<[Option<Look>; 3]> = const { Cell::new([None; 3]) };
}

/// Sets this frame's looks (the theme in use's, or the editor's draft while Show is on).
pub fn set(looks: [Option<Look>; 3]) {
    LOOKS.with(|l| l.set(looks));
}

/// The look of `kind` for a button in `ui`, if it wears one: only the launcher's own pages
/// (the panels), not dialogs, menus or the theme editor, and only the three kinds.
pub fn look_for(ui: &egui::Ui, kind: Kind) -> Option<Look> {
    if ui.layer_id().order != egui::Order::Background || theme::is_scoped() {
        return None;
    }
    let i = match kind {
        Kind::Play => 0,
        Kind::Regular => 1,
        Kind::Tab => 2,
        Kind::Own => return None,
    };
    LOOKS.with(|l| l.get())[i]
}

/// How a button is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Normal,
    Hover,
    /// Pressed, or a tab that is on.
    Pressed,
}

/// The white laid over a picture on hover when the theme gave no hover picture.
pub const HOVER_TINT: (Color32, u8) = (Color32::WHITE, 40);
/// The black laid over a picture when pressed (or on) and the theme gave no pressed picture.
pub const PRESSED_TINT: (Color32, u8) = (Color32::BLACK, 72);
/// The contrast the label keeps over the picture.
pub const TEXT_RATIO: f32 = 4.5;

/// The picture drawn in `state`, and the tint laid over it (none when the theme gave the
/// state its own picture).
pub fn choose(look: &Look, state: State) -> (Pic, Option<(Color32, u8)>) {
    match state {
        State::Normal => (look.normal, None),
        State::Hover => match look.hover {
            Some(p) => (p, None),
            None => (look.normal, Some(HOVER_TINT)),
        },
        State::Pressed => match look.pressed {
            Some(p) => (p, None),
            None => (look.hover.unwrap_or(look.normal), Some(PRESSED_TINT)),
        },
    }
}

/// The darkest and the brightest colour a button picture shows, over the panels it sits on.
fn bounds(range: Range) -> (Color32, Color32) {
    let p = theme::p();
    let (d1, l1) = range.over(p.bg);
    let (d2, l2) = range.over(p.panel);
    let lo = |a: Color32, b: Color32| Color32::from_rgb(a.r().min(b.r()), a.g().min(b.g()), a.b().min(b.b()));
    let hi = |a: Color32, b: Color32| Color32::from_rgb(a.r().max(b.r()), a.g().max(b.g()), a.b().max(b.b()));
    (lo(d1, d2), hi(l1, l2))
}

/// The darkest and brightest colour `pic` shows once `tint` is laid over it.
pub fn shown_bounds(range: Range, tint: Option<(Color32, u8)>) -> (Color32, Color32) {
    let (dark, light) = bounds(range);
    match tint {
        Some((c, a)) => (crate::readable::over(dark, c, a), crate::readable::over(light, c, a)),
        None => (dark, light),
    }
}

/// The least alpha of a `plate` over a picture showing `dark` to `light` that keeps `ink`
/// at 4.5:1 on every colour of the picture and on the same side of the text's luminance as the
/// plate itself (so no colour between the two dips under the ratio). 0: the picture is already
/// easy to read on, no plate. One step is added to what the search finds (the GPU blends in
/// floats, and egui dithers).
pub fn plate_alpha(dark: Color32, light: Color32, plate: Color32, ink: Color32) -> u8 {
    let side = |c: Color32| theme::luminance(c) > theme::luminance(ink);
    let want = side(plate);
    let ok = |a: u8| {
        [dark, light].into_iter().all(|back| {
            let c = if a == 0 { back } else { crate::readable::over(back, plate, a) };
            theme::contrast(ink, c) >= TEXT_RATIO && (a == 0 || side(c) == want)
        })
    };
    match (0..=255u8).find(|&a| ok(a)) {
        Some(0) => {
            // Easy to read on without a plate, if both ends are on one side of the ink.
            if side(dark) == side(light) {
                0
            } else {
                (1..=255u8).find(|&a| ok(a)).map_or(255, |a| a.saturating_add(1))
            }
        }
        Some(a) => a.saturating_add(1),
        None => 255,
    }
}

/// The shapes of a button picture in `rect`: the picture, its tint, then the label plate.
pub fn shapes(look: &Look, state: State, enabled: bool, rect: Rect, plate: Color32, ink: Color32) -> Vec<Shape> {
    let (pic, tint) = choose(look, state);
    let (dark, light) = shown_bounds(pic.range, tint);
    let radius = CornerRadius::same(theme::p().radius(4));
    let mut out = Vec::with_capacity(3);
    let white = if enabled { Color32::WHITE } else { Color32::WHITE.gamma_multiply(0.5) };
    out.push(Shape::image(pic.id, rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), white));
    if let Some((c, a)) = tint {
        out.push(Shape::rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)));
    }
    let alpha = plate_alpha(dark, light, plate, ink);
    if alpha > 0 {
        let opaque = Color32::from_rgb(plate.r(), plate.g(), plate.b());
        out.push(Shape::rect_filled(rect.shrink(3.0), radius, opaque.gamma_multiply_u8(alpha)));
    }
    out
}
