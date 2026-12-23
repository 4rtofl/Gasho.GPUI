// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images of Claude's Markdown in the conversation (`![説明](…)`), shown as pictures
//! (4rtofl/Gasho.Epic#576): where each is read from, as gasho-web's `lib/reply-images.ts` and
//! `webImageSrc` (`lib/github-html.ts`) tell it. One on the web is read from its address; one inside the session's folder
//! as the files panel reads its files (file.get); another by its absolute path, as the files Claude sent are read
//! (gasho-hub's `/media/`), which gasho-daemon gives only for a file the session sent or was given.

/// Where a picture of Claude's Markdown is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyImage {
    /// An address on the web (http or https, with no user name nor password), as written once read as a URL.
    Web(String),
    /// A file on the working server, by its absolute path, and its path from the session's folder when it is in it.
    Local { abs: String, rel: Option<String> },
}

impl ReplyImage {
    /// What the image is kept as, once read: its address, or its absolute path.
    pub fn key(&self) -> &str {
        match self {
            ReplyImage::Web(url) => url,
            ReplyImage::Local { abs, .. } => abs,
        }
    }
}

/// Where the picture `src` of Claude's Markdown is read from, in the session's folder `cwd`. None where it is shown as
/// its link: neither an address on the web nor a file named as an image (and for a relative path with no folder to
/// start from).
pub fn reply_image(src: &str, cwd: Option<&str>) -> Option<ReplyImage> {
    web_image_src(src)
        .map(ReplyImage::Web)
        .or_else(|| local_image(src, cwd).map(|(abs, rel)| ReplyImage::Local { abs, rel }))
}

/// `raw` as an address on the web to load an image from: http or https, with neither a user name nor a password.
pub fn web_image_src(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw.trim()).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none())
        .then(|| url.to_string())
}

/// The images gasho-daemon gives as pictures (file.get's `image`, an SVG as its text).
fn image_name(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        ["png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "ico", "svg"]
            .iter()
            .any(|kind| ext.eq_ignore_ascii_case(kind))
    })
}

/// `p` without "." and "..", and doubled slashes; none when ".." goes above the root.
fn normalize(p: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    for part in p.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            part => out.push(part),
        }
    }
    Some(format!("/{}", out.join("/")))
}

/// Where the picture `src` is on the working server (gasho-web's `localImage`): its absolute path, and its path from
/// the session's folder `cwd` when it is in it. An absolute path, `file:///…`, or a path from the folder.
fn local_image(src: &str, cwd: Option<&str>) -> Option<(String, Option<String>)> {
    let mut p = src.trim();
    if p.is_empty() {
        return None;
    }
    if p.get(..7).is_some_and(|head| head.eq_ignore_ascii_case("file://")) {
        p = &p[7..];
        if !p.starts_with('/') {
            return None;
        }
    } else if has_scheme(p) || p.starts_with("//") {
        return None;
    }
    // In Markdown a space is written %20; a name with a "%" of its own stays as it is.
    let decoded = decode_uri(p);
    let p = decoded.as_deref().unwrap_or(p);
    let p = &p[..p.find(['?', '#']).unwrap_or(p.len())];
    if !image_name(p) {
        return None;
    }
    let root = cwd.filter(|c| c.starts_with('/')).and_then(normalize);
    let abs = if p.starts_with('/') {
        normalize(p)?
    } else {
        normalize(&format!("{}/{p}", root.as_deref()?))?
    };
    let Some(root) = root else {
        return Some((abs, None));
    };
    let base = if root == "/" { root } else { format!("{root}/") };
    let rel = abs.strip_prefix(&base).map(str::to_owned);
    Some((abs, rel))
}

