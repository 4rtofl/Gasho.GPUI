// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A msg, as Outlook saves a mail ([MS-OXMSG]): a compound file, in which the mail, each it is to and each of its
//! attachments is a storage of properties. What is long, as a text, is a stream of its own; the numbers and the times
//! are together in one.

use std::collections::HashMap;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};

use cfb::CompoundFile;
use encoding_rs::{
    BIG5, EUC_JP, EUC_KR, Encoding, GB18030, GBK, ISO_2022_JP, KOI8_R, KOI8_U, SHIFT_JIS, UTF_8, UTF_16LE,
};
use mail_parser::Charset;

use super::{
    Attachment, BROKEN, BROKEN_FILE, EMBEDDED, Mail, NO_CONTENTS, ONLY_RTF, Untold, here, html_text, person, read_in,
};

/// The properties read, by their number ([MS-OXPROPS]).
mod property {
    pub(super) const SUBJECT: u16 = 0x0037;
    pub(super) const CLIENT_SUBMIT_TIME: u16 = 0x0039;
    pub(super) const SENT_REPRESENTING_NAME: u16 = 0x0042;
    pub(super) const SENT_REPRESENTING_EMAIL_ADDRESS: u16 = 0x0065;
    pub(super) const RECIPIENT_TYPE: u16 = 0x0c15;
    pub(super) const SENDER_NAME: u16 = 0x0c1a;
    pub(super) const SENDER_EMAIL_ADDRESS: u16 = 0x0c1f;
    pub(super) const DISPLAY_CC: u16 = 0x0e03;
    pub(super) const DISPLAY_TO: u16 = 0x0e04;
    pub(super) const MESSAGE_DELIVERY_TIME: u16 = 0x0e06;
    pub(super) const BODY: u16 = 0x1000;
    pub(super) const RTF_COMPRESSED: u16 = 0x1009;
    pub(super) const HTML: u16 = 0x1013;
    pub(super) const DISPLAY_NAME: u16 = 0x3001;
    pub(super) const EMAIL_ADDRESS: u16 = 0x3003;
    pub(super) const ATTACH_DATA: u16 = 0x3701;
    pub(super) const ATTACH_EXTENSION: u16 = 0x3703;
    pub(super) const ATTACH_FILENAME: u16 = 0x3704;
    pub(super) const ATTACH_LONG_FILENAME: u16 = 0x3707;
    pub(super) const SMTP_ADDRESS: u16 = 0x39fe;
    pub(super) const INTERNET_CODEPAGE: u16 = 0x3fde;
    pub(super) const MESSAGE_CODEPAGE: u16 = 0x3ffd;
    pub(super) const SENDER_SMTP_ADDRESS: u16 = 0x5d01;
    pub(super) const SENT_REPRESENTING_SMTP_ADDRESS: u16 = 0x5d02;
}
use property::*;

/// The types of a property kept in a stream or a storage of its own.
const STORAGE: u16 = 0x000d;
const STRING_8: u16 = 0x001e;
const UNICODE: u16 = 0x001f;
const BINARY: u16 = 0x0102;

const PROPERTIES: &str = "__properties_version1.0";
const RECIPIENT: &str = "__recip_version1.0_#";
const ATTACHMENT: &str = "__attach_version1.0_#";
/// What the properties numbered from 0x8000 on are called, for the mail and for those attached to it.
const NAMES: &str = "/__nameid_version1.0";
/// The most attachments, and the most a mail is to, that a msg may have.
const MOST: usize = 2048;

/// How many bytes are before the properties in [`PROPERTIES`]: the mail's, those of a mail attached to it, and those of
/// an attachment or of one it is to.
const MAIL_HEAD: usize = 32;
const ATTACHED_MAIL_HEAD: usize = 24;
const OTHER_HEAD: usize = 8;

struct Msg<'a> {
    file: CompoundFile<Cursor<&'a [u8]>>,
    /// The numbers and the times of the mail itself.
    values: HashMap<u16, u64>,
    /// What its texts that are not in Unicode are in, when it says so.
    encoding: Option<&'static Encoding>,
    /// …and those that do not tell it either, when it does not.
    untold: Charset,
}

pub(super) fn read(bytes: &[u8]) -> Result<Mail, &'static str> {
    Msg::open(bytes).and_then(|mut msg| msg.mail()).map_err(|_| BROKEN)
}

