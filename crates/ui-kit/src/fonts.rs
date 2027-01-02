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
#[cfg(feature = "canary")]
use std::ops::Range;
#[cfg(feature = "canary")]
use std::rc::Rc;
use std::sync::{OnceLock, PoisonError, RwLock};

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, SharedString, StyledText,
    TextRun, Window,
};
#[cfg(feature = "canary")]
use gpui::{Hsla, point};

pub const GEN_INTERFACE_JP: &str = "Gen Interface JP";

/// 400, 500 and 600: bold text is shown in 600, as in gasho-web.
pub static GEN_INTERFACE_JP_FILES: [&[u8]; 3] = [
    include_bytes!("../../../assets/fonts/GenInterfaceJP-Regular.ttf"),
    include_bytes!("../../../assets/fonts/GenInterfaceJP-Medium.ttf"),
    include_bytes!("../../../assets/fonts/GenInterfaceJP-SemiBold.ttf"),
];

/// [`MONO`](super::theme::MONO) on the web, where the app has no fonts but its own, and on Android, which has no
/// Liberation Mono: that of 2.1.5 (<https://github.com/liberationfonts/liberation-fonts>; SIL OFL 1.1,
/// `assets/licenses/liberation-fonts-OFL.txt`).
#[cfg(any(target_family = "wasm", target_os = "android", test, feature = "test-support"))]
const LIBERATION_MONO_FILES: [&[u8]; 2] = [
    include_bytes!("../../../assets/fonts/LiberationMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/LiberationMono-Bold.ttf"),
];

/// The symbols neither of the two above has (✻, ✕, ❯, the braille of a spinner), on the web and on Android: the text
/// system looks for what a font lacks in every font added. DejaVu Sans 2.37 (<https://dejavu-fonts.github.io/>;
/// Bitstream Vera's license and Arev's, `assets/licenses/dejavu-fonts-LICENSE.txt`).
#[cfg(any(target_family = "wasm", target_os = "android", test, feature = "test-support"))]
pub const DEJAVU_SANS_FILE: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");

/// What gasho-web's `--font-sans` falls back to after Gen Interface JP, in its order.
const STAND_INS: [&str; 3] = ["Hiragino Sans", "Noto Sans JP", "Yu Gothic UI"];

/// GPUI's name for the platform's own UI font.
const SYSTEM_UI: &str = ".SystemUIFont";

static SANS: OnceLock<&'static str> = OnceLock::new();

/// The tags of the languages set in a font of the OS's, each with it.
static OF_THE_OS: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();

/// The tag of the language the screens are in, as [`set_in`] was told.
static IN_USE: RwLock<&'static str> = RwLock::new("ja");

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

/// Adds Gen Interface JP to the app's fonts, or picks the font [`sans`] gives when it cannot be added; finds the OS's for
/// the languages `tags` that the app can be in.
pub fn load(cx: &App, tags: impl IntoIterator<Item = &'static str>) {
    let files = GEN_INTERFACE_JP_FILES.iter().map(|&file| Cow::Borrowed(file)).collect();
    let family = match cx.text_system().add_fonts(files) {
        Ok(()) => GEN_INTERFACE_JP,
        Err(e) => {
            eprintln!("Gen Interface JP を読み込めませんでした: {e:#}");
            stand_in(&cx.text_system().all_font_names())
        }
    };
    SANS.get_or_init(|| family);
    let tags: Vec<_> = tags.into_iter().filter(|tag| !of_the_os(tag).is_empty()).collect();
    if !tags.is_empty() {
        let installed = cx.text_system().all_font_names();
        let found = |tag| Some((tag, first_installed(of_the_os(tag), &installed)?));
        OF_THE_OS.get_or_init(|| tags.into_iter().filter_map(found).collect());
    }
    #[cfg(any(target_family = "wasm", target_os = "android"))]
    {
        let files = LIBERATION_MONO_FILES.into_iter().chain([DEJAVU_SANS_FILE]);
        if let Err(e) = cx.text_system().add_fonts(files.map(Cow::Borrowed).collect()) {
            eprintln!("Liberation Mono と DejaVu Sans を読み込めませんでした: {e:#}");
        }
    }
}