/// Whether `p` starts with a scheme (`[a-z][a-z0-9+.-]*:`), as an address does.
fn has_scheme(p: &str) -> bool {
    let Some((scheme, _)) = p.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

/// JavaScript's `decodeURI`: the escapes `%XX` read as UTF-8, but for those of the characters that mean something in an
/// address, which stay escaped. None where it throws (an escape that is not one, or not UTF-8).
fn decode_uri(s: &str) -> Option<String> {
    if !s.contains('%') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let hex = s.get(i + 1..i + 3)?;
        let byte = u8::from_str_radix(hex, 16).ok()?;
        if byte.is_ascii() && b"#$&+,/:;=?@".contains(&byte) {
            out.extend_from_slice(&bytes[i..i + 3]);
        } else {
            out.push(byte);
        }
        i += 3;
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(abs: &str, rel: Option<&str>) -> Option<ReplyImage> {
        Some(ReplyImage::Local {
            abs: abs.into(),
            rel: rel.map(Into::into),
        })
    }

    #[test]
    fn an_address_on_the_web_is_read_from_it_without_who_reads_it() {
        assert_eq!(
            reply_image(" https://example.com/a b.png ", None),
            Some(ReplyImage::Web("https://example.com/a%20b.png".into()))
        );
        assert_eq!(
            reply_image("http://example.com/x", None),
            Some(ReplyImage::Web("http://example.com/x".into()))
        );
        assert_eq!(reply_image("https://me:pw@example.com/a.png", None), None);
        assert_eq!(reply_image("data:image/png;base64,AAAA", None), None);
        assert_eq!(reply_image("//example.com/a.png", Some("/repo")), None);
    }

    #[test]
    fn a_file_is_read_from_the_session_s_folder_when_it_is_in_it_and_by_its_path_else() {
        let cwd = Some("/home/me/repo/");
        assert_eq!(
            reply_image("docs/shot.png", cwd),
            local("/home/me/repo/docs/shot.png", Some("docs/shot.png"))
        );
        assert_eq!(
            reply_image("./a/../b.PNG?x=1#y", cwd),
            local("/home/me/repo/b.PNG", Some("b.PNG"))
        );
        assert_eq!(reply_image("/tmp/out.png", cwd), local("/tmp/out.png", None));
        assert_eq!(
            reply_image("file:///home/me/repo/a.svg", cwd),
            local("/home/me/repo/a.svg", Some("a.svg"))
        );
        assert_eq!(
            reply_image("/home/me/repository/a.png", cwd),
            local("/home/me/repository/a.png", None)
        );
        assert_eq!(
            reply_image("my%20shot.png", cwd),
            local("/home/me/repo/my shot.png", Some("my shot.png"))
        );
        assert_eq!(
            reply_image("100%.png", cwd),
            local("/home/me/repo/100%.png", Some("100%.png"))
        );
        assert_eq!(
            reply_image("a%2Fb.png", cwd),
            local("/home/me/repo/a%2Fb.png", Some("a%2Fb.png"))
        );
        assert_eq!(
            reply_image("画面.png", cwd),
            local("/home/me/repo/画面.png", Some("画面.png"))
        );
        assert_eq!(reply_image("/x.png", Some("/")), local("/x.png", Some("x.png")));
    }

    #[test]
    fn a_name_with_a_character_across_its_seventh_byte_is_read_from_the_session_s_folder() {
        for name in ["スクショ.png", "docs/図.png"] {
            assert_eq!(
                reply_image(name, Some("/repo")),
                local(&format!("/repo/{name}"), Some(name))
            );
        }
    }

    #[test]
    fn what_is_not_named_as_an_image_or_has_no_folder_to_start_from_stays_a_link() {
        assert_eq!(reply_image("notes.md", Some("/repo")), None);
        assert_eq!(reply_image("shot.png", None), None);
        assert_eq!(reply_image("shot.png", Some("repo")), None);
        assert_eq!(reply_image("../../../a.png", Some("/repo")), None);
        assert_eq!(reply_image("file://host/a.png", Some("/repo")), None);
        assert_eq!(reply_image("mailto:a@b.png", Some("/repo")), None);
        assert_eq!(reply_image("", Some("/repo")), None);
    }
}