pub(super) fn take(bytes: &[u8], part: usize) -> Result<Vec<u8>, &'static str> {
    let mut msg = Msg::open(bytes).map_err(|_| BROKEN)?;
    let at = msg.storages(ATTACHMENT).into_iter().nth(part).ok_or(NO_CONTENTS)?;
    let mail = at.join(stream_name(ATTACH_DATA, STORAGE));
    let file = if msg.is_mail(&mail) {
        msg.attached_mail(&mail).map(Some)
    } else if msg.file.is_storage(&mail) {
        return Err(EMBEDDED);
    } else {
        msg.stream(&at.join(stream_name(ATTACH_DATA, BINARY)))
    };
    file.map_err(|_| BROKEN_FILE)?.ok_or(NO_CONTENTS)
}

fn stream_name(property: u16, kind: u16) -> String {
    format!("__substg1.0_{property:04X}{kind:04X}")
}

impl<'a> Msg<'a> {
    fn open(bytes: &'a [u8]) -> io::Result<Self> {
        let mut msg = Self {
            file: CompoundFile::open(Cursor::new(bytes))?,
            values: HashMap::new(),
            encoding: None,
            untold: Charset::Utf8,
        };
        // Another file made by Office has none.
        msg.values = msg.values_of(Path::new("/"), MAIL_HEAD)?;
        msg.encoding = match msg.codepage(MESSAGE_CODEPAGE).or(msg.codepage(INTERNET_CODEPAGE)) {
            // What it was sent in, on Windows in Japanese: its texts are in that of Windows.
            Some(encoding) if encoding == ISO_2022_JP || encoding == EUC_JP => Some(SHIFT_JIS),
            encoding => encoding.filter(|encoding| *encoding != UTF_16LE),
        };
        if msg.encoding.is_none() {
            msg.untold = msg.untold();
        }
        Ok(msg)
    }

    /// What its texts that neither say nor tell what they are in are in.
    fn untold(&mut self) -> Charset {
        let (string_8, html) = (format!("{STRING_8:04X}"), stream_name(HTML, BINARY));
        let is_text = |name: &str| name.ends_with(&string_8) || name == html;
        let texts: Vec<PathBuf> = (self.file.walk())
            .filter(|entry| entry.is_stream() && is_text(entry.name()))
            .map(|entry| entry.path().to_owned())
            .collect();
        let mut untold = Untold::default();
        for text in texts {
            // What is wrong with one is said when it is read to be shown.
            if let Ok(Some(bytes)) = self.stream(&text) {
                untold.add(&bytes);
            }
        }
        untold.encoding(false)
    }

    fn mail(&mut self) -> io::Result<Mail> {
        let root = Path::new("/");
        let mut from = self.person(
            root,
            [
                SENT_REPRESENTING_NAME,
                SENT_REPRESENTING_SMTP_ADDRESS,
                SENT_REPRESENTING_EMAIL_ADDRESS,
            ],
        )?;
        if from.is_empty() {
            from = self.person(root, [SENDER_NAME, SENDER_SMTP_ADDRESS, SENDER_EMAIL_ADDRESS])?;
        }
        let (mut to, mut cc) = (Vec::new(), Vec::new());
        for at in self.storages(RECIPIENT) {
            // One with nothing of them is left out, and the mail is read.
            let values = self.values_of(&at, OTHER_HEAD).unwrap_or_default();
            // The bits over the last four say how it was sent to them.
            let list = match values.get(&RECIPIENT_TYPE).copied().unwrap_or_default() & 0xf {
                1 => &mut to,
                2 => &mut cc,
                _ => continue,
            };
            list.push(self.person(&at, [DISPLAY_NAME, SMTP_ADDRESS, EMAIL_ADDRESS])?);
        }
        let (mut to, mut cc) = (to.join(", "), cc.join(", "));
        if to.is_empty() && cc.is_empty() {
            to = self.text(root, DISPLAY_TO)?;
            cc = self.text(root, DISPLAY_CC)?;
        }
        let mut body = self.text(root, BODY)?;
        if body.trim().is_empty() {
            body = html_text(&self.html()?);
        }
        let has = |property, kind| self.file.is_stream(root.join(stream_name(property, kind)));
        // Outlook keeps the text in RTF beside another form of it, which is empty when nothing was written.
        let another = [
            (BODY, UNICODE),
            (BODY, STRING_8),
            (HTML, UNICODE),
            (HTML, STRING_8),
            (HTML, BINARY),
        ];
        let only_rtf = has(RTF_COMPRESSED, BINARY) && !another.iter().any(|(property, kind)| has(*property, *kind));
        let sent = [CLIENT_SUBMIT_TIME, MESSAGE_DELIVERY_TIME]
            .iter()
            .filter_map(|property| self.values.get(property).copied())
            .find(|time| *time > 0);
        Ok(Mail {
            date: sent.map(|time| here(since_1970(time))).unwrap_or_default(),
            subject: self.text(root, SUBJECT)?,
            from,
            to,
            cc,
            attachments: self.attachments()?,
            body,
            note: only_rtf.then(|| ONLY_RTF.into()),
        })
    }

