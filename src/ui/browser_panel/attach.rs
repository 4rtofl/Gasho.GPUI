// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What of the page goes in the message box: its image, and what its Console has. Nothing of it is sent before the
//! person sends the message.

use gasho_gpui::attachment::IncomingFile;
use gasho_gpui::browser::address;
use gpui::Context;

use super::super::decode_thumbnail;
use super::Browser;

/// The first of `stem.ext`, `stem-2.ext` and so on that is not `taken`.
fn free_name(stem: &str, ext: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut name = format!("{stem}.{ext}");
    let mut n = 2;
    while taken(&name) {
        name = format!("{stem}-{n}.{ext}");
        n += 1;
    }
    name
}

/// What the image of the page at `url` is called: by its host ("localhost-3000").
fn stem_of(url: &str) -> String {
    let host = address::parts(url).0;
    let name: String = (host.chars())
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '-' })
        .collect();
    let name = name.trim_matches(['-', '.']);
    (if name.is_empty() { "page" } else { name }).to_owned()
}

impl Browser {
    /// The camera: the page as it is drawn goes in the message box.
    pub(super) fn attach_page(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open() else { return };
        let (Some(tab), Some(drawn)) = (open.page(), &open.frame) else {
            return;
        };
        let ext = match drawn.mime.as_str() {
            "image/png" => "png",
            "image/webp" => "webp",
            _ => "jpg",
        };
        let (stem, mime, file) = (stem_of(&tab.url), drawn.mime.clone(), drawn.file.to_vec());
        self.attach_of_page(stem, ext, mime, file, cx);
    }

    /// Puts a file of the page in the message box, which is brought into view where the panel hides it.
    pub(super) fn attach_of_page(
        &mut self,
        stem: String,
        ext: &'static str,
        mime: String,
        mut bytes: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        let Some((machine, session)) = self.of.clone() else {
            return;
        };
        let svg = cx.svg_renderer();
        let read = cx.background_executor().spawn(async move {
            let thumb = decode_thumbnail(Some(&mime), &mut bytes, &svg);
            (mime, bytes, thumb)
        });
        let root = self.root.clone();
        cx.spawn(async move |_, cx| {
            let (mime, bytes, thumb) = read.await;
            root.update(cx, |root, cx| {
                let taken = root
                    .detail_ref()
                    .map(|detail| detail.attachments.names())
                    .unwrap_or_default();
                let file = IncomingFile {
                    name: free_name(&stem, ext, |name| taken.iter().any(|taken| taken == name)),
                    mime: Some(mime),
                    dedup: None,
                    bytes,
                };
                root.finish_attach(&machine, &session, vec![(file, thumb)], Vec::new(), cx);
            })
            .ok();
        })
        .detach();
        let full = self.full;
        self.ask(cx, move |root, cx| {
            if root.panel_alone() {
                root.close_panel(cx);
            } else if full {
                root.browser(cx).update(cx, Browser::toggle_full);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_s_file_is_named_by_its_host_and_as_no_other() {
        assert_eq!(stem_of("http://localhost:3000/a?key=secret"), "localhost-3000");
        assert_eq!(stem_of("https://docs.example.com/"), "docs.example.com");
        assert_eq!(stem_of("http://[::1]:80/"), "1");
        assert_eq!(stem_of(""), "page");
        assert_eq!(free_name("a", "png", |_| false), "a.png");
        assert_eq!(free_name("a", "png", |name| name != "a-3.png"), "a-3.png");
    }
}
