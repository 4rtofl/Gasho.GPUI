// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The languages the web's app is offered in are drawn there with its own fonts (`crates/ui-kit/src/fonts.rs`).

use std::collections::BTreeMap;
use std::path::Path;

use gasho_gpui::trial::{LANGUAGES, NOT_ON_WEB};

use crate::ui::fonts::on_web;

#[test]
fn the_fonts_of_the_web_have_every_letter_of_the_languages_offered_there() {
    let mut found = BTreeMap::new();
    for language in LANGUAGES.iter().filter(|language| !NOT_ON_WEB.contains(&language.tag)) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales").join(language.tag);
        let mut texts = language.name.to_owned();
        let files = std::fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
        for file in files.filter(|file| file.extension().is_some_and(|extension| extension == "ftl")) {
            let file = std::fs::read_to_string(file).unwrap();
            texts.extend(file.lines().filter(|line| !line.starts_with('#')));
        }
        for c in texts.chars().filter(|c| !c.is_ascii()) {
            found.entry(c).or_insert(language.tag);
        }
    }
    assert_eq!(found.get(&'я'), Some(&"ru"), "the texts are read");
    let faces = on_web::FILES.map(|file| ttf_parser::Face::parse(file, 0).unwrap());
    found.retain(|&c, _| on_web::is_the_fonts_to_draw(c) && faces.iter().all(|face| face.glyph_index(c).is_none()));
    assert_eq!(found, BTreeMap::new());
}