    fn attachments(&mut self) -> io::Result<Vec<Attachment>> {
        let mut attachments = Vec::new();
        for (number, at) in self.storages(ATTACHMENT).iter().enumerate() {
            let mail = at.join(stream_name(ATTACH_DATA, STORAGE));
            if self.is_mail(&mail) {
                let name = self.first_text(at, &[ATTACH_LONG_FILENAME, DISPLAY_NAME])?;
                // What is wrong with it is said as it is opened.
                let size = self.attached_mail(&mail).map_or(0, |mail| mail.len());
                attachments.push(Attachment::mail(number, &name, ".msg", size));
                continue;
            }
            let name = self.first_text(at, &[ATTACH_LONG_FILENAME, ATTACH_FILENAME, DISPLAY_NAME])?;
            let extension = self.text(at, ATTACH_EXTENSION)?;
            let size = if self.file.is_storage(&mail) {
                let within = self.file.walk_storage(&mail)?;
                let sizes = within.filter(|entry| entry.is_stream()).map(|entry| entry.len());
                sizes.sum::<u64>()
            } else {
                // One kept elsewhere, as a file shared by its link, has none.
                let data = at.join(stream_name(ATTACH_DATA, BINARY));
                self.file.entry(data).map_or(0, |data| data.len())
            };
            attachments.push(Attachment::new(number, &name, &extension, size as usize));
        }
        Ok(attachments)
    }

    /// The storages called `prefix` and a number, in the order of their numbers.
    fn storages(&self, prefix: &str) -> Vec<PathBuf> {
        let mut storages: Vec<PathBuf> = (self.file.read_root_storage())
            .filter(|entry| entry.is_storage() && entry.name().starts_with(prefix))
            .map(|entry| entry.path().to_owned())
            .collect();
        storages.sort();
        storages.truncate(MOST);
        storages
    }

