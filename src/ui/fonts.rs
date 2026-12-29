// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The fonts of gasho-web (`--font-sans` and `--font-mono` of `packages/plugin-sdk/theme.css`): the UI in Gen Interface
//! JP (Inter with Noto Sans JP; SIL OFL 1.1, `assets/licenses/gen-interface-jp-OFL.txt`), shipped in the program in the
//! weights the UI uses, and code in [`MONO`](super::theme::MONO) with its Japanese in Gen Interface JP.
//!
//! The fonts are `GenInterfaceJP-{Regular,Medium,SemiBold}.ttf` of the release v0.8.0 of
//! <https://github.com/yamatoiizuka/gen-interface-jp>, the version of the npm package `gen-interface-jp` gasho-web uses.

use std::borrow::Cow;
use std::sync::OnceLock;

use gasho_gpui::i18n::{self, Language};
use gasho_gpui::trial::LANGUAGES;
use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, SharedString, StyledText,
    TextRun, Window,
};

const GEN_INTERFACE_JP: &str = "Gen Interface JP";

/// 400, 500 and 600: bold text is shown in 600, as in gasho-web.
pub(super) const GEN_INTERFACE_JP_FILES: [&[u8]; 3] = [
    include_bytes!("../../assets/fonts/GenInterfaceJP-Regular.ttf"),
    include_bytes!("../../assets/fonts/GenInterfaceJP-Medium.ttf"),
    include_bytes!("../../assets/fonts/GenInterfaceJP-SemiBold.ttf"),
];

/// [`MONO`](super::theme::MONO) on the web, where the app has no fonts but its own: Liberation Mono 2.1.5's
/// (<https://github.com/liberationfonts/liberation-fonts>; SIL OFL 1.1, `assets/licenses/liberation-fonts-OFL.txt`).
#[cfg(any(target_family = "wasm", test))]
const LIBERATION_MONO_FILES: [&[u8]; 2] = [
    include_bytes!("../../assets/fonts/LiberationMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/LiberationMono-Bold.ttf"),
];

/// The symbols neither of the two above has (✻, ✕, ❯, the braille of a spinner), on the web alone: the text system looks
/// for what a font lacks in every font added. DejaVu Sans 2.37 (<https://dejavu-fonts.github.io/>; Bitstream Vera's
/// license and Arev's, `assets/licenses/dejavu-fonts-LICENSE.txt`).
#[cfg(any(target_family = "wasm", test))]
const DEJAVU_SANS_FILE: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");

/// What gasho-web's `--font-sans` falls back to after Gen Interface JP, in its order.
const STAND_INS: [&str; 3] = ["Hiragino Sans", "Noto Sans JP", "Yu Gothic UI"];

/// GPUI's name for the platform's own UI font.
const SYSTEM_UI: &str = ".SystemUIFont";

static SANS: OnceLock<&'static str> = OnceLock::new();

/// The tags of the languages set in a font of the OS's, each with it.
static OF_THE_OS: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();

/// The fonts of macOS, Windows and Linux that set the language `tag`, where Gen Interface JP does not: it has the letters
/// of Chinese as Japanese writes them, and lacks some, which would stand among them in another font.
fn of_the_os(tag: &str) -> &'static [&'static str] {
    match tag {
        "zh-Hans" => &[
            "PingFang SC",
            "Microsoft YaHei UI",
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Source Han Sans SC",
        ],
        "zh-Hant" => &[
            "PingFang TC",
            "Microsoft JhengHei UI",
            "Noto Sans CJK TC",
            "Noto Sans TC",
            "Source Han Sans TC",
        ],
        _ => &[],
    }
}