/// Has [`sans`] give the family of the language `tag` from now on.
pub fn set_in(tag: &'static str) {
    *IN_USE.write().unwrap_or_else(PoisonError::into_inner) = tag;
}

/// The family of the UI's text in the language the screens are in: Gen Interface JP once [`load`] added it.
pub fn sans() -> &'static str {
    sans_of(*IN_USE.read().unwrap_or_else(PoisonError::into_inner))
}

/// The family of text in the language `tag`.
pub fn sans_of(tag: &str) -> &'static str {
    let mut found = OF_THE_OS.get().into_iter().flatten();
    match found.find(|(of, _)| *of == tag) {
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
pub fn is_cjk(c: char) -> bool {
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

/// `run`, the whole of `text`, with the pieces `colors` in their colors.
#[cfg(feature = "canary")]
fn in_colors(text: &str, run: &TextRun, colors: &[(Range<usize>, Hsla)]) -> Vec<TextRun> {
    let piece = |range: Range<usize>, color: Hsla| TextRun {
        len: range.len(),
        color,
        ..run.clone()
    };
    let mut runs = Vec::with_capacity(colors.len() * 2 + 1);
    let mut start = 0;
    for (range, color) in colors {
        // gpui does not lay out runs that are not the text's.
        if range.start < start || range.is_empty() || text.get(range.clone()).is_none() {
            continue;
        }
        if range.start > start {
            runs.push(piece(start..range.start, run.color));
        }
        runs.push(piece(range.clone(), *color));
        start = range.end;
    }
    if start < text.len() {
        runs.push(piece(start..text.len(), run.color));
    }
    runs
}

/// Text in the window's font, with its CJK in [`sans`]: for the text of an element in [`MONO`](super::theme::MONO).
pub fn mono_text(text: impl Into<SharedString>) -> MonoText {
    let text = text.into();
    MonoText {
        styled: StyledText::new(text.clone()),
        text,
        #[cfg(feature = "canary")]
        colors: None,
    }
}

/// The pieces of a line of a text (from 0) with a color of their own, by their bytes in it.
#[cfg(feature = "canary")]
pub type LineColors = Rc<dyn Fn(usize) -> Vec<(Range<usize>, Hsla)>>;

pub struct MonoText {
    text: SharedString,
    styled: StyledText,
    #[cfg(feature = "canary")]
    colors: Option<LineColors>,
}

impl MonoText {
    /// The pieces of its lines in the `colors` of each, the rest in the window's. It is laid out in one color, and its
    /// lines in view alone are painted in theirs: gpui compares all the pieces of a text laid out in several with those
    /// of the frame before, each time it is drawn, wherever it is.
    #[cfg(feature = "canary")]
    pub fn colored(self, colors: LineColors) -> Self {
        Self {
            colors: Some(colors),
            ..self
        }
    }

    #[cfg(feature = "canary")]
    fn paint_in_colors(&self, colors: &LineColors, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let view = window.content_mask().bounds;
        if !bounds.intersects(&view) {
            return;
        }
        let layout = self.layout();
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = layout.line_height();
        let (Ok(at) | Err(at)) = layout.index_for_position(point(bounds.left(), view.top().max(bounds.top())));
        let at = self.text.floor_char_boundary(at);
        let start = self.text[..at].rfind('\n').map_or(0, |at| at + 1);
        let (Some(mut origin), Some(first)) = (layout.position_for_index(start), layout.line_layout_for_index(start))
        else {
            return;
        };
        let before = self.text[..start].matches('\n').count();
        for (i, line) in self.text[start..].split('\n').enumerate() {
            if origin.y >= view.bottom() {
                break;
            }
            let line = SharedString::from(line.to_owned());
            let own = colors(before + i);
            let runs = cjk_in_sans(&line, in_colors(&line, &style.to_run(line.len()), &own));
            #[cfg(any(test, feature = "test-support"))]
            {
                laid_out::add(&line, (!own.is_empty()).then_some(&runs[..]));
                laid_out::add_painted(&line, origin);
            }
            // As wide as it was laid out in one color, for its rows to break at the same places.
            let shaped = window
                .text_system()
                .shape_text(line, font_size, &runs, first.wrap_width, None);
            for line in shaped.unwrap_or_default() {
                // What cannot be painted is left out, as gpui does.
                let _ = line.paint(origin, line_height, style.text_align, Some(bounds), window, cx);
                origin.y += line.size(line_height).height;
            }
        }
    }

    /// What its text is drawn in; none where that is all the window's style.
    fn runs(&self, window: &Window) -> Option<Vec<TextRun>> {
        (!self.text.is_ascii()).then(|| cjk_in_sans(&self.text, vec![window.text_style().to_run(self.text.len())]))
    }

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
        let runs = self.runs(window);
        #[cfg(any(test, feature = "test-support"))]
        laid_out::add(&self.text, runs.as_deref());
        if let Some(runs) = runs {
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
        #[cfg(feature = "canary")]
        if let Some(colors) = &self.colors {
            return self.paint_in_colors(colors, bounds, window, cx);
        }
        self.styled
            .paint(id, inspector_id, bounds, request_layout, prepaint, window, cx);
    }
}

/// The texts laid out, with the colors of each, for the tests to tell what is drawn in which.
#[cfg(any(test, feature = "test-support"))]
pub mod laid_out {
    use std::cell::RefCell;

    use gpui::{Hsla, SharedString, TextRun};
    #[cfg(feature = "canary")]
    use gpui::{Pixels, Point};

    /// A text's pieces, each with its color; none where it is all in the window's.
    pub type Pieces = Vec<(String, Hsla)>;

    thread_local! {
        static SEEN: RefCell<Option<Vec<(SharedString, Pieces)>>> = const { RefCell::new(None) };
    }
    /// Lines, with the top left of each.
    #[cfg(feature = "canary")]
    pub type Painted = Vec<(SharedString, Point<Pixels>)>;
    #[cfg(feature = "canary")]
    thread_local! {
        static PAINTED: RefCell<Option<Painted>> = const { RefCell::new(None) };
    }

    pub(super) fn add(text: &SharedString, runs: Option<&[TextRun]>) {
        SEEN.with_borrow_mut(|seen| {
            let Some(seen) = seen else {
                return;
            };
            let mut at = 0;
            let pieces = runs.unwrap_or_default().iter().map(|run| {
                let start = at;
                at += run.len;
                (text[start..at].to_owned(), run.color)
            });
            seen.push((text.clone(), pieces.collect()));
        });
    }

    /// What was laid out since the last call, in order; nothing the first time, from which on it is kept.
    pub fn take() -> Vec<(SharedString, Pieces)> {
        SEEN.with_borrow_mut(|seen| seen.replace(Vec::new()))
            .unwrap_or_default()
    }

    #[cfg(feature = "canary")]
    pub(super) fn add_painted(line: &SharedString, at: Point<Pixels>) {
        PAINTED.with_borrow_mut(|painted| {
            if let Some(painted) = painted {
                painted.push((line.clone(), at));
            }
        });
    }

    /// The lines painted a line at a time since the last call; kept as [`take`]'s are.
    #[cfg(feature = "canary")]
    pub fn take_painted() -> Painted {
        PAINTED
            .with_borrow_mut(|painted| painted.replace(Vec::new()))
            .unwrap_or_default()
    }

    /// How `text`, laid out whole or a line at a time, was drawn last since the last look.
    pub fn drawn(text: &str) -> Option<Pieces> {
        let seen = take();
        let whole = seen.iter().rposition(|(laid, _)| laid.as_ref() == text);
        let lines: Vec<&str> = text.split('\n').collect();
        let in_lines = seen
            .windows(lines.len())
            .rposition(|laid| laid.iter().zip(&lines).all(|((laid, _), line)| laid.as_ref() == *line));
        // A text's lines are painted after it is laid out whole.
        if in_lines > whole {
            let lines = seen.into_iter().skip(in_lines?).take(lines.len());
            return Some(lines.flat_map(|(_, pieces)| pieces).collect());
        }
        Some(seen.into_iter().nth(whole?)?.1)
    }
}

/// What the web's app has to draw a character with, for the tests to tell which would be a □ there.
#[cfg(any(test, feature = "test-support"))]
pub mod on_web {
    /// The app's fonts there: one weight of each.
    pub const FILES: [&[u8]; 3] = [
        super::GEN_INTERFACE_JP_FILES[0],
        super::LIBERATION_MONO_FILES[0],
        super::DEJAVU_SANS_FILE,
    ];

    /// Whether `c` is drawn with the app's fonts alone: not the emoji, the Hangul and the Chinese characters, which the
    /// browser's fonts draw, nor what says how the character before it is.
    pub fn is_the_fonts_to_draw(c: char) -> bool {
        let by_browser = matches!(c, '⏰' | '⏳' | '✅' | '✋' | '❓' | '\u{1F000}'..='\u{1FFFF}')
            || matches!(c, '\u{1100}'..='\u{11FF}' | '\u{AC00}'..='\u{D7FF}')
            || matches!(c, '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}');
        let unseen = matches!(c, '\u{200B}'..='\u{200D}' | '\u{FE0E}' | '\u{FE0F}');
        !by_browser && !unseen
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Hsla, font};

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

    #[cfg(feature = "canary")]
    #[test]
    fn pieces_have_their_colors_and_the_rest_the_run_s() {
        let (red, blue) = (gpui::red(), gpui::blue());
        let text = "let 名 = 1;";
        let pieces = |colors: &[(Range<usize>, Hsla)]| -> Vec<(usize, Hsla)> {
            in_colors(text, &run(text.len(), "Menlo"), colors)
                .iter()
                .map(|run| (run.len, run.color))
                .collect()
        };
        let own = Hsla::default();
        assert_eq!(
            pieces(&[(0..3, red), (10..11, blue)]),
            [(3, red), (7, own), (1, blue), (1, own)]
        );
        assert_eq!(pieces(&[(0..text.len(), red)]), [(text.len(), red)]);
        // Of another text: past its end, in the middle of a letter, over the piece before.
        assert_eq!(
            pieces(&[(0..3, red), (2..4, blue), (5..6, blue), (11..40, blue)]),
            [(3, red), (9, own)]
        );
    }

    /// The characters of the app's own text: its source without the comments, the tests and the names of the languages.
    fn drawn(dir: &std::path::Path, found: &mut std::collections::BTreeMap<char, String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if path.is_dir() && name == "tests" {
                continue;
            } else if path.is_dir() {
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
        let faces = on_web::FILES.map(|file| ttf_parser::Face::parse(file, 0).unwrap());
        let mut found = std::collections::BTreeMap::new();
        for dir in ["src", "crates"] {
            drawn(&root.join(dir), &mut found);
        }
        assert!(found.contains_key(&'✻'), "the source is read");
        // What the agents write in their replies.
        for c in "✔✘❯➜➤⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars() {
            found.insert(c, "a reply".into());
        }
        found.retain(|&c, _| on_web::is_the_fonts_to_draw(c) && faces.iter().all(|face| face.glyph_index(c).is_none()));
        found
    }

    #[test]
    fn the_fonts_of_the_web_have_every_symbol_the_app_draws() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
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
        // A crate's tests draw nothing.
        std::fs::create_dir_all(root.join("crates/a/tests")).unwrap();
        std::fs::write(root.join("crates/a/tests/a.rs"), "const A: char = '\u{A015}';\n").unwrap();
        assert_eq!(undrawable(&root), std::collections::BTreeMap::new());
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