    fn stream(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        if !self.file.is_stream(path) {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        self.file.open_stream(path)?.read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    /// The numbers and the times of the storage `at`, whose own begin after `head` bytes.
    fn values_of(&mut self, at: &Path, head: usize) -> io::Result<HashMap<u16, u64>> {
        let bytes = self.stream(&at.join(PROPERTIES))?.ok_or(io::ErrorKind::NotFound)?;
        // Of the 16 bytes of each, its type, its number and its flags are before its value.
        let (properties, _) = bytes.get(head..).unwrap_or_default().as_chunks::<16>();
        Ok(properties
            .iter()
            .map(|property| {
                let value = std::array::from_fn(|at| property[8 + at]);
                (
                    u16::from_le_bytes([property[2], property[3]]),
                    u64::from_le_bytes(value),
                )
            })
            .collect())
    }

    fn text(&mut self, at: &Path, property: u16) -> io::Result<String> {
        let text = if let Some(bytes) = self.stream(&at.join(stream_name(property, UNICODE)))? {
            self.decoded(&bytes, Some(UTF_16LE))
        } else if let Some(bytes) = self.stream(&at.join(stream_name(property, STRING_8)))? {
            self.decoded(&bytes, self.encoding)
        } else {
            String::new()
        };
        Ok(text.trim_end_matches('\0').to_owned())
    }

    fn first_text(&mut self, at: &Path, properties: &[u16]) -> io::Result<String> {
        for property in properties {
            let text = self.text(at, *property)?;
            if !text.is_empty() {
                return Ok(text);
            }
        }
        Ok(String::new())
    }

    /// Who is in the storage `at`, by the properties of the name, of the address and of the one before it was one of the
    /// internet: within a company's own server, that is `/O=…`, which is not shown.
    fn person(&mut self, at: &Path, [name, smtp, address]: [u16; 3]) -> io::Result<String> {
        let name = self.text(at, name)?;
        let mut shown = self.text(at, smtp)?;
        if shown.is_empty() {
            shown = self.text(at, address)?;
            if !shown.contains('@') {
                shown.clear();
            }
        }
        Ok(person(&name, &shown))
    }

    fn html(&mut self) -> io::Result<String> {
        let root = Path::new("/");
        let html = self.text(root, HTML)?;
        if !html.is_empty() {
            return Ok(html);
        }
        let bytes = self.stream(&root.join(stream_name(HTML, BINARY)))?;
        let encoding = self.codepage(INTERNET_CODEPAGE).or(self.encoding);
        Ok(bytes.map(|bytes| self.decoded(&bytes, encoding)).unwrap_or_default())
    }

    /// `bytes` in `encoding`, when it is said.
    fn decoded(&self, bytes: &[u8], encoding: Option<&'static Encoding>) -> String {
        let text = match encoding {
            // encoding_rs reads no letter of Japanese right after another turn of the encoding.
            Some(encoding) if encoding == ISO_2022_JP => Charset::Iso2022Jp.decode(bytes),
            Some(encoding) => encoding.decode(bytes).0,
            None => read_in(bytes, self.untold),
        };
        text.into_owned()
    }

    fn codepage(&self, property: u16) -> Option<&'static Encoding> {
        self.values.get(&property).and_then(|page| encoding(*page as u32))
    }

    /// Whether the storage `at`, of what is attached, is a mail, and not a drawing or a table put in the text.
    fn is_mail(&self, at: &Path) -> bool {
        self.file.is_stream(at.join(PROPERTIES))
    }

    /// The mail attached in the storage `from`, as a msg of its own. The storage is what such a msg has at its root, but
    /// for a shorter head and for [`NAMES`], which only the mail that holds it has.
    fn attached_mail(&mut self, from: &Path) -> io::Result<Vec<u8>> {
        let mut entries = Vec::new();
        for (storage, root) in [(from, from), (Path::new(NAMES), Path::new("/"))] {
            if self.file.is_storage(storage) {
                entries.extend(self.file.walk_storage(storage)?.map(|entry| {
                    let within = entry.path().strip_prefix(root).unwrap_or(entry.path());
                    (entry.path().to_owned(), Path::new("/").join(within), entry.is_stream())
                }));
            }
        }
        let mut mail = CompoundFile::create_with_version(self.file.version(), Cursor::new(Vec::new()))?;
        // That it is a msg.
        mail.set_storage_clsid("/", *self.file.root_entry().clsid())?;
        for (path, to, is_stream) in entries {
            if !is_stream {
                mail.create_storage_all(&to)?;
                continue;
            }
            let mut bytes = self.stream(&path)?.unwrap_or_default();
            if to == Path::new("/").join(PROPERTIES) && bytes.len() >= ATTACHED_MAIL_HEAD {
                bytes.splice(
                    ATTACHED_MAIL_HEAD..ATTACHED_MAIL_HEAD,
                    [0; MAIL_HEAD - ATTACHED_MAIL_HEAD],
                );
            }
            mail.create_stream(&to)?.write_all(&bytes)?;
        }
        Ok(mail.into_inner().into_inner())
    }
}

/// The encoding of a code page of Windows.
fn encoding(codepage: u32) -> Option<&'static Encoding> {
    Some(match codepage {
        932 => SHIFT_JIS,
        936 => GBK,
        949 | 51949 => EUC_KR,
        950 => BIG5,
        1200 => UTF_16LE,
        65001 => UTF_8,
        20866 => KOI8_R,
        20932 | 51932 => EUC_JP,
        21866 => KOI8_U,
        50220..=50222 => ISO_2022_JP,
        54936 => GB18030,
        28591..=28605 => Encoding::for_label(format!("iso-8859-{}", codepage - 28590).as_bytes())?,
        // 874, and 1250 to 1258.
        _ => Encoding::for_label(format!("windows-{codepage}").as_bytes())?,
    })
}

/// A time of Windows, in 100 ns since 1601, in seconds since the epoch.
fn since_1970(time: u64) -> i64 {
    (time / 10_000_000) as i64 - 11_644_473_600
}

#[cfg(test)]
mod tests {
    use super::*;

    // [MS-OXCDATA] 2.11.1: a time is counted in UTC.
    #[test]
    fn a_time_and_a_code_page_of_windows_are_known() {
        assert_eq!(since_1970(116_444_736_000_000_000), 0);
        assert_eq!(since_1970(134_101_660_250_000_000), 1_765_692_425);
        assert_eq!(encoding(1252).map(Encoding::name), Some("windows-1252"));
        assert_eq!(encoding(28591).map(Encoding::name), Some("windows-1252"));
        assert_eq!(encoding(0), None);
    }
}