/// Adds Gen Interface JP to the app's fonts, or picks the font [`sans`] gives when it cannot be added; finds the OS's.
pub fn load(cx: &App) {
    let files = GEN_INTERFACE_JP_FILES.iter().map(|&file| Cow::Borrowed(file)).collect();
    let family = match cx.text_system().add_fonts(files) {
        Ok(()) => GEN_INTERFACE_JP,
        Err(e) => {
            eprintln!("Gen Interface JP を読み込めませんでした: {e:#}");
            stand_in(&cx.text_system().all_font_names())
        }
    };
    SANS.get_or_init(|| family);
    let tags = LANGUAGES.iter().map(|language| language.tag);
    let tags: Vec<_> = tags.filter(|tag| !of_the_os(tag).is_empty()).collect();
    if !tags.is_empty() {
        let installed = cx.text_system().all_font_names();
        let found = |tag| Some((tag, first_installed(of_the_os(tag), &installed)?));
        OF_THE_OS.get_or_init(|| tags.into_iter().filter_map(found).collect());
    }
    #[cfg(target_family = "wasm")]
    {
        let files = LIBERATION_MONO_FILES.into_iter().chain([DEJAVU_SANS_FILE]);
        if let Err(e) = cx.text_system().add_fonts(files.map(Cow::Borrowed).collect()) {
            eprintln!("Liberation Mono と DejaVu Sans を読み込めませんでした: {e:#}");
        }
    }
}

/// The family of the UI's text in the language the screens are in: Gen Interface JP once [`load`] added it.
pub fn sans() -> &'static str {
    sans_of(i18n::in_use())
}

/// The family of text in `language`.
pub(super) fn sans_of(language: &Language) -> &'static str {
    let mut found = OF_THE_OS.get().into_iter().flatten();
    match found.find(|(tag, _)| *tag == language.tag) {
        Some(&(_, family)) => family,
        None => SANS.get().copied().unwrap_or(GEN_INTERFACE_JP),
    }
}

fn stand_in(installed: &[String]) -> &'static str {
    first_installed(&STAND_INS, installed).unwrap_or(SYSTEM_UI)
}

