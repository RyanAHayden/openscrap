//! The commands' icons: the pictures in `assets/Icons`, how they show on the light and the dark
//! bars, their greys, and that they are drawn pixel for pixel.

use std::collections::BTreeSet;
use std::path::Path;

use egui::{Color32, ColorImage, Rect, Shape, TextureId, Theme, vec2};
use egui_kittest::Harness;
use openscrap::app::colours::{self, Colours};
use openscrap::app::{commands, icons};

/// The sides icons are drawn at: a menu's, a toolbar's, and a toolbar's with large icons.
const SIDES: [u32; 3] = [16, 24, 32];

#[test]
fn every_picture_is_an_icon_and_every_command_has_one_of_them() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Icons");
    let files = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name());
    let files: BTreeSet<_> = files.map(|name| name.into_string().unwrap()).collect();
    let known = icons::ALL.iter().map(|icon| format!("{}.png", icon().name));
    assert_eq!(files, known.collect());
    assert_eq!(files.len(), icons::ALL.len(), "none is there twice");
    for command in commands::all() {
        let Some(icon) = command.icon else { continue };
        assert!(files.contains(&format!("{}.png", icon().name)));
    }
    let different: BTreeSet<_> = icons::ALL.iter().map(|icon| icon().png).collect();
    assert_eq!(different.len(), files.len(), "no two are the same picture");
}

#[test]
fn pictures_are_square_and_clear_round_the_drawing() {
    for icon in icons::ALL {
        let icon = icon();
        let picture = image::load_from_memory(icon.png).unwrap().to_rgba8();
        let (wide, high) = picture.dimensions();
        assert_eq!(wide, high, "{}", icon.name);
        assert!(wide >= 96, "{} is sharp at 32 points on a screen of 3 to 1", icon.name);
        assert!(picture.pixels().any(|p| p[3] == 0), "{} has clear pixels", icon.name);
        // They were made on magenta, which is cut away.
        let magenta =
            |p: &&image::Rgba<u8>| p[3] > 40 && i32::from(p[0].min(p[2])) - i32::from(p[1]) > 90;
        assert_eq!(picture.pixels().filter(magenta).count(), 0, "{}", icon.name);
    }
}

fn light(colour: Color32) -> f32 {
    let part = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * part(colour.r()) + 0.7152 * part(colour.g()) + 0.0722 * part(colour.b())
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (light(one) + 0.05, light(other) + 0.05);
    one.max(other) / one.min(other)
}

/// How much of the icon's square stands out this much from the face behind it.
fn standing_out(icon: &ColorImage, face: Color32, much: f32) -> f32 {
    let shown = icon.pixels().iter().map(|pixel| face.blend(*pixel));
    let count = shown.filter(|pixel| contrast(*pixel, face) >= much).count();
    count as f32 / icon.pixels().len() as f32
}

fn faces(set: &Colours) -> [Color32; 4] {
    [set.window, set.bars.face, set.bars.pressed, set.bars.picked]
}

#[test]
fn icons_are_easy_to_see_on_light_and_on_dark() {
    for (look, set) in [("light", colours::LIGHT), ("dark", colours::DARK)] {
        for (icon, side) in icons::ALL.iter().flat_map(|icon| SIDES.map(|side| (icon(), side))) {
            let picture = icons::pixels(icon, side, None);
            for face in faces(&set) {
                // The light look's picked row is a mid blue, which even white is only 3:1 on: there
                // an icon shows by its hues, so less is asked.
                let much = if face == colours::LIGHT.bars.picked { 1.5 } else { 3.0 };
                let share = standing_out(&picture, face, much);
                assert!(share >= 0.07, "{look} {} {side}: {share} on {face:?}", icon.name);
            }
        }
    }
}

#[test]
fn greyed_icons_are_grey_and_fainter_and_still_show() {
    for (look, set) in [("light", colours::LIGHT), ("dark", colours::DARK)] {
        let face = set.bars.face;
        for (icon, side) in icons::ALL.iter().flat_map(|icon| SIDES.map(|side| (icon(), side))) {
            let name = format!("{look} {} {side}", icon.name);
            let greyed = icons::pixels(icon, side, Some(set.bars.greys));
            let grey = |p: &Color32| p.r().abs_diff(p.g()).max(p.g().abs_diff(p.b())) <= 1;
            assert!(greyed.pixels().iter().all(grey), "{name}");
            // On a menu, and on the window's colour, as in a toolbar.
            for face in [face, set.window] {
                let share = standing_out(&greyed, face, 1.8);
                assert!(share >= 0.08, "{name}: {share} shows on {face:?}");
            }
            let best = |picture: &ColorImage| {
                let shown = picture.pixels().iter().map(|p| contrast(face.blend(*p), face));
                shown.fold(0.0, f32::max)
            };
            let lit = icons::pixels(icon, side, None);
            assert!(best(&greyed) < best(&lit), "{name} is fainter than when lit");
        }
    }
}

/// What is drawn for the icon: its texture, and its place in pixels of the screen.
fn drawn(h: &Harness<'_>) -> (TextureId, Rect) {
    let mut found = h.output().shapes.iter().filter_map(|one| match &one.shape {
        Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
            Some((mesh.texture_id, mesh.calc_bounds() * h.ctx.pixels_per_point()))
        }
        _ => None,
    });
    let one = found.next().expect("an icon is drawn");
    assert!(found.next().is_none(), "and only one");
    one
}

#[test]
fn an_icon_is_drawn_on_whole_pixels_at_any_scale() {
    for (scale, pixels) in [(1.0, 16), (1.25, 20), (1.5, 24), (2.0, 32), (3.0, 48)] {
        let at = Rect::from_min_size(egui::pos2(7.3, 5.7), vec2(16.0, 16.0));
        let mut h = Harness::builder()
            .with_pixels_per_point(scale)
            .build_ui(move |ui| icons::draw(ui.painter(), at, icons::save, true));
        h.run();
        let (texture, place) = drawn(&h);
        let size = h.ctx.tex_manager().read().meta(texture).unwrap().resolution;
        assert_eq!(size, [pixels, pixels], "at {scale}");
        assert!((place.width() - pixels as f32).abs() < 0.01, "at {scale}: {place:?}");
        for edge in [place.left(), place.top()] {
            assert!((edge - edge.round()).abs() < 0.01, "at {scale}: {place:?}");
        }
    }
}

#[test]
fn each_look_has_its_own_greys_and_a_picture_is_made_once() {
    let made = |theme: Theme, enabled: bool| {
        let at = Rect::from_min_size(egui::pos2(8.0, 8.0), vec2(16.0, 16.0));
        let mut h = Harness::builder()
            .with_theme(theme)
            .build_ui(move |ui| icons::draw(ui.painter(), at, icons::save, enabled));
        h.run();
        let first = drawn(&h).0;
        let count = h.ctx.tex_manager().read().num_allocated();
        h.run_steps(3);
        assert_eq!(drawn(&h).0, first);
        assert_eq!(h.ctx.tex_manager().read().num_allocated(), count);
    };
    for theme in [Theme::Light, Theme::Dark] {
        made(theme, true);
        made(theme, false);
    }
    let of =
        |set: Colours| icons::pixels(icons::save(), 16, Some(set.bars.greys)).pixels().to_vec();
    assert_ne!(of(colours::LIGHT), of(colours::DARK));
}