fn first_installed(families: &[&'static str], installed: &[String]) -> Option<&'static str> {
    let mut families = families.iter().copied();
    families.find(|family| installed.iter().any(|name| name == family))
}

/// Kana, kanji, CJK punctuation and full-width forms: what a monospaced font lacks and gasho-web shows in Gen
/// Interface JP. GPUI's fallback fonts cannot name a font added to the app, so a run has to be given it.
pub(super) fn is_cjk(c: char) -> bool {
    matches!(
        c,
        '\u{2E80}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE30}'..='\u{FE4F}'
            | '\u{FF00}'..='\u{FFEF}'
            | '\u{20000}'..='\u{3FFFF}'
    )
}

/// `runs` of `text` with each stretch of CJK in them set in [`sans`], the rest as it was.
pub fn cjk_in_sans(text: &str, runs: Vec<TextRun>) -> Vec<TextRun> {
    let family = sans();
    if text.is_ascii() || runs.iter().all(|run| run.font.family.as_ref() == family) {
        return runs;
    }
    let mut split = Vec::with_capacity(runs.len());
    let mut start = 0;
    for run in runs {
        let end = start + run.len;
        if run.font.family.as_ref() == family {
            split.push(run);
            start = end;
            continue;
        }
        let mut piece = start;
        let mut cjk = false;
        let mut push = |from: usize, to: usize, cjk: bool| {
            if to > from {
                let mut part = TextRun {
                    len: to - from,
                    ..run.clone()
                };
                if cjk {
                    part.font.family = family.into();
                }
                split.push(part);
            }
        };
        for (i, c) in text[start..end].char_indices() {
            let at = start + i;
            if is_cjk(c) != cjk {
                push(piece, at, cjk);
                piece = at;
                cjk = !cjk;
            }
        }
        push(piece, end, cjk);
        start = end;
    }
    split
}

/// Text in the window's font, with its CJK in [`sans`]: for the text of an element in [`MONO`](super::theme::MONO).
pub fn mono_text(text: impl Into<SharedString>) -> MonoText {
    let text = text.into();
    MonoText {
        styled: StyledText::new(text.clone()),
        text,
    }
}

pub struct MonoText {
    text: SharedString,
    styled: StyledText,
}

impl MonoText {
    /// Where its text was laid out, once it is prepainted.
    pub fn layout(&self) -> &gpui::TextLayout {
        self.styled.layout()
    }
}

impl Element for MonoText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        if !self.text.is_ascii() {
            let runs = cjk_in_sans(&self.text, vec![window.text_style().to_run(self.text.len())]);
            self.styled = StyledText::new(self.text.clone()).with_runs(runs);
        }
        self.styled.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.styled
            .prepaint(id, inspector_id, bounds, request_layout, window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut (),
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.styled
            .paint(id, inspector_id, bounds, request_layout, prepaint, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Hsla, font};

    use gasho_gpui::trial::NOT_ON_WEB;

    use super::*;

    fn run(len: usize, family: &'static str) -> TextRun {
        TextRun {
            len,
            font: font(family),
            color: Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }
    }

    fn parts(runs: &[TextRun]) -> Vec<(usize, &str)> {
        runs.iter().map(|r| (r.len, r.font.family.as_ref())).collect()
    }

    #[test]
    fn cjk_goes_to_sans_and_the_rest_stays() {
        let text = "cat 日本語.txt「ａ」";
        let runs = cjk_in_sans(text, vec![run(text.len(), "Menlo")]);
        assert_eq!(
            parts(&runs),
            [(4, "Menlo"), (9, GEN_INTERFACE_JP), (4, "Menlo"), (9, GEN_INTERFACE_JP)]
        );
    }

    #[test]
    fn the_runs_given_keep_their_bounds() {
        let text = "a日b本";
        let runs = cjk_in_sans(text, vec![run(4, "Menlo"), run(4, "Menlo")]);
        assert_eq!(
            parts(&runs),
            [(1, "Menlo"), (3, GEN_INTERFACE_JP), (1, "Menlo"), (3, GEN_INTERFACE_JP)]
        );
    }

    #[test]
    fn a_run_in_sans_stays_whole() {
        let text = "a日本b";
        let runs = cjk_in_sans(text, vec![run(text.len(), GEN_INTERFACE_JP)]);
        assert_eq!(parts(&runs), [(text.len(), GEN_INTERFACE_JP)]);
    }

    #[test]
    fn ascii_and_other_scripts_stay_in_the_font() {
        let text = "─ é → x";
        assert_eq!(
            parts(&cjk_in_sans(text, vec![run(text.len(), "Menlo")])),
            [(text.len(), "Menlo")]
        );
    }

    /// The characters of the app's own text: its source without the comments, the tests and the names of the languages.
    fn drawn(dir: &std::path::Path, found: &mut std::collections::BTreeMap<char, String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if path.is_dir() {
                drawn(&path, found);
            } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
                let source = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
                let app = source.split("#[cfg(test)]\nmod tests {").next().unwrap();
                let lines = app.lines().filter(|line| !line.trim_start().starts_with("//"));
                for line in lines.filter(|line| !line.contains("= language!(")) {
                    let code = line.split(" // ").next().unwrap();
                    for c in code.chars().filter(|c| !c.is_ascii()) {
                        found.entry(c).or_insert_with(|| path.display().to_string());
                    }
                }
            }
        }
    }

    /// The characters the sources under `root` draw that would be a □ on the web, each with a file that has it: none of
    /// the app's fonts has them, and they are not those the browser's fonts draw, the emoji, and the Hangul and the
    /// Chinese characters (`main`).
    fn undrawable(root: &std::path::Path) -> std::collections::BTreeMap<char, String> {
        let files = [GEN_INTERFACE_JP_FILES[0], LIBERATION_MONO_FILES[0], DEJAVU_SANS_FILE];
        let faces = files.map(|file| ttf_parser::Face::parse(file, 0).unwrap());
        let by_browser = |c: char| {
            matches!(c, '⏰' | '⏳' | '✅' | '✋' | '❓' | '\u{1F000}'..='\u{1FFFF}')
                || matches!(c, '\u{1100}'..='\u{11FF}' | '\u{AC00}'..='\u{D7FF}')
                || matches!(c, '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}')
        };
        // Neither is drawn: they say how the character before them is.
        let unseen = |c: char| matches!(c, '\u{200B}'..='\u{200D}' | '\u{FE0E}' | '\u{FE0F}');

        let mut found = std::collections::BTreeMap::new();
        for dir in ["src", "crates"] {
            drawn(&root.join(dir), &mut found);
        }
        assert!(found.contains_key(&'✻'), "the source is read");
        for language in LANGUAGES.iter().filter(|language| !NOT_ON_WEB.contains(&language.tag)) {
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("locales")
                .join(language.tag);
            let mut texts = language.name.to_owned();
            let files = std::fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
            for file in files.filter(|file| file.extension().is_some_and(|extension| extension == "ftl")) {
                let file = std::fs::read_to_string(file).unwrap();
                texts.extend(file.lines().filter(|line| !line.starts_with('#')));
            }
            for c in texts.chars().filter(|c| !c.is_ascii()) {
                found.entry(c).or_insert_with(|| language.tag.into());
            }
        }
        // What the agents write in their replies.
        for c in "✔✘❯➜➤⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars() {
            found.insert(c, "a reply".into());
        }
        found.retain(|&c, _| !by_browser(c) && !unseen(c) && faces.iter().all(|face| face.glyph_index(c).is_none()));
        found
    }

    #[test]
    fn the_fonts_of_the_web_have_every_symbol_the_app_draws() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(undrawable(root), std::collections::BTreeMap::new());
    }

    // 4rtofl/Gasho.GPUI#877, 7.
    #[test]
    fn a_symbol_no_font_has_is_found_in_every_folder_of_the_apps_sources() {
        let root = std::env::temp_dir().join(format!("gasho-gpui-symbols-{}", std::process::id()));
        for dir in ["src", "crates/a/src"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("lib.rs"), "const A: char = '✻';\n").unwrap();
        }
        assert_eq!(undrawable(&root), std::collections::BTreeMap::new());
        for dir in ["src", "crates/a/src"] {
            let file = root.join(dir).join("lib.rs");
            // U+A015, a syllable of Yi.
            std::fs::write(&file, "const A: &str = \"✻\u{A015}\";\n").unwrap();
            // As paths: Windows writes the separators of `dir` in another way once it has read the folder.
            let found: Vec<(char, std::path::PathBuf)> = undrawable(&root)
                .into_iter()
                .map(|(c, file)| (c, file.into()))
                .collect();
            assert_eq!(found, [('\u{A015}', file.clone())]);
            std::fs::write(&file, "const A: char = '✻';\n").unwrap();
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_stand_in_is_the_first_of_gasho_webs_order_installed() {
        let installed = ["Arial".to_owned(), "Yu Gothic UI".to_owned(), "Noto Sans JP".to_owned()];
        assert_eq!(stand_in(&installed), "Noto Sans JP");
        assert_eq!(stand_in(&["Arial".to_owned()]), SYSTEM_UI);
    }

    #[test]
    fn chinese_is_set_in_the_os_s_font_for_its_script() {
        let of = |tag, installed: &[&str]| {
            let installed: Vec<_> = installed.iter().map(|&name| name.to_owned()).collect();
            first_installed(of_the_os(tag), &installed)
        };
        let mac = ["Helvetica", "PingFang HK", "PingFang SC", "PingFang TC"];
        assert_eq!(of("zh-Hans", &mac), Some("PingFang SC"));
        assert_eq!(of("zh-Hant", &mac), Some("PingFang TC"));
        let windows = ["Microsoft JhengHei UI", "Microsoft YaHei UI", "Segoe UI"];
        assert_eq!(of("zh-Hans", &windows), Some("Microsoft YaHei UI"));
        assert_eq!(of("zh-Hant", &windows), Some("Microsoft JhengHei UI"));
        assert_eq!(of("zh-Hans", &["Noto Sans CJK SC"]), Some("Noto Sans CJK SC"));
        assert_eq!(of("zh-Hans", &["Segoe UI"]), None);
        assert_eq!(of("ja", &mac), None);
    }
}
